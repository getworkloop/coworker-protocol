type Operation = "rbel_load" | "rbel_eval" | "rbel_eval_text";
type Bridge =
  & {
    memory: WebAssembly.Memory;
    rbel_enable_reuse(): void;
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

  static async create(
    module: WebAssembly.Module,
    sources: ReadonlyMap<string, string> = new Map(),
  ): Promise<RBel> {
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

    function call(
      np: number,
      n: number,
      rp: number,
      len: number,
      out: number,
      cap: number,
    ) {
      const read = (p: number, l: number) =>
        decoder.decode(new Uint8Array(memory.buffer, p, l));
      const name = read(np, n);
      // Return lookup failures through Wasm so it can release the session.
      let source: string | undefined;
      let error = name === "read-source"
        ? "Source unavailable"
        : "Unsupported capability: " + name;
      try {
        if (name === "read-source") {
          source = sources.get(JSON.parse(read(rp, len)));
        }
      } catch {
        error = "Source lookup failed";
      }
      const bytes = encoder.encode(
        source === undefined ? error : JSON.stringify(source),
      );
      if (bytes.length > cap) return overflow;
      new Uint8Array(memory.buffer, out, bytes.length).set(bytes);
      return source === undefined ? -bytes.length : bytes.length;
    }
    const instance = await WebAssembly.instantiate(module, {
      wasi_snapshot_preview1: wasi,
      rbel_host: { call },
    });
    const bridge = instance.exports as unknown as Bridge;
    const memory = bridge.memory;
    return new RBel(bridge);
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

  #invoke(operation: Operation, source: string, text = ""): unknown {
    const vm = this.#bridge;
    if (!vm) throw new Error("RBel evaluator is closed");
    const code = encoder.encode(source);
    const data = encoder.encode(text);
    const size = code.length + data.length;
    const input = vm.rbel_alloc(size);
    const output = vm.rbel_alloc(capacity);
    try {
      const bytes = new Uint8Array(vm.memory.buffer, input, size);
      bytes.set(code);
      bytes.set(data, code.length);
      const n = vm[operation](input, size, output, capacity, code.length);
      // Never replay an evaluation to grow the output buffer.
      if (n === overflow) throw new Error("RBel result exceeds 1 MiB");
      const result = decoder.decode(
        new Uint8Array(vm.memory.buffer, output, Math.abs(n)),
      );
      if (n < 0) throw new Error(result);
      return JSON.parse(result);
    } finally {
      vm.rbel_free(output, capacity);
      vm.rbel_free(input, size);
    }
  }
}
