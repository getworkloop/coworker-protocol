export interface Capability {
  (request: unknown): unknown;
  close?(): Promise<void>;
}
/** Register as "now" to grant access to the wall clock. */
export function now(unit: unknown): string {
  if (unit !== "milliseconds") throw Error("Expected milliseconds");
  return String(Date.now());
}

export class StepLimitExceeded extends Error {
  constructor() {
    super("RBel step limit exceeded");
  }
}

export class MemoryLimitExceeded extends Error {}

export interface HostOptions {
  /** Run a disposable child list call or datum on the process scheduler. */
  process?: { quantum: number; signal?: AbortSignal };
  /** Build a one-use datum evaluator in a disposable child worker. */
  prepareDatum?: boolean;
  /** Install the native read-datum and write-datum data codecs. */
  datums?: boolean;
  /** Maximum 64 KiB linear memory pages for the child-only build. */
  maxMemoryPages?: number;
  /** Cumulative evaluator dispatches for this instance, including loads. */
  maxSteps?: number;
  sources?: ReadonlyMap<string, string | null>;
  capabilities: Readonly<Record<string, Capability>>;
}
export interface AsyncRBel {
  load(path: string): Promise<void>;
  eval(source: string): Promise<unknown>;
  /** Evaluate a single encoded datum in a new evaluator on the child build. */
  evalDatum?(form: string): Promise<unknown>;
  evalList(source: string, ...texts: string[]): Promise<unknown[]>;
  evalText(receiver: string, text: string, ...more: string[]): Promise<unknown>;
  close(): Promise<void>;
}

type Operation =
  | "rbel_load"
  | "rbel_eval"
  | "rbel_eval_datum"
  | "rbel_eval_list"
  | "rbel_eval_text"
  | "rbel_eval_texts";
type Bridge =
  & {
    memory: WebAssembly.Memory;
    rbel_process_grant?(ptr: number, size: number): number;
    rbel_process_quantum?(quantum: number): void;
    rbel_prepare_datum?(): number;
    rbel_set_step_limit?(limit: bigint): void;
    rbel_step_limit_exceeded?(): number;
    rbel_enable_datums?(): void;
    rbel_enable_reuse(): void;
    rbel_enable_text_sources?(): void;
    rbel_enable_text_calls?(): void;
    rbel_enable_text_results?(): void;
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

type Promising = (
  fn: Bridge[Operation],
) => (...args: Parameters<Bridge[Operation]>) => Promise<number>;

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true });
const capacity = 1024 * 1024;
const overflow = -2147483648;

// Read the list returned by wasm_host.rs. A leading BOM is part of the text.
const fieldDecoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
function readList(bytes: Uint8Array): unknown[] {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let offset = 0;
  function item(): unknown {
    switch (String.fromCharCode(view.getUint8(offset++))) {
      case "(": {
        const list = [];
        while (bytes[offset] !== ")".charCodeAt(0)) list.push(item());
        offset++;
        return list;
      }
      case "n":
        return null;
      case "i": {
        const n = view.getFloat64(offset, true);
        offset += 8;
        return n;
      }
      case "s": {
        const size = view.getUint32(offset, true);
        offset += 4;
        const text = fieldDecoder.decode(bytes.subarray(offset, offset + size));
        offset += size;
        return text;
      }
      default:
        throw Error("Invalid RBel list item");
    }
  }
  const list = item();
  if (!Array.isArray(list) || offset !== bytes.length) {
    throw Error("Invalid RBel list result");
  }
  return list;
}

/** A single persistent RBel evaluator. Only explicitly supplied sources are readable. */
export class RBel {
  #bridge?: Bridge;
  #memoryFailed = false;
  private constructor(bridge: Bridge) {
    bridge.rbel_enable_text_sources?.();
    bridge.rbel_enable_text_calls?.();
    bridge.rbel_enable_text_results?.();
    bridge.rbel_enable_reuse();
    this.#bridge = bridge;
  }

  static create(
    module: WebAssembly.Module,
    options: HostOptions,
  ): Promise<AsyncRBel>;
  static create(
    module: WebAssembly.Module,
    sources?: ReadonlyMap<string, string | null>,
  ): Promise<RBel>;
  static async create(
    module: WebAssembly.Module,
    options: HostOptions | ReadonlyMap<string, string | null> = new Map(),
  ): Promise<RBel | AsyncRBel> {
    const maxSteps = "capabilities" in options ? options.maxSteps : undefined;
    if (
      maxSteps !== undefined &&
      (!Number.isSafeInteger(maxSteps) || maxSteps < 0)
    ) {
      throw new RangeError("Invalid RBel step limit");
    }
    const sources = "capabilities" in options ? options.sources : options;
    const capabilities = "capabilities" in options
      ? new Map(Object.entries(options.capabilities))
      : undefined;
    const jspi = WebAssembly as typeof WebAssembly & {
      Suspending: new (fn: typeof call) => WebAssembly.ImportValue;
      promising: Promising;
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

    const process = "capabilities" in options ? options.process : undefined;
    let retained: Uint8Array | undefined;
    function call(
      np: number,
      n: number,
      rp: number,
      len: number,
      out: number,
      cap: number,
    ) {
      // A null name with no buffers yields a runnable continuation. A
      // retained oversized reply always has a non-null output buffer.
      if (
        process && np === 0 && n === 0 && rp === 0 && len === 0 && out === 0 &&
        cap === 0
      ) {
        return new Promise<number>((resume) => {
          setTimeout(() => resume(process.signal?.aborted ? -1 : 0), 0);
        });
      }
      if (np === 0 && n === 0 && rp === 0 && len === 0) {
        const bytes = retained;
        retained = undefined;
        if (!bytes || bytes.length !== cap) return overflow;
        new Uint8Array(memory.buffer, out, cap).set(bytes);
        return cap;
      }
      retained = undefined;
      const name = decoder.decode(new Uint8Array(memory.buffer, np, n));
      const input = new Uint8Array(memory.buffer, rp, len);
      const texts = input[0] === textList;
      const scalar = input[0] === textPrefix;
      const request = scalar
        ? fieldDecoder.decode(input.subarray(1))
        : texts
        ? readList(input)
        : JSON.parse(decoder.decode(input));
      function respond(value: unknown, failed = false) {
        const bytes = failed
          ? encoder.encode(String(value) || "Host error")
          : texts ||
              (scalar && (value == null || typeof value === "string"))
          ? textReply(value)
          : encoder.encode(JSON.stringify(value ?? null));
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
    const pages = "capabilities" in options
      ? options.maxMemoryPages
      : undefined;
    const bounded = pages === undefined
      ? undefined
      : new WebAssembly.Memory({ initial: 128, maximum: pages });
    const instance = await WebAssembly.instantiate(module, {
      env: bounded ? { memory: bounded } : {},
      wasi_snapshot_preview1: wasi,
      rbel_host: {
        out_of_memory: () => {
          vm.#memoryFailed = true;
        },
        call: capabilities ? new jspi.Suspending(call) : call,
      },
    });
    const bridge = instance.exports as unknown as Bridge;
    const memory = bridge.memory;
    if (bounded && bounded !== memory) {
      throw Error("Expected the sandbox Wasm build");
    }
    if (process) {
      if (
        !bridge.rbel_process_quantum || !Number.isInteger(process.quantum) ||
        process.quantum <= 0 || process.quantum > 0xffffffff
      ) {
        throw Error("Invalid RBel process configuration");
      }
      bridge.rbel_process_quantum(process.quantum);
      for (const name of capabilities!.keys()) {
        const bytes = encoder.encode(name);
        const ptr = bridge.rbel_alloc(bytes.length);
        try {
          new Uint8Array(memory.buffer, ptr, bytes.length).set(bytes);
          if (!bridge.rbel_process_grant?.(ptr, bytes.length)) {
            throw Error("Invalid RBel process grant");
          }
        } finally {
          bridge.rbel_free(ptr, bytes.length);
        }
      }
    }
    if (maxSteps !== undefined) {
      if (!bridge.rbel_set_step_limit || !bridge.rbel_step_limit_exceeded) {
        throw Error("This RBel WebAssembly module lacks step metering");
      }
      bridge.rbel_set_step_limit(BigInt(maxSteps));
    }
    if ("capabilities" in options && options.datums) {
      if (!bridge.rbel_enable_datums) {
        throw Error("Rebuild RBel Wasm for datum support");
      }
      if (capabilities?.has("read-datum") || capabilities?.has("write-datum")) {
        throw Error("Datum codec names are reserved when datums are enabled");
      }
      bridge.rbel_enable_datums();
    }
    const vm = new RBel(bridge);
    if (!capabilities) return vm;

    const allowForms = Boolean(
      bounded && maxSteps !== undefined &&
        !sources && capabilities.size === 0 && bridge.rbel_eval_datum,
    );
    if ("capabilities" in options && options.prepareDatum) {
      if (!allowForms || !bridge.rbel_prepare_datum?.()) {
        throw Error("Cannot prepare a sandbox evaluator");
      }
    }
    return RBel.#asyncSession(vm, capabilities, jspi.promising, allowForms);
  }

  static #asyncSession(
    vm: RBel,
    capabilities: Map<string, Capability>,
    promising: Promising,
    allowForms: boolean,
  ): AsyncRBel {
    // One Wasm stack can be suspended at a time per persistent evaluator.
    let active = false;
    let closing: Promise<void> | undefined;
    async function invoke(op: Operation, source: string, texts: string[] = []) {
      if (closing) throw new Error("RBel evaluator is closed");
      if (active) throw new Error("RBel evaluator is busy");
      active = true;
      try {
        return await vm.#invoke(op, source, texts, promising);
      } catch (error) {
        if (vm.#memoryFailed) {
          vm.close();
          throw new MemoryLimitExceeded();
        }
        throw error;
      } finally {
        active = false;
      }
    }
    return {
      async load(path) {
        await invoke("rbel_load", path);
      },
      eval: (source) => invoke("rbel_eval", source),
      evalDatum: allowForms
        ? (form) => invoke("rbel_eval_datum", form)
        : undefined,
      evalList: (source, ...texts) =>
        invoke("rbel_eval_list", source, texts) as Promise<unknown[]>,
      evalText: (receiver, ...texts) =>
        invoke("rbel_eval_text", receiver, texts),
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
  /** Evaluate a list expression, or call a receiver with separate text arguments. */
  evalList(source: string, ...texts: string[]): unknown[] {
    return this.#invoke("rbel_eval_list", source, texts) as unknown[];
  }
  /** The receiver is code. Its arguments are passed separately as UTF-8 data. */
  evalText(receiver: string, text: string, ...more: string[]): unknown {
    return this.#invoke("rbel_eval_text", receiver, [text, ...more]);
  }
  close(): void {
    this.#bridge = undefined;
  }

  #invoke(
    operation: Operation,
    source: string,
    texts: string[] = [],
    promising?: Promising,
  ): unknown {
    const vm = this.#bridge;
    if (!vm) throw new Error("RBel evaluator is closed");
    const list = operation === "rbel_eval_list";
    const framed = list || texts.length > 1;
    if (framed) {
      // TextEncoder would silently replace an unpaired surrogate, which can
      // make two different request IDs identical.
      if (
        texts.some((text) => typeof text !== "string" || !text.isWellFormed())
      ) {
        throw new TypeError("Expected well-formed Unicode text arguments");
      }
      if (!list) operation = "rbel_eval_texts";
      if (!vm[operation]) {
        throw new Error(
          "Rebuild RBel Wasm for " +
            (list ? "list results" : "multiple text arguments"),
        );
      }
    }
    const run = promising?.(vm[operation]);
    const code = encoder.encode(source);
    const data = texts.map((text) => encoder.encode(text));
    const size = data.reduce(
      (n, bytes) => n + bytes.length + (framed ? 4 : 0),
      code.length,
    );
    if (size > 0x7fffffff) {
      throw new RangeError("RBel input exceeds Wasm allocation limit");
    }
    const input = vm.rbel_alloc(size);
    const output = vm.rbel_alloc(capacity);
    const release = () => {
      if (this.#memoryFailed) return;
      vm!.rbel_free(output, capacity);
      vm!.rbel_free(input, size);
    };
    function decode(bytes: Uint8Array) {
      if (list) return readList(bytes);
      if (bytes[0] === textPrefix) {
        return fieldDecoder.decode(bytes.subarray(1));
      }
      return JSON.parse(decoder.decode(bytes));
    }
    function resultOf(n: number) {
      if (vm!.rbel_step_limit_exceeded?.()) throw new StepLimitExceeded();
      if (
        n === overflow && operation !== "rbel_load" &&
        vm!.rbel_take_large_result
      ) {
        const length = vm!.rbel_take_large_result(output);
        if (length) {
          const memory = vm!.memory.buffer;
          const ptr = new DataView(memory).getUint32(output, true);
          try {
            return decode(new Uint8Array(memory, ptr, length));
          } finally {
            vm!.rbel_free(ptr, length);
          }
        }
      }
      if (n === overflow) throw new Error("RBel result exceeds 1 MiB");
      const result = new Uint8Array(vm!.memory.buffer, output, Math.abs(n));
      if (n < 0) throw new Error(decoder.decode(result));
      if (operation === "rbel_load") return;
      return decode(result);
    }
    let suspended = false;
    try {
      const bytes = new Uint8Array(vm.memory.buffer, input, size);
      bytes.set(code);
      // Keep the single argument ABI. Multiple strings each have a UTF-8 byte length.
      const lengths = framed
        ? new DataView(bytes.buffer, input, size)
        : undefined;
      let offset = code.length;
      for (const part of data) {
        if (lengths) {
          lengths.setUint32(offset, part.length, true);
          offset += 4;
        }
        bytes.set(part, offset);
        offset += part.length;
      }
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

// A leading "(" distinguishes a list of UTF-8 fields from a JSON request.
const textPrefix = "s".charCodeAt(0);
const textList = "(".charCodeAt(0);

function textReply(value: unknown): Uint8Array {
  if (value == null) return new Uint8Array();
  function encode(text: unknown) {
    if (typeof text !== "string" || !text.isWellFormed()) {
      throw Error("Expected well-formed Unicode text from host");
    }
    return encoder.encode(text);
  }
  if (typeof value === "string") return encode("s" + value);
  if (!Array.isArray(value)) {
    throw Error("Expected text, a list of text, or null");
  }
  const fields = value.map(encode);
  const size = fields.reduce((n, field) => n + 4 + field.length, 1);
  const bytes = new Uint8Array(size);
  bytes[0] = textList;
  const view = new DataView(bytes.buffer);
  let offset = 1;
  for (const field of fields) {
    view.setUint32(offset, field.length, true);
    bytes.set(field, offset + 4);
    offset += 4 + field.length;
  }
  return bytes;
}
