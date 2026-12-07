import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from '../../../../literate/wasm-values.mjs';

const vm = new WasmValues(new WebAssembly.Module(readFileSync(process.argv[2])));
try {
  const payload = vm.list(vm.encode('peer-only'));
  vm.choose(vm.list(payload));
  assert.throws(() => vm.choose(vm.encode('abort')), /aborted/);
  assert.equal(vm.decode(vm.choose(vm.encode('saved'))), 't');
  assert.equal(vm.exports.collect(), 0);
  assert.equal(vm.pairp(payload), false, 'a continuation retained an abandoned peer');
} finally {
  vm.destroy();
}
