/** Minimal, synchronous host for an immutable directory of RBel sources. */
export class RbelRuntime {
  private readonly instance: WebAssembly.Instance;
  private constructor(instance: WebAssembly.Instance) { this.instance = instance; }

  static async create(bytes: BufferSource, files: ReadonlyMap<string,string | null>,
      bindings: {resources?: ReadonlyMap<string,string>;
                 overrides?: ReadonlyMap<string,ReadonlyMap<string,string>>} = {}): Promise<RbelRuntime> {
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
        // New Wasm prefixes a single UTF-8 field with s. Cached builds quote the key.
        const input = decode(request,size);
        const single = input.startsWith('s');
        const key = single ? input.slice(1) : JSON.parse(input);
        const operation = decode(name,n);
        let text: string | null | undefined;
        if (operation === 'resolve-resource' && single) {
          const [owner, alias, id] = key.split('\0');
          text = bindings.overrides?.get(owner)?.get(alias) ?? bindings.resources?.get(id) ?? null;
        } else if (operation === 'read-source' && typeof key === 'string') {
          text = files.get(key);
        }
        if (single && text === null) return 0;
        const reply = text === undefined ? 'Source unavailable' : single ? 's' + text : JSON.stringify(text);
        const bytes = new TextEncoder().encode(reply);
        if (bytes.length > capacity) return -2147483648;
        new Uint8Array(memory.buffer,out,bytes.length).set(bytes);
        return text === undefined ? -bytes.length : bytes.length;
      } },
    });
    memory = result.instance.exports.memory as WebAssembly.Memory;
    const enable = result.instance.exports.rbel_enable_text_sources;
    if (typeof enable === 'function') enable();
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
      rbel_document_repl_texts?(init: number, p: number, n: number, o: number, cap: number): number;
      rbel_document_repl_init(p: number, n: number, o: number, cap: number): number;
      rbel_document_repl_submit(p: number, n: number, o: number, cap: number): number;
    };
    const input = new TextEncoder().encode(value), capacity = 1024 * 1024;
    const ptr = e.rbel_alloc(input.length + capacity);
    try {
      new Uint8Array(e.memory.buffer, ptr, input.length).set(input);
      // Guide can load an older deployed Wasm. Choose before changing REPL state.
      const init = name === 'rbel_document_repl_init';
      const texts = e.rbel_document_repl_texts;
      const length = texts ? texts(Number(init), ptr, input.length, ptr + input.length, capacity)
                           : e[name](ptr, input.length, ptr + input.length, capacity);
      if (length === -2147483648) throw new Error('RBel input or output exceeded its limit');
      const bytes = new Uint8Array(e.memory.buffer, ptr + input.length, Math.abs(length));
      const decoder = new TextDecoder('utf-8', {fatal:true, ignoreBOM:true});
      if (length < 0) throw new Error(decoder.decode(bytes));
      if (!texts) return JSON.parse(decoder.decode(bytes));
      const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
      const fields: string[] = [];
      for (let offset = 0; offset < length;) {
        if (length - offset < 4) throw new Error('Missing REPL field length');
        const size = view.getUint32(offset, true);
        offset += 4;
        if (size > length - offset) throw new Error('Truncated REPL field');
        fields.push(decoder.decode(bytes.subarray(offset, offset + size)));
        offset += size;
      }
      if (init && fields.length === 2) return {prompt: fields[0], editing: fields[1]};
      if (init || fields.length < 3) throw new Error('Invalid REPL reply');
      const [action, prompt, editing, ...lines] = fields;
      return {action, prompt, editing, lines};
    } finally { e.rbel_free(ptr, input.length + capacity); }
  }

}
