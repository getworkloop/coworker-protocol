export interface Capability {
  (request: unknown): unknown;
  close?(): Promise<void>;
}
export interface HostOptions {
  sources?: ReadonlyMap<string, string>;
  capabilities: Readonly<Record<string, Capability>>;
}
export interface AsyncRBel {
  load(path: string): Promise<void>;
  eval(source: string): Promise<unknown>;
  evalText(receiver: string, text: string): Promise<unknown>;
  close(): Promise<void>;
}

type Operation = "rbel_load" | "rbel_eval" | "rbel_eval_text";
type Bridge =
  & {
    memory: WebAssembly.Memory;
    rbel_enable_reuse(): void;
    rbel_take_large_result?(pointer: number): number;
    rbel_alloc(size: number): number;
    rbel_free(pointer: number, size: number): void;
  }
  & Record<
    Operation,
    (
      input: number,
      length: number,
      output: number,
      capacity: number,
      split: number,
    ) => number
  >;

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true });
const capacity = 1024 * 1024;
const overflow = -2147483648;

/** A single persistent RBel evaluator. Only explicitly supplied sources are readable. */
export class RBel {
  #bridge?: Bridge;
  private constructor(bridge: Bridge) {
    bridge.rbel_enable_reuse();
    this.#bridge = bridge;
  }

  static create(
    module: WebAssembly.Module,
    options: HostOptions,
  ): Promise<AsyncRBel>;
  static create(
    module: WebAssembly.Module,
    sources?: ReadonlyMap<string, string>,
  ): Promise<RBel>;
  static async create(
    module: WebAssembly.Module,
    options: HostOptions | ReadonlyMap<string, string> = new Map(),
  ): Promise<RBel | AsyncRBel> {
    const sources = "capabilities" in options ? options.sources : options;
    const capabilities = "capabilities" in options
      ? new Map(Object.entries(options.capabilities))
      : undefined;
    const jspi = WebAssembly as typeof WebAssembly & {
      Suspending: new (fn: typeof call) => WebAssembly.ImportValue;
      promising: (
        fn: Bridge[Operation],
      ) => (...args: Parameters<Bridge[Operation]>) => Promise<number>;
    };
    if (capabilities && (!jspi.Suspending || !jspi.promising)) {
      throw new Error("Async RBel requires WebAssembly JSPI");
    }
    const view = () => new DataView(memory.buffer);
    // The evaluator needs clocks and randomness, but no ambient filesystem.
    const wasi = new Proxy<Record<string, WebAssembly.ImportValue>>({
      random_get(ptr: number, len: number) {
        const target = new Uint8Array(memory.buffer, ptr, len);
        for (let i = 0; i < len; i += 65536) {
          crypto.getRandomValues(target.subarray(i, i + 65536));
        }
        return 0;
      },
      clock_time_get(id: number, _precision: bigint, out: number) {
        const ms = id === 0 ? Date.now() : performance.now();
        view().setBigUint64(out, BigInt(Math.floor(ms * 1e6)), true);
        return 0;
      },
      proc_exit(code: number) {
        throw new Error("WASI exit " + code);
      },
      environ_sizes_get(count: number, size: number) {
        view().setUint32(count, 0, true);
        view().setUint32(size, 0, true);
        return 0;
      },
      environ_get() {
        return 0;
      },
    }, { get: (target, key: string) => target[key] ?? (() => 8) });

    let retained: Uint8Array | undefined;
    function call(
      np: number,
      n: number,
      rp: number,
      len: number,
      out: number,
      cap: number,
    ) {
      if (np === 0 && n === 0 && rp === 0 && len === 0) {
        const bytes = retained;
        retained = undefined;
        if (!bytes || bytes.length !== cap) return overflow;
        new Uint8Array(memory.buffer, out, cap).set(bytes);
        return cap;
      }
      retained = undefined;
      const read = (p: number, l: number) =>
        decoder.decode(new Uint8Array(memory.buffer, p, l));
      const name = read(np, n);
      const request = JSON.parse(read(rp, len));
      function respond(value: unknown, failed = false) {
        const bytes = encoder.encode(
          failed
            ? String(value) || "Host error"
            : JSON.stringify(value ?? null),
        );
        if (bytes.length > cap) {
          if (failed || bytes.length > 0x7fffffff) return overflow;
          retained = bytes;
          return bytes.length;
        }
        new Uint8Array(memory.buffer, out, bytes.length).set(bytes);
        return failed ? -bytes.length : bytes.length;
      }
      if (name === "read-source") {
        // Let Wasm unwind and release the session even if the provider throws.
        try {
          const source = sources?.get(request);
          return source === undefined
            ? respond("Source unavailable", true)
            : respond(source);
        } catch {
          return respond("Source lookup failed", true);
        }
      }
      if (name === "has-capability") {
        return respond(capabilities?.has(request) ? "available" : "missing");
      }
      const handle = capabilities?.get(name);
      if (!handle) return respond("Unsupported capability: " + name, true);
      return Promise.resolve().then(() => handle(request)).then((value) =>
        respond(value)
      ).catch((error) => respond(error, true));
    }
    const instance = await WebAssembly.instantiate(module, {
      wasi_snapshot_preview1: wasi,
      rbel_host: { call: capabilities ? new jspi.Suspending(call) : call },
    });
    const bridge = instance.exports as unknown as Bridge;
    const memory = bridge.memory;
    const vm = new RBel(bridge);
    if (!capabilities) return vm;

    return RBel.#asyncSession(vm, capabilities, jspi.promising);
  }

  static #asyncSession(
    vm: RBel,
    capabilities: Map<string, Capability>,
    promising: (
      fn: Bridge[Operation],
    ) => (...args: Parameters<Bridge[Operation]>) => Promise<number>,
  ): AsyncRBel {
    // One Wasm stack can be suspended at a time per persistent evaluator.
    let active = false;
    let closing: Promise<void> | undefined;
    async function invoke(op: Operation, source: string, text = "") {
      if (closing) throw new Error("RBel evaluator is closed");
      if (active) throw new Error("RBel evaluator is busy");
      active = true;
      try {
        return await vm.#invoke(op, source, text, promising(vm.#bridge![op]));
      } finally {
        active = false;
      }
    }
    return {
      async load(path) {
        await invoke("rbel_load", path);
      },
      eval: (source) => invoke("rbel_eval", source),
      evalText: (receiver, text) => invoke("rbel_eval_text", receiver, text),
      close() {
        vm.close();
        if (!closing) {
          const hosts = new Set(capabilities.values());
          capabilities.clear();
          closing = Promise.all(
            [...hosts].map(async (host) => await host.close?.()),
          ).then(() => {});
        }
        return closing;
      },
    } satisfies AsyncRBel;
  }

  load(path: string): void {
    this.#invoke("rbel_load", path);
  }
  eval(expression: string): unknown {
    return this.#invoke("rbel_eval", expression);
  }
  /** The receiver is code. Its argument is passed separately as UTF-8 data. */
  evalText(receiver: string, text: string): unknown {
    return this.#invoke("rbel_eval_text", receiver, text);
  }
  close(): void {
    this.#bridge = undefined;
  }

  #invoke(
    operation: Operation,
    source: string,
    text = "",
    run?: (...args: Parameters<Bridge[Operation]>) => Promise<number>,
  ): unknown {
    const vm = this.#bridge;
    if (!vm) throw new Error("RBel evaluator is closed");
    const code = encoder.encode(source);
    const data = encoder.encode(text);
    const size = code.length + data.length;
    const input = vm.rbel_alloc(size);
    const output = vm.rbel_alloc(capacity);
    function release() {
      vm!.rbel_free(output, capacity);
      vm!.rbel_free(input, size);
    }
    function resultOf(n: number) {
      if (
        n === overflow && operation === "rbel_eval" &&
        vm!.rbel_take_large_result
      ) {
        const length = vm!.rbel_take_large_result(output);
        if (length) {
          const memory = vm!.memory.buffer;
          const ptr = new DataView(memory).getUint32(output, true);
          try {
            return JSON.parse(
              decoder.decode(new Uint8Array(memory, ptr, length)),
            );
          } finally {
            vm!.rbel_free(ptr, length);
          }
        }
      }
      if (n === overflow) throw new Error("RBel result exceeds 1 MiB");
      const result = decoder.decode(
        new Uint8Array(vm!.memory.buffer, output, Math.abs(n)),
      );
      if (n < 0) throw new Error(result);
      return JSON.parse(result);
    }
    let suspended = false;
    try {
      const bytes = new Uint8Array(vm.memory.buffer, input, size);
      bytes.set(code);
      bytes.set(data, code.length);
      const args: Parameters<Bridge[Operation]> = [
        input,
        size,
        output,
        capacity,
        code.length,
      ];
      if (!run) return resultOf(vm[operation](...args));
      const result = run(...args);
      suspended = true;
      return result.then(resultOf).finally(release);
    } finally {
      if (!suspended) release();
    }
  }
}
