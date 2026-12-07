// Observe the guide's original dyn x selector at the direct evaluator's call boundary.
// The observer reads the arguments to bf-apply(function, args, env, ctx, k, machine).
import {execFileSync} from 'node:child_process';
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';

function observedModule(source, assembler) {
  // Read the bound parameters at the start of the evaluator body. Both the
  // argument-list and fixed-arity calling conventions have populated them.
  const entry = '(func $step-u-bf-apply ';
  const start = source.indexOf(entry);
  const next = source.indexOf('(func ', start + entry.length);
  const body = '(loop $self ';
  const pos = source.indexOf(body, start);
  if (!source.startsWith('(module ') || start < 0 || source.lastIndexOf(entry) !== start ||
      pos < start || (next >= 0 && pos >= next)) throw Error('cannot locate the generated bf-apply body');
  const reads = ['p', 'dp', 'dddp', 'ddddp'].map(slot => '(i32.load (local.get $r' + slot + '))');
  const insert = pos + body.length;
  const instrumented = (source.slice(0, insert) + '(call $observe ' + reads.join(' ') + ')' + source.slice(insert))
    .replace('(module ', '(module (import "guide" "observe" (func $observe (param i32 i32 i32 i32))) ');
  const work = mkdtempSync(join(tmpdir(), 'rbel-dyn-x-'));
  try {
    const wat = join(work, 'case.wat'), wasm = join(work, 'case.wasm');
    writeFileSync(wat, instrumented);
    execFileSync(assembler, [wat, '-o', wasm], {timeout: 10000});
    const module = new WebAssembly.Module(readFileSync(wasm));
    if (WebAssembly.Module.imports(module).length !== 1) throw Error('unexpected Wasm imports');
    return module;
  } finally {
    rmSync(work, {recursive: true, force: true});
  }
}

function run(module, selector) {
  // Stop by object identity so a runtime trap or unrelated exception cannot match.
  const witnessed = new Error('observed recurring append call');
  const wasm = new WebAssembly.Instance(module, {guide: {observe}}).exports;
  if (wasm.rbel_abi_version() !== 2 || wasm.runtime_init(4194304, 262144, 65536, 65536, 512) !== 0) {
    throw Error('cannot initialize the ABI2 evaluator');
  }
  const memory = new DataView(wasm.memory.buffer);
  const car = p => memory.getUint32(p, true);
  const cdr = p => memory.getUint32(p + 4, true);
  // These roots live for this selector's single, disposable Wasm instance.
  // Keep identities comparable even if a changed program returns and collects.
  function retain(value) {
    if (!wasm.root_retain(value)) throw Error('cannot retain observed value');
    return value;
  }

  // Only these few ASCII symbols and one selector list are needed from ABI2.
  function symbol(name) {
    let chars = 0;
    for (const c of [...name].reverse()) chars = wasm.join((c.charCodeAt(0) << 3) | 2, chars);
    const value = wasm.intern(chars);
    if (wasm.completion_status()) throw Error('cannot intern ' + name);
    return retain(value);
  }
  const x = symbol('x'), a = symbol('a'), append = symbol('append');
  const lit = symbol('lit'), clo = symbol('clo'), t = symbol('t');

  function spine(list) {
    const nodes = [];
    for (let p = list; p; p = cdr(p)) {
      if (!wasm.pair_valid(p) || nodes.length === 4096) throw Error('invalid observed list');
      nodes.push(p);
    }
    return nodes;
  }
  function binding(name, env) {
    for (const node of spine(env)) {
      const cell = car(node);
      if (wasm.pair_valid(cell) && car(cell) === name) return cell;
    }
    return 0;
  }
  let calls = 0, activeCell = 0, appendClosure = 0, previousStack = 0;
  const depths = [];
  function observe(fn, args, ctx, stack) {
    if (++calls > 100000) throw Error('application budget exhausted before recurrence');
    const context = spine(ctx).map(car);
    const cell = binding(x, context[2]);
    if (!cell || cdr(cell) !== a) return;
    if (!activeCell) {
      activeCell = retain(cell);
      const appendBinding = binding(append, cdr(context[0]));
      if (!appendBinding) throw Error('published append is unbound');
      appendClosure = retain(cdr(appendBinding));
      const [tag, type] = spine(appendClosure).map(car);
      if (tag !== lit || type !== clo) throw Error('published append is not a closure');
    }
    if (fn !== appendClosure || cell !== activeCell) return;
    const operands = spine(args).map(car);
    if (operands.length !== 2 || operands.some(v => v !== 0)) return;

    // Each recursive entry must still be waiting for the previous one. Bel's
    // continuation lists are persistent and the Wasm collector is nonmoving.
    const continuations = spine(stack);
    const added = continuations.indexOf(previousStack);
    if (!stack || (previousStack && (added <= 0 || continuations.length !== depths.at(-1) + added))) {
      throw Error('repeated append call did not extend its previous continuation');
    }
    previousStack = retain(stack);
    depths.push(continuations.length);
    if (depths.length === 8) throw witnessed;
  }
  try {
    const answer = wasm.choose_args(wasm.join(symbol('mod-example-' + selector), 0));
    if (wasm.completion_status() || (answer !== 0 && answer !== t)) {
      throw Error('selector failed or returned an invalid comparison');
    }
    return {outcome: 'returned', matched: answer === t};
  } catch (error) {
    if (error !== witnessed) throw error;
    return {outcome: 'recurrence', function: 'append', arguments: [null, null],
      dynamic_binding: ['x', 'a'], continuation_depths: depths};
  }
}

const [wat, assembler, selector] = process.argv.slice(2);
if (!/^\d+$/.test(selector)) throw Error('expected a numeric example selector');
console.log(JSON.stringify(run(observedModule(readFileSync(wat, 'utf8'), assembler), selector)));
