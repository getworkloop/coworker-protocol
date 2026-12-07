// Identify a suspended Bel computation up to a one-to-one renaming of its
// fresh pairs. The current task includes the entire continuation and scope.
import { readFileSync } from "node:fs";
export class StateKeys {
  constructor(WasmValues, wasm, name, values) {
    this.vm = new WasmValues(new WebAssembly.Module(readFileSync(wasm)), {
      pairCells: 4194304,
      hostSlots: 262144,
      randomSeed: 0n,
    });
    const vm = this.vm, h = vm.exports;
    vm.choose(vm.encode("init"));
    this.mem = new DataView(h.memory.buffer);
    this.ctx = h.stage_context();
    const world = this.tail(this.head(this.ctx));
    const globals = new Map();
    for (let rows = world; rows; rows = this.tail(rows)) {
      const row = this.head(rows);
      globals.set(vm.decode(this.head(row)), this.tail(row));
    }
    this.coin = globals.get("coin");
    this.fn = globals.get(name);
    const roots = [];
    const raw = values.map((v) => {
      const x = vm.encode(v);
      roots.push(vm.retain(x));
      return x;
    });
    this.argv = vm.list(...raw);
    vm.retain(this.argv);
    for (const root of roots) vm.release(root);
    h.collect();
    // Every initially live pair has stable identity, including hidden closures
    // in the bootstrap evaluator. Keep them alive across independent replays.
    if (h.stat_live_cells() > 110000) throw Error("large compiler image");
    this.anchors = new Map();
    this.original = [];
    this.words = new Map();
    const base = h.stage_pair_base(),
      end = base + 8 * h.stage_pair_cap(),
      symbols = new Set();
    for (let x = base; x < end; x += 8) {
      if (h.pair_valid(x)) {
        this.anchors.set(x, this.original.length);
        vm.retain(x);
        const a = this.head(x), d = this.tail(x);
        this.original.push([x, a, d]);
        if ((a & 7) === 1) symbols.add(a);
        if ((d & 7) === 1) symbols.add(d);
      }
    }
    for (const symbol of symbols) vm.retain(symbol);
    if (this.anchors.size !== h.stat_live_cells()) {
      throw Error("incomplete anchor set");
    }
  }
  head(x) {
    return this.mem.getInt32(x, true);
  }
  tail(x) {
    return this.mem.getInt32(x + 4, true);
  }
  key(bits, n) {
    const vm = this.vm, h = vm.exports;
    h.capture(this.coin, bits, n);
    const task = vm.allocate(
      "bf-run-call",
      vm.list(this.fn, this.argv, 0, this.ctx),
    );
    if (
      h.unseen.value || h.stopped.value !== 1 || h.used.value !== n ||
      h.observed.value !== n
    ) return null;
    const local = new Map(), queue = [], nodes = [], changed = [], restore = [];
    const ref = (x) => {
      if (x === 0 || (x & 7) === 2) return [0, x];
      if ((x & 7) === 1) {
        if (!this.words.has(x)) {
          vm.retain(x);
          this.words.set(x, vm.decode(x));
        }
        return [1, this.words.get(x)];
      }
      if (!h.pair_valid(x)) throw Error("opaque runtime state");
      if (this.anchors.has(x)) return [2, this.anchors.get(x)];
      if (!local.has(x)) {
        local.set(x, queue.length);
        queue.push(x);
      }
      return [3, local.get(x)];
    };
    const taskKey = ref(task), queueKey = ref(h.queue.value);
    try {
      for (let i = 0; i < this.original.length; i++) {
        const [x, a, d] = this.original[i],
          nowA = this.head(x),
          nowD = this.tail(x);
        if (a !== nowA || d !== nowD) {
          restore.push([x, a, d]);
          changed.push([i, ref(nowA), ref(nowD)]);
        }
      }
      for (let i = 0; i < queue.length; i++) {
        if (queue.length > 10000) throw Error("large suspended state");
        const x = queue[i];
        nodes.push([ref(this.head(x)), ref(this.tail(x))]);
      }
      return JSON.stringify([taskKey, queueKey, changed, nodes]);
    } finally {
      // Replays begin at the compiler-owned startup graph. All previous
      // children remain rooted, and the next public invocation invalidates reads.
      for (const [x, a, d] of restore) {
        this.mem.setInt32(x, a, true);
        this.mem.setInt32(x + 4, d, true);
      }
    }
  }
  destroy() {
    this.vm.destroy();
  }
}
