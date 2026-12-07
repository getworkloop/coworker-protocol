// Exercise PG's own evaluator inside the compiled program. Keep returned Bel
// objects in the same Wasm heap across calls, including the saved continuation.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {WasmValues} from './wasm-values.mjs';

const module = new WebAssembly.Module(readFileSync(process.argv[2]));
const vm = new WasmValues(module, {pairCells: 4194304});
const handles = [];
const checks = {};

function keep(value) {
  handles.push(vm.retain(value));
  return value;
}

function data(value) { return keep(vm.encode(value)); }
function list(...values) { return keep(vm.list(...values)); }
function quote(raw) { return list(data('quote'), raw); }

function check(name, actual, expected) {
  assert.deepEqual(actual, expected, name);
  checks[name] = actual;
}

try {
  check('quoted-list', vm.decode(vm.choose(data(['quote', ['a', 'b']]))), ['a', 'b']);
  check('no-nil', vm.decode(vm.choose(data(['no', null]))), 't');
  check('dynamic-x-shadows-no-parameter',
    vm.decode(vm.choose(data(['dyn', 'x', ['quote', 'a'], ['no', null]]))), null);
  check('other-dynamic-binding-preserves-no',
    vm.decode(vm.choose(data(['dyn', 'other', ['quote', 'a'], ['no', null]]))), 't');
  const updateDynamicX = ['xdr', ['car', ['where', 'x']], ['quote', 'b']];
  check('dynamic-x-cell-mutation',
    vm.decode(vm.choose(data(['dyn', 'x', ['quote', 'a'],
      [['lit', 'clo', null, ['ignored'], 'x'], updateDynamicX]]))), 'b');

  // The list call is still waiting for its second argument at capture time.
  // Resuming must reconstruct that caller even after choose has returned.
  const captured = keep(vm.choose(data(['list', ['quote', 'a'],
    ['ccc', ['lit', 'clo', null, ['k'], 'k']]])));
  const [head, continuation] = vm.fields(captured);
  check('captured-list-head', vm.decode(head), 'a');
  check('captured-continuation', vm.decode(vm.fields(continuation)[1]), 'cont');
  for (const value of ['z', 'w']) {
    const expression = list(quote(continuation), quote(data(value)));
    check(`resume-${value}`, vm.decode(vm.choose(expression)), ['a', value]);
  }

  const shared = list(0);
  vm.choose(list(data('thread'), list(data('xar'), quote(shared), quote(data('ran')))));
  check('thread-mutated-shared-pair', vm.decode(shared), ['ran']);
} finally {
  for (const handle of handles.reverse()) vm.release(handle);
  vm.destroy();
}

if (process.argv[3]) {
  const textModule = new WebAssembly.Module(readFileSync(process.argv[3]));
  const reader = new WasmValues(textModule, {pairCells: 4194304});
  function evaluate(text) {
    return reader.choose(reader.encode(Array.from(text, char => ({char}))));
  }
  try {
    check('read-and-evaluate-text', reader.decode(evaluate('(no nil)')), 't');
    // The shared datum from the guide's (set x ...) example. Compare handles
    // before decoding so equal-looking copies cannot pass this check.
    const result = evaluate("'(a #1=(b) #1 c)");
    reader.withRoots([result], () => {
      const fields = reader.fields(result);
      assert.equal(fields.length, 4);
      const [a, first, second, c] = fields;
      check('shared-pair-content', [a, first, c].map(x => reader.decode(x)), ['a', ['b'], 'c']);
      check('shared-pair-identity', first === second, true);
    });
  } finally {
    reader.destroy();
  }
}
console.log(JSON.stringify({imports: WebAssembly.Module.imports(module), checks}));
