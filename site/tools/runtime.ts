/** Minimal, synchronous host for an immutable directory of RBel sources. */
export class RbelRuntime {
  private constructor(private readonly instance: WebAssembly.Instance) {}

  static async create(bytes: BufferSource, files: ReadonlyMap<string,string>): Promise<RbelRuntime> {
    const directories = new Set<string>();
    for (const key of files.keys()) {
      if (key.endsWith('/MAIN.rbel.md')) directories.add(key.slice(0, -'/MAIN.rbel.md'.length));
      if (key === 'MAIN.rbel.md') directories.add('');
    }
    let memory: WebAssembly.Memory;
    const view = () => new DataView(memory.buffer);
    const wasi = new Proxy<Record<string, (...args: number[]) => number>>({}, {
      get(_target, name) {
        if (name === 'random_get') return (ptr: number, len: number) => {
          const target = new Uint8Array(memory.buffer, ptr, len);
          for (let i = 0; i < len; i += 65536) crypto.getRandomValues(target.subarray(i, i + 65536));
          return 0;
        };
        if (name === 'args_sizes_get' || name === 'environ_sizes_get') return (a: number, b: number) => {
          view().setUint32(a, 0, true); view().setUint32(b, 0, true); return 0;
        };
        if (name === 'args_get' || name === 'environ_get') return () => 0;
        if (name === 'clock_time_get') return (_id: number, _precision: bigint, out: number) => {
          view().setBigUint64(out, BigInt(Date.now()) * 1000000n, true); return 0;
        };
        if (name === 'proc_exit') return (code: number) => { throw new Error(`WASI exit ${code}`); };
        return () => 8;
      },
    });
    const result = await WebAssembly.instantiate(bytes, {
      wasi_snapshot_preview1: wasi,
      rbel_host: { call(name: number, n: number, request: number, size: number, out: number, capacity: number) {
        const decode = (p: number, len: number) => new TextDecoder().decode(new Uint8Array(memory.buffer,p,len));
        const key = JSON.parse(decode(request,size));
        const text = decode(name,n) === 'read-source' && typeof key === 'string' ? files.get(key) ?? (directories.has(key) ? null : undefined) : undefined;
        const bytes = new TextEncoder().encode(text === undefined ? 'Source unavailable' : JSON.stringify(text));
        if (bytes.length > capacity) return -2147483648;
        new Uint8Array(memory.buffer,out,bytes.length).set(bytes);
        return text === undefined ? -bytes.length : bytes.length;
      } },
    });
    memory = result.instance.exports.memory as WebAssembly.Memory;
    return new RbelRuntime(result.instance);
  }

  documentReplInit(source: string): {prompt: string; editing: string} {
    return this.documentReplCall('rbel_document_repl_init', 'file\0'+source) as {prompt: string; editing: string};
  }

  documentReplSubmit(text: string): {action: string; prompt: string; editing: string; lines: string[]} {
    return this.documentReplCall('rbel_document_repl_submit', text) as {action: string; prompt: string; editing: string; lines: string[]};
  }

  private documentReplCall(name: 'rbel_document_repl_init' | 'rbel_document_repl_submit', value: string): unknown {
    const e = this.instance.exports as unknown as {
      memory: WebAssembly.Memory; rbel_alloc(n: number): number; rbel_free(p: number, n: number): void;
      rbel_document_repl_init(p: number, n: number, o: number, cap: number): number;
      rbel_document_repl_submit(p: number, n: number, o: number, cap: number): number;
    };
    const input = new TextEncoder().encode(value), capacity = 1024 * 1024;
    const ptr = e.rbel_alloc(input.length + capacity);
    try {
      new Uint8Array(e.memory.buffer, ptr, input.length).set(input);
      const length = e[name](ptr, input.length, ptr + input.length, capacity);
      if (length === -2147483648) throw new Error('RBel input or output exceeded its limit');
      const result = new TextDecoder('utf-8', {fatal:true}).decode(new Uint8Array(e.memory.buffer, ptr + input.length, Math.abs(length)));
      if (length < 0) throw new Error(result);
      return JSON.parse(result);
    } finally { e.rbel_free(ptr, input.length + capacity); }
  }

}
