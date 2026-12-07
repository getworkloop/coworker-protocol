import assert from 'node:assert/strict';
import {readFileSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {WasmValues} from '../../../../literate/wasm-values.mjs';

const [binary, directory] = process.argv.slice(2);
const module = new WebAssembly.Module(readFileSync(binary));
const file = join(directory, 'round-trip.bin');
const bytes = Uint8Array.of(0x80, 0x00, 0x7f, 0xff);
const vm = new WasmValues(module, {pairCells: 32768});
try {
  writeFileSync(file, bytes);
  vm.writeFile('input', readFileSync(file));
  for (const invalid of [-1, 0x100000001, 4.5, Number.MAX_SAFE_INTEGER + 1]) {
    assert.throws(() => vm.writeFile('input', bytes, invalid), /bit length/);
  }
  assert.throws(() => vm.writeFile('input', new Uint8Array(8192)), /pair capacity/);
  assert.deepEqual(vm.decode(vm.choose(vm.encode('copy'))), 'done');
  assert.deepEqual(vm.readFile('copy'), bytes);
  const handles = [];
  function open() {
    const stream = vm.choose(vm.encode('open'));
    handles.push(vm.retain(stream));
    return stream;
  }
  function call(op, stream) {
    return vm.decode(vm.choose(vm.allocate('join', vm.encode(op), stream)));
  }
  const a = open(), b = open();
  vm.exports.collect();
  assert.equal(call('type', a), 'stream');
  assert.equal(call('inspect', a), 'type-error');
  assert.equal(call('status', a), 'in');
  assert.deepEqual(call('read', a), {char:'1'});
  assert.deepEqual(call('read', a), {char:'0'});
  assert.deepEqual(call('read', b), {char:'1'});
  assert.equal(call('close', a), null);
  assert.equal(call('status', a), 'closed');
  assert.throws(() => call('read', a), /wrong-stream-direction/);
  assert.deepEqual(call('read', b), {char:'0'});
  for (const handle of handles) vm.release(handle);
  for (const [op, error] of [['read-only','wrong-stream-direction'], ['wrong-bit','invalid-bit'],
                              ['missing','file-not-found'], ['fabricated','type-error']]) {
    assert.equal(vm.decode(vm.choose(vm.encode(op))), error);
  }
  vm.writeFile(null, Uint8Array.of(0xa0), 3);
  assert.equal(vm.decode(vm.choose(vm.encode('stdio'))), 'done');
  assert.deepEqual(vm.readFileBits(null), {bytes:Uint8Array.of(0xa0), bitLength:3});
  vm.writeFile('input', new Uint8Array());
  assert.equal(vm.decode(vm.choose(vm.encode('copy'))), 'done');
  assert.equal(vm.readFile('copy').length, 0);
  writeFileSync(file, vm.readFile(null));
} finally {
  vm.destroy();
}
const fresh = new WasmValues(module);
try {
  assert.throws(() => fresh.readFile('copy'), /does not exist/);
  fresh.writeFile('input', readFileSync(file));
  assert.equal(fresh.decode(fresh.choose(fresh.encode('copy'))), 'done');
  assert.deepEqual(fresh.readFile('copy'), Uint8Array.of(0xa0));
} finally {
  fresh.destroy();
}
