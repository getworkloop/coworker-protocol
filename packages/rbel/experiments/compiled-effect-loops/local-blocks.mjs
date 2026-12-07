// Compile local binding operations into a result graph. All operands in that
// graph refer to source data, live lexical inputs, or fresh Bel pairs.
export function compileLocalBlock(host, name, forms, inputs) {
  const {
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
    takeTrial,
    retain,
  } = host;
  const unit = vm.encode("t"),
    mark = globals.get("vmark"),
    locked = vm.encode("lock");
  const outerValues = new Map(),
    projections = [],
    constraints = [],
    allocated = new Set(),
    fresh = new Set();
  const native = new Map(
    ["car", "cdr", "id", "=", "list", "join", "cons", "xar", "xdr"].map(
      (n) => [globals.get(n), n],
    ),
  );
  let clear = false, work = 0, expansions = 0;
  const decline = () => {
    throw new Error("unsupported local expression");
  };
  function tick() {
    if (++work > 3072) decline();
  }
  function variable(v) {
    return typeof v === "number" &&
      (word(v) !== undefined || (pair(v) && head(v) === mark));
  }
  function items(v) {
    const out = [];
    while (pair(v) && out.length < 96) {
      out.push(head(v));
      v = tail(v);
    }
    if (v) decline();
    return out;
  }
  function make(a, d) {
    const p = { a, d };
    fresh.add(p);
    return p;
  }
  const consList = (values) => values.reduceRight((d, a) => make(a, d), 0);
  // Dynamic values remain reads from the caller. Pattern checks run before
  // a result is constructed, including the empty tail of a proper pattern.
  function project(op, source) {
    if (projections.length >= 64) decline();
    const p = { index: projections.length };
    projections.push({ op, source });
    return p;
  }
  function access(v, side, required = false) {
    if (v?.index !== undefined) {
      return project(required ? "requiredHead" : side, v);
    }
    if (v?.binding) return side === "head" ? v.name : v.value;
    if (fresh.has(v)) return side === "head" ? v.a : v.d;
    if (typeof v !== "number") decline();
    if (!v && !required) return 0;
    if (!pair(v)) decline();
    return side === "head" ? head(v) : tail(v);
  }
  function empty(v) {
    if (v?.index !== undefined) {
      constraints.push(v.index);
      return;
    }
    if (v !== 0) decline();
  }
  function binding(key, value, scope) {
    tick();
    if (!key) {
      empty(value);
      return;
    }
    if (variable(key)) {
      const n = word(key);
      if (
        key === unit || n === "o" || n === "apply" || n === "scope" ||
        n === "globe" || (n && globals.has(n))
      ) decline();
      scope.set(key, { binding: true, name: key, value });
      return;
    }
    if (!pair(key)) decline();
    const first = head(key);
    if (first === unit || ["o", "lit"].includes(word(first))) decline();
    // A required argument must exist even though (car nil) itself is valid.
    binding(first, access(value, "head", true), scope);
    binding(tail(key), access(value, "tail"), scope);
  }
  function sequence(xs, scope, lock) {
    let out = 0;
    for (const x of xs) out = evaluate(x, scope, lock);
    return out;
  }
  // Use the registered library expander with its original template and lock.
  // A stopped draw, unsupported effect, or escaping lexical cell declines.
  function expand(mac, argv, lock) {
    if (++expansions > 36 || !takeTrial()) decline();
    if (h.stage_expand(mac, argv, ctx, lock ? 1 : 0) !== 1 || h.stage_fact(0)) {
      decline();
    }
    clear ||= !!h.stage_fact(1);
    const copied = new Map(), active = new Set();
    function materialize(v) {
      if (v >= 0) return v;
      if (copied.has(v)) return copied.get(v);
      if (active.has(v) || allocated.size >= 1024 || h.stage_fact(4 + (~v))) {
        decline();
      }
      tick();
      active.add(v);
      const a = materialize(h.stage_edge(~v, 0)),
        d = materialize(h.stage_edge(~v, 1));
      const p = retain(vm.allocate("join", a, d));
      allocated.add(p);
      copied.set(v, p);
      active.delete(v);
      return p;
    }
    return materialize(h.stage_edge(-1, 0));
  }
  function apply(fn, args) {
    const op = native.get(fn);
    if (op === "list") return consList(args);
    if ((op === "car" || op === "cdr") && args.length === 1) {
      return access(args[0], op === "car" ? "head" : "tail");
    }
    if (args.length !== 2) decline();
    const [a, d] = args;
    if (op === "join" || op === "cons") return make(a, d);
    if (op === "=" || op === "id") {
      if (
        typeof a !== "number" || typeof d !== "number" ||
        word(a) === undefined || word(d) === undefined
      ) decline();
      return a === d ? unit : 0;
    }
    if (op === "xdr" && a?.binding) {
      a.value = d;
      clear = true;
      return d;
    }
    if ((op === "xar" || op === "xdr") && fresh.has(a)) {
      if (op === "xar") a.a = d;
      else a.d = d;
      clear = true;
      return d;
    }
    decline();
  }
  function evaluate(expr, scope, lock) {
    tick();
    if (!expr || expr === unit || (expr & 7) === 2) return expr;
    if (variable(expr)) {
      if (scope.has(expr)) return scope.get(expr).value;
      const n = word(expr);
      if (!n || ["scope", "globe", "o", "apply", "lock"].includes(n)) decline();
      if (globals.has(n)) return globals.get(n);
      if (!inputs.sourceWords.has(n) && !host.symbolIndex.has(n)) decline();
      if (!outerValues.has(expr)) {
        outerValues.set(expr, project("lookup", expr));
      }
      return outerValues.get(expr);
    }
    if (!pair(expr)) decline();
    const op = head(expr), argv = tail(expr), xs = items(argv), n = word(op);
    if (n === "quote" && xs.length === 1) return xs[0];
    if (n === "if") {
      for (let i = 0; i < xs.length; i += 2) {
        const test = evaluate(xs[i], scope, lock);
        if (i + 1 === xs.length) return test;
        if (test?.index !== undefined) decline();
        if (test !== 0) return evaluate(xs[i + 1], scope, lock);
      }
      return 0;
    }
    if (n === "where") {
      if (xs.length !== 1 || !scope.has(xs[0])) decline();
      return consList([scope.get(xs[0]), vm.encode("d")]);
    }
    if (n === "dyn") {
      if (xs.length !== 3 || xs[0] !== locked || xs[1] !== unit) decline();
      return evaluate(xs[2], scope, true);
    }
    if (n === "do" && !scope.has(op)) return sequence(xs, scope, lock);
    if (n === "let" && !scope.has(op)) {
      if (xs.length < 2) decline();
      const val = evaluate(xs[1], scope, lock), local = new Map(scope);
      binding(xs[0], val, local);
      return sequence(xs.slice(2), local, lock);
    }
    if ((n === "with" || n === "withs") && !scope.has(op)) {
      if (!xs.length) decline();
      const bs = items(xs[0]), local = new Map(scope);
      if (bs.length % 2) decline();
      // Simultaneous binding evaluates every operand before destructuring any.
      if (n === "with") {
        const values = [];
        for (let i = 1; i < bs.length; i += 2) {
          values.push(evaluate(bs[i], scope, lock));
        }
        for (let i = 0; i < bs.length; i += 2) {
          binding(bs[i], values[i / 2], local);
        }
      } else {
        for (let i = 0; i < bs.length; i += 2) {
          binding(bs[i], evaluate(bs[i + 1], local, lock), local);
        }
      }
      return sequence(xs.slice(1), local, lock);
    }
    if (n && !scope.has(op)) {
      const fn = globals.get(n);
      if (
        fn && frozen.has(fn) && pair(fn) && word(head(fn)) === "lit" &&
        word(head(tail(fn))) === "mac"
      ) {
        return evaluate(expand(fn, argv, lock), scope, lock);
      }
    }
    const fn = evaluate(op, scope, lock);
    return apply(fn, xs.map((x) => evaluate(x, scope, lock)));
  }
  // Preserve sharing with source data and runtime inputs. Newly built pairs
  // are allocated anew on each invocation. A binding cell cannot escape.
  function encodeResult(result) {
    const nodes = [], seen = new Map(), active = new Set();
    function visit(v) {
      if (v?.index !== undefined) return ["project", v.index];
      if (v?.binding) decline();
      if (typeof v === "number") {
        const stable = anchor(v, inputs);
        if (stable) return stable;
        if (!allocated.has(v)) decline();
      }
      if (active.has(v)) decline();
      if (seen.has(v)) return ["new", seen.get(v)];
      if (nodes.length >= 96) decline();
      active.add(v);
      const i = nodes.length;
      seen.set(v, i);
      nodes.push(null);
      nodes[i] = [visit(access(v, "head")), visit(access(v, "tail"))];
      active.delete(v);
      return ["new", i];
    }
    return { root: visit(result), nodes, clearCaches: clear };
  }
  const expression = retain(vm.allocate("join", vm.encode(name), forms));
  const leaf = encodeResult(evaluate(expression, new Map(), false));
  return {
    leaf,
    projections: projections.map((p) =>
      p.op === "lookup"
        ? [0, anchor(p.source, inputs)]
        : [{ head: 1, tail: 2, requiredHead: 3 }[p.op], [
          "project",
          p.source.index,
        ]]
    ),
    constraints,
    work,
    expansions,
  };
}
