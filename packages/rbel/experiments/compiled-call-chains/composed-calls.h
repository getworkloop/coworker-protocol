/* Evaluate straight-line call bodies using the live operators and literals.
 * Only pure callees run here. A miss discards the private argument bindings
 * and lets the ordinary call handle effects and continuations. */
enum { CC_ARGS = 6 };
static int cc_left;
static int cc_call(V, V *, int, V, V *, int);

static int cc_atom(V form, V scope, V *out) {
  if (!form || form == 1 || form == ro() || form == rapplysym() ||
      (form & 7) == 2 || (form & 7) == 3) {
    *out = form;
    return 1;
  }
  if (ge_variable(form)) {
    V cell = ge_binding(form, scope, 0);
    if (!cell || lk_failed)
      return 0;
    *out = lk_tail(cell);
    return !lk_failed;
  }
  if (!rp(form))
    return 0;
  V head = rh(form), tail = rd(form);
  if (head == sy(QUOTE) && rp(tail) && !rd(tail)) {
    *out = rh(tail);
    return 1;
  }
  if (head == sy(LIT)) {
    *out = form;
    return 1;
  }
  if ((head & 7) == 2) {
    V p = form;
    for (int i = 0; rp(p) && (rh(p) & 7) == 2 && i < 128; i++)
      p = rd(p);
    if (!p) {
      *out = form;
      return 1;
    }
  }
  return 0;
}

#include "compositions.inc"

static int cc_body(V fn, V *argv, int argc, V *out, int depth) {
  if (fn <= 0 || !ge_length(fn, 5))
    return 0;
  V body = at(fn, 4);
  int saved = ticks, kind = shape(body, 0);
  ticks = saved;
  if (!cc_compiled[kind] || broken)
    return 0;
  V scope = at(fn, 2), params = at(fn, 3);
  for (int i = 0; i < argc; i++) {
    if (!rp(params))
      return 0;
    V name = rh(params);
    if (!ge_sym(name) || name == 1 || name == ro() || name == rapplysym())
      return 0;
    scope = lk_extend(name, argv[i], scope);
    params = rd(params);
  }
  return !params && !lk_failed && cc_expression(kind, body, scope, out, depth);
}

/* Lower a virtual function only when its registered expander has the body
 * (bquote (target (comma f) (comma-at args))) and the parameters (f args).
 * The expansion looks up target in the caller's lexical environment. */
static V cc_method(V fn, V scope) {
  if (!lk_pair(fn) || lk_head(fn) != sy(LIT) || !lk_pair(lk_tail(fn)))
    return 0;
  V table = ge_binding(ref_symbols[SR_VIRFNS], scope, 0);
  if (!table || lk_tail(table) != rd(ref_cells[SR_VIRFNS]))
    return 0;
  V row = ge_row(ge_at(fn, 1), lk_tail(table));
  if (!row || lk_failed)
    return 0;
  V expander = lk_tail(row);
  if (!ge_tag(expander, sy(CLO)) || !ge_length(expander, 5) ||
      ge_at(expander, 2))
    return 0;
  V params = ge_at(expander, 3), body = ge_at(expander, 4);
  if (!ge_length(params, 2) || !ge_length(body, 2) ||
      lk_head(body) != sy(BQUOTE))
    return 0;
  V call = ge_at(body, 1);
  if (!ge_length(call, 3))
    return 0;
  V name = lk_head(call), self = ge_at(call, 1), args = ge_at(call, 2);
  if (!ge_sym(name) || !ge_length(self, 2) ||
      lk_head(self) != ref_symbols[SR_COMMA] ||
      ge_at(self, 1) != lk_head(params) || !ge_length(args, 2) ||
      lk_head(args) != ref_symbols[SR_SPLICEAT] ||
      ge_at(args, 1) != ge_at(params, 1))
    return 0;
  V target = ge_binding(name, scope, 1);
  return target && !lk_failed ? lk_tail(target) : 0;
}

static int cc_call(V fn, V *argv, int argc, V scope, V *out, int depth) {
  if (lk_failed || depth >= 12 || cc_left <= 0)
    return 0;
  cc_left--;
  if (ge_tag(fn, sy(PRIM))) {
    /* ge_small_primitive also accepts Bel's missing optional operands. */
    return ge_small_primitive(fn, argc, argc ? argv[0] : 0,
                              argc > 1 ? argv[1] : 0, out) &&
           !lk_failed;
  }
  if (ge_tag(fn, sy(CLO))) {
    int op = nl_selected(fn);
    if (op && argc == (op < NL_FIRST_UNARY ? 2 : 1))
      return nl_calc(op, argv[0], argc == 2 ? argv[1] : 0, 0, out);
    V body = fn > 0 ? at(fn, 4) : 0;
    if (rp(body) && rh(body) == sy(IF)) {
      V args = 0;
      for (int i = argc; i; i--)
        args = lk_cons(argv[i - 1], args);
      return nl_try(fn, args, out);
    }
    return cc_body(fn, argv, argc, out, depth + 1);
  }
  if (argc == CC_ARGS)
    return 0;
  V target = cc_method(fn, scope);
  if (!target || lk_failed)
    return 0;
  for (int i = argc; i; i--)
    argv[i] = argv[i - 1];
  argv[0] = fn;
  return cc_call(target, argv, argc + 1, scope, out, depth + 1);
}

static int cc_live(V fn, Args args, V *out) {
  if (broken || depth >= 72 || ref_state != 1 || dynamic_bindings ||
      !rp(fn) || tag(fn) != sy(CLO) || at(context, 4) ||
      marker != rd(ref_cells[SR_MARK]) || !rnumroom())
    return 0;
  V argv[CC_ARGS];
  int argc = 0;
  while (args.count || args.tail) {
    if (argc == CC_ARGS || take(&args, &argv[argc]) != 1)
      return 0;
    argc++;
  }
  lk_failed = lk_used = lk_work = ge_steps = ge_calls = 0;
  ge_template = private_dynamic = 0;
  ge_allowance(0);
  cc_left = 72;
  int saved_ticks = ticks;
  if (!budget() || !cc_body(fn, argv, argc, out, 0) || lk_failed ||
      available < FRAMES * 18 + 64 + lk_used) {
    ticks = saved_ticks;
    return 0;
  }
  *out = lk_export(*out);
  rmetric(37, 1);
  return !broken;
}
