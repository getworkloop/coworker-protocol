import { readFileSync, writeFileSync } from "node:fs";
import { compileLocalBlock } from "./local-blocks.mjs";
import { minimize } from "./transitions.mjs";
import { StateKeys } from "./state-keys.mjs";
import { gunzipSync } from "node:zlib";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const [pkg, wasm, sitesFile, reference, output, depthText, budgetText] = process
  .argv.slice(2);
const { WasmValues } = await import(
  pathToFileURL(resolve(pkg, "literate/wasm-values.mjs"))
);
const graph = JSON.parse(gunzipSync(readFileSync(reference)));
const vm = new WasmValues(new WebAssembly.Module(readFileSync(wasm)), {
  pairCells: 4194304,
  randomSeed: 0n,
});
const depth = Number(depthText), totalBudget = Number(budgetText);
let remaining = totalBudget;
const h = vm.exports;
const wordMap = new Map();
function word(v) {
  if (!v || (v & 7) !== 1) return undefined;
  if (!wordMap.has(v)) wordMap.set(v, vm.decode(v));
  return wordMap.get(v);
}
const pair = (v) => v > 0 && !(v & 7) && h.pair_valid(v);
const field = (v, n) => new DataView(h.memory.buffer).getInt32(v + 4 * n, true);
const head = (v) => field(v, 0), tail = (v) => field(v, 1);
function list(v, limit = 96) {
  const out = [];
  while (pair(v) && out.length < limit) {
    out.push(head(v));
    v = tail(v);
  }
  return v ? null : out;
}
vm.choose(vm.encode("init"));
const ctx = h.stage_context(),
  world = tail(head(ctx)),
  globals = new Map(),
  frozen = new Map(),
  todo = [];
for (let xs = world; xs; xs = tail(xs)) {
  const cell = head(xs);
  const name = word(head(cell));
  // Only these bindings are checked against the live program. The oracle's
  // own entry point belongs to the build and can be shadowed by the caller.
  if (Object.hasOwn(graph.roots, name)) globals.set(name, tail(cell));
}
function bind(id, v) {
  if (id >= 0) return;
  if (frozen.has(v)) {
    if (frozen.get(v) !== ~id) throw Error("different reference graph");
    return;
  }
  if (!pair(v)) throw Error("missing reference pair");
  frozen.set(v, ~id);
  todo.push([v, id]);
}
for (const [name, id] of Object.entries(graph.roots)) {
  bind(id, globals.get(name));
}
while (todo.length) {
  const [v, id] = todo.pop(), [a, d] = graph.pairs[~id];
  bind(a, head(v));
  bind(d, tail(v));
}
const symbolIndex = new Map(graph.symbols.map((s, i) => [s, i]));
function anchor(v, inputs) {
  if (!v || (v >= 0 && (v & 7) === 2)) return ["value", v];
  const name = word(v);
  if (name !== undefined) {
    if (symbolIndex.has(name)) return ["symbol", symbolIndex.get(name)];
    if (inputs.sourceWords.has(name)) {
      return ["source", inputs.sourceWords.get(name)];
    }
    throw Error("symbol beyond arguments and reference");
  }
  if (frozen.has(v)) return ["frozen", frozen.get(v)];
  if (inputs.pairs.has(v)) return ["input", inputs.pairs.get(v)];
  return null;
}
// Give every argument pair a unique position, including shared tails.
function parameters(argv) {
  const inputs = { pairs: new Map(), sourceWords: new Map() }, nodes = [];
  function visit(v) {
    const name = word(v);
    if (
      name !== undefined && !symbolIndex.has(name) &&
      !inputs.sourceWords.has(name)
    ) {
      if (inputs.sourceWords.size >= 24 || !/^[!-~]{1,48}$/.test(name)) {
        throw Error("unsupported source identifier");
      }
      inputs.sourceWords.set(name, inputs.sourceWords.size);
    }
    const known = anchor(v, inputs);
    if (known) return known;
    if (!pair(v) || nodes.length >= 96) throw Error("unsupported input");
    const i = nodes.length;
    inputs.pairs.set(v, i);
    nodes.push(null);
    nodes[i] = [visit(head(v)), visit(tail(v))];
    return ["input", i];
  }
  return { root: visit(argv), nodes, inputs };
}
// Negative handles are fresh compiler-private pairs. Every positive pair must
// refer back to the checked library or to an original argument.
function recipe(raw, inputs) {
  const seen = new Map(), active = new Set(), nodes = [];
  function visit(v) {
    if (v >= 0) {
      const known = anchor(v, inputs);
      if (!known) throw Error("result depends on external pair");
      return known;
    }
    if (h.stage_fact(4 + (~v))) throw Error("lexical result");
    if (active.has(v)) throw Error("cyclic fresh result");
    if (seen.has(v)) return ["new", seen.get(v)];
    if (nodes.length >= 192) throw Error("large result");
    const i = nodes.length;
    seen.set(v, i);
    active.add(v);
    nodes.push(null);
    nodes[i] = [visit(h.stage_edge(~v, 0)), visit(h.stage_edge(~v, 1))];
    active.delete(v);
    return ["new", i];
  }
  return { root: visit(raw), nodes };
}
const results = [], skipped = [];
for (const { name, values, syntax } of JSON.parse(readFileSync(sitesFile))) {
  if (remaining <= 0) break;
  const selected = globals.get(name);
  if (!frozen.has(selected)) continue;
  let fn = selected;
  if (syntax) {
    const macro = list(selected, 3);
    if (!macro || macro.length !== 3 || word(macro[1]) !== "mac") continue;
    fn = macro[2];
  }
  if (
    !frozen.has(fn) || list(fn, 6)?.length !== 5 ||
    word(head(tail(fn))) !== "clo"
  ) continue;
  const roots = [];
  let machine = null;
  try {
    const raw = values.map((v) => {
      const x = vm.encode(v);
      roots.push(vm.retain(x));
      return x;
    });
    const argv = vm.list(...raw);
    roots.push(vm.retain(argv));
    const p = parameters(argv);
    let calls = 0, maxSteps = 0, found = 0, misses = 0, splits = 0;
    const leaves = [], outcomes = new Map(), originalStates = [];
    const states = new Map();
    let snapshots = 0, reuses = 0, backedges = 0, stateFailures = 0;
    function state(bits, n) {
      if (snapshots >= 64 || stateFailures) return null;
      try {
        machine ??= new StateKeys(
          WasmValues,
          new URL("./machine.wasm", import.meta.url),
          name,
          values,
        );
        snapshots++;
        const key = machine.key(bits, n);
        if (key === null) {
          stateFailures++;
          return null;
        }
        return (h.stage_fact(1) ? "w" : "r") + key;
      } catch (error) {
        stateFailures++;
        console.error("state comparison unavailable:", error.message);
        return null;
      }
    }
    // Each fresh coin splits the proof. Zero edges re-enter the ordinary evaluator.
    // Explore shorter prefixes first so the first representative of a state
    // has the most remaining budget. References can point back to prior states.
    const queue = [[0, 0, 0, 0]], entry = [0];
    function evaluate(bits, n) {
      if (!remaining) {
        misses++;
        return 0;
      }
      remaining--;
      calls++;
      const status = h.stage_eval(fn, argv, ctx, bits, n);
      maxSteps = Math.max(maxSteps, h.stage_fact(2));
      if (status === -2) {
        const key = n > 0 && n % 4 === 0 ? state(bits, n) : null;
        if (key !== null && states.has(key)) {
          const earlier = states.get(key);
          reuses++;
          if (earlier.depth < n) backedges++;
          return earlier.node;
        }
        if (n >= depth) {
          misses++;
          return 0;
        }
        splits++;
        const node = originalStates.length + 1;
        originalStates.push([0, 0]);
        if (key !== null) states.set(key, { node, depth: n });
        queue.push([bits, n + 1, node, 0], [bits + 2 ** n, n + 1, node, 1]);
        return node;
      }
      if (status !== 1) {
        misses++;
        return 0;
      }
      if (h.stage_fact(0) !== n) throw Error("unused input bit");
      let result;
      try {
        result = recipe(h.stage_edge(-1, 0), p.inputs);
      } catch {
        misses++;
        return 0;
      }
      result.clearCaches = !!h.stage_fact(1);
      const key = JSON.stringify(result);
      if (!outcomes.has(key)) {
        outcomes.set(key, ~leaves.length);
        leaves.push(result);
      }
      found++;
      return outcomes.get(key);
    }
    for (let i = 0; i < queue.length; i++) {
      const [bits, n, parent, side] = queue[i];
      const target = evaluate(bits, n);
      (parent === 0 ? entry : originalStates[parent - 1])[side] = target;
    }
    const { root, decisions } = minimize(entry[0], originalStates);
    results.push({
      name,
      fn: frozen.get(fn) ?? null,
      inputRoot: p.root,
      inputNodes: p.nodes,
      sourceWords: [...p.inputs.sourceWords.keys()],
      root,
      decisions,
      leaves,
      compile: {
        calls,
        found,
        misses,
        splits,
        maxSteps,
        depth,
        snapshots,
        reuses,
        backedges,
        stateFailures,
      },
    });
    console.log(
      name,
      JSON.stringify({
        calls,
        found,
        misses,
        leaves: leaves.length,
        decisions: decisions.length,
      }),
      root,
    );
    if (syntax && ["let", "with", "withs"].includes(name)) {
      const host = {
        vm,
        h,
        ctx,
        pair,
        head,
        tail,
        word,
        globals,
        frozen,
        anchor,
        symbolIndex,
        retain(value) {
          roots.push(vm.retain(value));
          return value;
        },
        takeTrial() {
          if (!remaining) return false;
          remaining--;
          return true;
        },
      };
      try {
        const block = compileLocalBlock(host, name, argv, p.inputs);
        results.push({
          name,
          fn: frozen.get(selected),
          binding: true,
          inputRoot: p.root,
          inputNodes: p.nodes,
          sourceWords: [...p.inputs.sourceWords.keys()],
          root: -1,
          decisions: [],
          leaves: [block.leaf],
          projections: block.projections,
          constraints: block.constraints,
          compile: { work: block.work, expansions: block.expansions },
        });
      } catch (error) {
        skipped.push({ name, phase: "binding", reason: error.message });
      }
    }
  } catch (e) {
    skipped.push({ name, reason: e.message });
  } finally {
    machine?.destroy();
    for (const token of roots) vm.release(token);
  }
}
writeFileSync(
  output,
  JSON.stringify(
    { depth, totalBudget, trials: totalBudget - remaining, results, skipped },
    null,
    2,
  ) + "\n",
);
vm.destroy();
