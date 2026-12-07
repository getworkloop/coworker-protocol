// ABI2 value transport and explicit host roots. No language evaluation.
import {attachLiveCompiler} from './live-bodies.mjs';

export class WasmValues {
  constructor(module, configuration = {}) {
    if (WebAssembly.Module.imports(module).length) throw Error('rbel modules must have no imports');
    this.instance = new WebAssembly.Instance(module);
    this.exports = this.instance.exports;
    this.tokens = new Set();
    for (const name of ['choose_args', 'join', 'intern', 'symbolname', 'memory', 'rbel_abi_version',
      'runtime_init', 'root_retain', 'root_release', 'pair_valid', 'value_kind', 'completion_status']) {
      if (!this.exports[name]) throw Error(`missing ABI2 Wasm export: ${name}`);
    }
    if (this.exports.rbel_abi_version() !== 2) throw Error('incompatible rbel value ABI');
    const {pairCells = 2097152, rootSlots = 262144, hostSlots = 65536,
      symbolSlots = 65536, callLimit = 512} = configuration;
    const status = this.exports.runtime_init(pairCells, rootSlots, hostSlots, symbolSlots, callLimit);
    if (status !== 0) throw Error(`rbel initialization failed (status ${status})`);
    if (this.exports.rbel_live_table) {
      if (configuration.liveBodies === false) this.exports.rbel_live_mode(0);
      else attachLiveCompiler(this.exports, configuration.liveLinkTiming);
    }
    this.pairCells = pairCells;
    if (this.exports.random_seed) {
      const seed = configuration.randomSeed ?? globalThis.crypto?.getRandomValues(new BigUint64Array(1))[0];
      if (seed !== undefined) this.exports.random_seed(seed);
    }
  }
  retain(value) {
    const kind = this.exports.value_kind(value);
    if (!kind) throw Error('invalid value to retain');
    // Immediate characters and nil cannot be collected; symbols can be weak.
    if (kind === 1 || kind === 3) {
      const handle = Object.freeze({owner:this, token:0n}); this.tokens.add(handle); return handle;
    }
    const token = this.exports.root_retain(value);
    if (token === 0n) throw Error('host root capacity exhausted or invalid value');
    const handle = Object.freeze({owner:this, token});
    this.tokens.add(handle);
    return handle;
  }
  release(handle) {
    if (!handle || handle.owner !== this) return false;
    if (!this.tokens.delete(handle)) return false;
    if (handle.token === 0n) return true;
    return this.exports.root_release(handle.token) === 1;
  }
  withRoots(values, operation) {
    const roots = [];
    try {
      for (const value of values) {
        const kind = this.exports.value_kind(value);
        if (kind !== 1 && kind !== 3) roots.push(this.retain(value));
      }
      const result = operation();
      if (result && typeof result.then === 'function') {
        throw Error('withRoots callback must be synchronous; retain across awaits explicitly');
      }
      return result;
    } finally {
      for (let i = roots.length - 1; i >= 0; --i) this.release(roots[i]);
    }
  }
  checkCompletion() {
    const status = this.exports.completion_status();
    if (status === 0) return;
    const diagnostic = {status, value:this.exports.error_value(), kind:this.exports.error_kind(),
      site:this.exports.error_site(), function:this.exports.error_function()};
    let payload = {raw:diagnostic.value};
    if (!this.formattingError) {
      this.formattingError = true;
      try { payload = this.decodeRooted(diagnostic.value,0,{nodes:0},true); } catch {}
      finally { this.formattingError = false; }
    }
    let source = '<ast>', name = String(diagnostic.function), line = 0;
    const text = (address,length) => {
      if (address + length > this.exports.memory.buffer.byteLength) return '<invalid diagnostic>';
      return new TextDecoder('utf-8',{fatal:true}).decode(new Uint8Array(this.exports.memory.buffer,address,length));
    };
    if (this.exports.diag_source_addr) {
      source = text(this.exports.diag_source_addr(diagnostic.function),this.exports.diag_source_len(diagnostic.function));
      name = text(this.exports.diag_function_addr(diagnostic.function),this.exports.diag_function_len(diagnostic.function));
      line = this.exports.diag_line(diagnostic.function);
    }
    const rendered = Array.isArray(payload) && payload.every(v => v && typeof v.char === 'string')
      ? payload.map(v=>v.char).join('') : JSON.stringify(payload);
    const error = Error(`${source}:${line || '?'}: ${name}: ${rendered} (form starts here; site ${diagnostic.site})`);
    error.rbel = {status:diagnostic.status,kind:diagnostic.kind,site:diagnostic.site,
      function:diagnostic.function,source,line,name,payload};
    throw error;
  }
  allocate(name, ...values) {
    const value = this.exports[name](...values);
    this.checkCompletion();
    return value;
  }
  choose(value) {
    return this.allocate('choose_args', this.list(value));
  }
  fileName(name) {
    if (name === null) return 0;
    if (typeof name !== 'string' || !name.length) throw Error('expected a nonempty Bel file name');
    return this.encode(Array.from(name, char => ({char})));
  }
  writeFile(name, bytes, bitLength = bytes.length * 8) {
    if (!this.exports.file_put) throw Error('module has no Bel file volume');
    if (!(bytes instanceof Uint8Array) || !Number.isSafeInteger(bitLength) ||
        bitLength < 0 || bitLength > bytes.length * 8) throw Error('invalid file data or bit length');
    if (bitLength > this.pairCells) throw Error('file exceeds Wasm pair capacity');
    const key = this.fileName(name);
    this.withRoots([key], () => {
      let bits = 0;
      for (let i = bitLength - 1; i >= 0; --i) {
        const bit = (bytes[Math.floor(i / 8)] >> (7 - i % 8)) & 1;
        bits = this.allocate('join', ((48 + bit) << 3) | 2, bits);
      }
      this.allocate('file_put', this.list(key, bits));
    });
  }
  readFileBits(name) {
    if (!this.exports.file_get) throw Error('module has no Bel file volume');
    const result = this.allocate('file_get', this.list(this.fileName(name)));
    if (!result) throw Error('Bel file does not exist');
    const memory = new DataView(this.exports.memory.buffer);
    let next = memory.getInt32(result + 4, true), bitLength = 0;
    const bytes = [];
    while (next) {
      if (!this.pairp(next) || bitLength >= memory.byteLength / 8) throw Error('invalid Bel file data');
      const bit = memory.getInt32(next, true);
      if (bit !== ((48 << 3) | 2) && bit !== ((49 << 3) | 2)) throw Error('invalid Bel file bit');
      if (bitLength % 8 === 0) bytes.push(0);
      if (bit === ((49 << 3) | 2)) bytes[bytes.length - 1] |= 1 << (7 - bitLength % 8);
      ++bitLength;
      next = memory.getInt32(next + 4, true);
    }
    return {bytes: Uint8Array.from(bytes), bitLength};
  }
  readFile(name) {
    return this.readFileBits(name).bytes;
  }
  pairp(value) { return this.exports.pair_valid(value) === 1; }
  fields(value, limit = 32) {
    const fields = [];
    while (value !== 0) {
      if (fields.length >= limit || !this.pairp(value)) throw Error('invalid or bounded list');
      const view = new DataView(this.exports.memory.buffer);
      fields.push(view.getInt32(value, true));
      value = view.getInt32(value + 4, true);
    }
    return fields;
  }
  list(...values) { return this.listValues(values); }
  listValues(values) {
    return this.withRoots(values, () => {
      let tail = 0;
      for (let i = values.length - 1; i >= 0; --i) tail = this.allocate('join', values[i], tail);
      return tail;
    });
  }
  encode(value, depth = 0, budget = {nodes:0}) {
    if (++budget.nodes > 1048576 || depth > 128) throw Error('input resource bound');
    if (value === null) return 0;
    if (typeof value === 'string') {
      if (Array.from(value).length > 4096) throw Error('symbol name bound');
      return this.allocate('intern', this.encode(Array.from(value, char => ({char})), depth + 1, budget));
    }
    if (Array.isArray(value)) {
      const encoded = [], roots = [];
      try {
        for (const item of value) {
          const raw = this.encode(item, depth + 1, budget);
          const kind=this.exports.value_kind(raw);
          if (kind!==1 && kind!==3) roots.push(this.retain(raw));
          encoded.push(raw);
        }
        return this.listValues(encoded);
      } finally { for (const root of roots) this.release(root); }
    }
    if (value && typeof value === 'object' && Object.keys(value).length === 1) {
      if (typeof value.char === 'string' && Array.from(value.char).length === 1) {
        const cp = value.char.codePointAt(0);
        if (cp >= 0xd800 && cp <= 0xdfff) throw Error('invalid scalar');
        return (cp << 3) | 2;
      }
      if (Array.isArray(value.pair) && value.pair.length === 2) {
        const head = this.encode(value.pair[0], depth + 1, budget);
        return this.withRoots([head], () => this.allocate('join', head,
          this.encode(value.pair[1], depth + 1, budget)));
      }
    }
    throw Error('unsupported transport value');
  }
  decode(value, depth = 0, budget = {nodes:0}) {
    return this.withRoots([value], () => this.decodeRooted(value, depth, budget));
  }
  decodeRooted(value, depth, budget, diagnosticOnly = false) {
    if (++budget.nodes > 1048576 || depth > 128) throw Error('output resource bound');
    const kind = this.exports.value_kind(value);
    if (kind === 1) return null;
    if (kind === 3) return {char:String.fromCodePoint(value >>> 3)};
    if (kind === 5) return {stream: true};
    if (kind === 2) {
      const name = diagnosticOnly ? this.exports.symbol_name_view(value) : this.allocate('symbolname', value);
      return this.fields(name, 4096).map(c => {
        if (this.exports.value_kind(c) !== 3) throw Error('invalid symbol transport');
        return String.fromCodePoint(c >>> 3);
      }).join('');
    }
    if (kind === 4) {
      const values = [];
      while (value !== 0) {
        if (++budget.nodes > 1048576) throw Error('output list resource bound');
        if (!this.pairp(value)) {
          return values.reduceRight((d,a) => ({pair:[a,d]}), this.decodeRooted(value, depth + 1, budget, diagnosticOnly));
        }
        const view = new DataView(this.exports.memory.buffer);
        const head = view.getInt32(value,true), tail = view.getInt32(value+4,true);
        values.push(this.decodeRooted(head,depth+1,budget,diagnosticOnly));
        value = tail;
      }
      return values;
    }
    throw Error('invalid Wasm value');
  }
  resume(continuation, reply) {
    return this.withRoots([continuation], () => {
      const tag = this.encode('resume');
      return this.withRoots([tag], () => {
        const answer = this.encode(reply);
        return this.choose(this.list(tag, continuation, answer));
      });
    });
  }
  call(value) { return this.decode(this.choose(this.encode(['call',value]))); }
  destroy() {
    if (this.exports) for (const root of [...this.tokens]) this.release(root);
    this.instance = null; this.exports = null;
  }
}

// WAT is a tree of characters, often with shared subtrees. Validate it before
// publishing any bytes, retaining only packed UTF-8 chunks during traversal.
export function characterTree(root, memory, pairp) {
  const pending = [root], chunks = [];
  const view = new DataView(memory.buffer);
  const chunkSize = 64 * 1024;
  let chunk = Buffer.allocUnsafe(chunkSize), used = 0, bytes = 0, steps = 0;
  while (pending.length) {
    if (++steps > 268435456) throw Error('compiler output traversal limit');
    const value = pending.pop();
    if (value === 0) continue;
    if ((value & 7) === 2) {
      const scalar = value >>> 3;
      if (scalar > 0x10ffff || (scalar >= 0xd800 && scalar <= 0xdfff))
        throw Error('invalid output character');
      const width = scalar < 0x80 ? 1 : scalar < 0x800 ? 2 : scalar < 0x10000 ? 3 : 4;
      bytes += width;
      if (bytes > 64 * 1024 * 1024) throw Error('compiler output exceeds 64 MiB');
      if (used + width > chunkSize) {
        chunks.push(chunk.subarray(0, used));
        chunk = Buffer.allocUnsafe(chunkSize);
        used = 0;
      }
      if (width === 1) chunk[used++] = scalar;
      else used += chunk.write(String.fromCodePoint(scalar), used);
    } else if (pairp(value)) {
      if (pending.length >= 1048576) throw Error('compiler output nesting limit');
      pending.push(view.getInt32(value + 4, true), view.getInt32(value, true));
    } else throw Error('compiler output must be a character tree');
  }
  if (used) chunks.push(chunk.subarray(0, used));
  return chunks;
}
