// Expand the two open operands of a library macro in a compiler-owned Bel world.
import { readFileSync, writeFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const [pkg, machine, reference, name, output] = process.argv.slice(2);
const { WasmValues } = await import(
  pathToFileURL(resolve(pkg, "literate/wasm-values.mjs"))
);
const vm = new WasmValues(new WebAssembly.Module(readFileSync(machine)), {
  pairCells: 4194304,
  randomSeed: 0n,
  hostSlots: 131072,
});
vm.choose(vm.encode("init"));
const h = vm.exports, ctx = h.stage_context();
const car = (x) => new DataView(h.memory.buffer).getInt32(x, true),
  cdr = (x) => new DataView(h.memory.buffer).getInt32(x + 4, true);
const pair = (x) => !!x && !(x & 7) && h.pair_valid(x);
function items(x, n = 1000) {
  const vals = [];
  while (pair(x) && vals.length < n) {
    vals.push(car(x));
    x = cdr(x);
  }
  return [vals, x];
}
const globals = new Map(), symbolNames = new Map();
function word(x) {
  if ((x & 7) !== 1) return null;
  if (!symbolNames.has(x)) symbolNames.set(x, vm.decode(x));
  return symbolNames.get(x);
}
const globe = cdr(car(ctx));
for (let p = globe; p; p = cdr(p)) {
  const row = car(p);
  globals.set(word(car(row)), cdr(row));
}
const g = JSON.parse(gunzipSync(readFileSync(reference)));
const addresses = new Map(), pending = [];
function bind(id, actual) {
  if (id >= 0) return;
  if (addresses.has(actual)) {
    if (addresses.get(actual) !== id) throw Error("different frozen graph");
    return;
  }
  addresses.set(actual, id);
  pending.push([actual, id]);
}
for (const [name, id] of Object.entries(g.roots)) bind(id, globals.get(name));
while (pending.length) {
  const [a, id] = pending.pop(), [left, right] = g.pairs[~id];
  bind(left, car(a));
  bind(right, cdr(a));
}
const mark = globals.get("vmark"), gensyms = new Map();
function variable(x) {
  if ((x & 7) === 1) return word(x);
  if (pair(x) && car(x) === mark) {
    if (!gensyms.has(x)) {
      vm.retain(x);
      gensyms.set(x, "$generated" + gensyms.size);
    }
    return gensyms.get(x);
  }
  return null;
}
function raw(x, level = 0) {
  if (x === 0) return null;
  let name = variable(x);
  if (name !== null) return name;
  if ((x & 7) === 2) return { char: String.fromCodePoint(x >>> 3) };
  if (level > 100) throw Error("deep datum");
  const [xs, tail] = items(x);
  const values = xs.map((v) => raw(v, level + 1));
  return tail ? { list: values, tail: raw(tail, level + 1) } : values;
}
let expansions = 0;
const stopCore = new Set([
  "fn",
  "let",
  "with",
  "withs",
  "do",
  "rfn",
  "if",
  "where",
  "dyn",
  "quote",
  "lit",
  "ccc",
  "thread",
  "after",
  "bquote",
]);
const dependencies = new Set(stopCore);
function expand(mac, forms, name) {
  let args = vm.list(mac, forms, 0, ctx, 0);
  let task = vm.allocate("bf-expand", args);
  let result = vm.allocate("bf-run", vm.list(task));
  vm.retain(result);
  dependencies.add(name);
  expansions++;
  return result;
}
function datatype(x) {
  let v = raw(x);
  return { q: v, ...(addresses.has(x) ? { ref: ~addresses.get(x) } : {}) };
}
function sequence(forms, env) {
  return forms.map((x) => walk(x, env));
}
function parameters(ps, env) {
  const v = variable(ps);
  if (!ps) return null;
  if (v !== null) {
    env.add(v);
    return v;
  }
  const [list, tail] = items(ps);
  // The specifier's predicate or default is evaluated in the scope bound so far.
  function one(p) {
    if (pair(p) && !variable(p)) {
      const [fields, end] = items(p), first = word(fields[0]);
      if (
        !end && (first === "o" || first === "t") &&
        (fields.length === 2 || fields.length === 3)
      ) {
        const pred = fields[2] === undefined ? null : walk(fields[2], env);
        return [
          first,
          parameters(fields[1], env),
          ...(fields.length === 3 ? [pred] : []),
        ];
      }
    }
    return parameters(p, env);
  }
  const out = list.map(one);
  return tail ? { list: out, tail: parameters(tail, env) } : out;
}
let nodes = 0;
function walk(x, env = new Set(), depth = 0) {
  if (++nodes > 250000 || depth > 120) throw Error("expansion limit");
  if (x === 0) return null;
  const v = variable(x);
  if (v !== null) {
    if (!env.has(v)) dependencies.add(v);
    return v;
  }
  if (!pair(x)) return raw(x);
  const head = car(x), xs = cdr(x), op = word(head);
  if (op === "quote") {
    const [a, t] = items(xs);
    return a.length === 1 && !t ? datatype(a[0]) : { slow: raw(x) };
  }
  if (op === "lit" || (head & 7) === 2) return datatype(x);
  const [args, extra] = items(xs);
  if (extra) return { slow: raw(x) };
  if (op === "fn" && !env.has(op) && args.length) {
    const locals = new Set(env);
    const ps = parameters(args[0], locals);
    return ["fn", ps, ...sequence(args.slice(1), locals)];
  }
  if (op === "rfn" && !env.has(op) && args.length >= 2) {
    const locals = new Set(env);
    let n = variable(args[0]);
    if (n === null) return { slow: raw(x) };
    locals.add(n);
    const ps = parameters(args[1], locals);
    return ["rfn", n, ps, ...sequence(args.slice(2), locals)];
  }
  if (op === "let" && !env.has(op) && args.length >= 2) {
    const locals = new Set(env),
      val = walk(args[1], env),
      ps = parameters(args[0], locals);
    return ["let", ps, val, ...sequence(args.slice(2), locals)];
  }
  if ((op === "with" || op === "withs") && !env.has(op) && args.length) {
    const locals = new Set(env), bindings = [], [bs, bad] = items(args[0]);
    if (bad || bs.length % 2) return { slow: raw(x) };
    for (let i = 0; i < bs.length; i += 2) {
      let val = walk(bs[i + 1], op === "with" ? env : locals);
      bindings.push(parameters(bs[i], locals), val);
    }
    return [op, bindings, ...sequence(args.slice(1), locals)];
  }
  if (op === "dyn" && args.length === 3) {
    const n = variable(args[0]);
    if (n === null) return { slow: raw(x) };
    let locals = new Set(env);
    locals.add(n);
    return ["dyn", n, walk(args[1], env), walk(args[2], locals)];
  }
  if (op === "where") return ["where", ...args.map((a) => walk(a, env))];
  if (op === "bquote") return { slow: raw(x) };
  if (op && !env.has(op) && !stopCore.has(op)) {
    const fn = globals.get(op);
    if (
      fn && pair(fn) && word(car(fn)) === "lit" && word(car(cdr(fn))) === "mac"
    ) return walk(expand(fn, xs, op), env, depth + 1);
  }
  return [walk(head, env), ...sequence(args, env)];
}
try {
  const form = vm.encode([name, "hole0", "hole1"]);
  vm.retain(form);
  const expression = walk(form);
  writeFileSync(
    output,
    JSON.stringify({
      name,
      expression,
      dependencies: [...dependencies].sort(),
    }),
  );
} finally {
  vm.destroy();
}
