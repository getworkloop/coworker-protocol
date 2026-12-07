#include "sequence-spec.inc"
/* Only a value, the trusted coin primitive, or a proved closed application
 * may run while a compiled accumulator lives in Wasm locals. */
typedef struct {
  V value;
  int kind;
  const PeCase *plan;
  PeMatch match;
} AcOperand;
static int ac_literal(V x, V env, V *value) {
  if (!x || x == 1 || x == ro() || x == rapplysym() ||
      (x >= 0 && (x & 7) == 2)) {
    *value = x;
    return 1;
  }
  if (lk_pair(x)) {
    V h = lk_head(x), rest = lk_tail(x);
    if (h == sy(LIT)) {
      *value = x;
      return 1;
    }
    if (h == sy(QUOTE) && ge_length(rest, 1)) {
      *value = lk_head(rest);
      return 1;
    }
  }
  if (ge_variable(x) && x != ref_symbols[SR_SCOPE] && x != symbols[N_GLOBE]) {
    V cell = ge_binding(x, env, 0);
    if (cell) {
      *value = lk_tail(cell);
      return !lk_failed;
    }
  }
  return 0;
}
static int ac_operand(V form, V env, AcOperand *op) {
  if (ac_literal(form, env, &op->value)) {
    op->kind = 1;
    return 1;
  }
  if (!lk_pair(form) || !ge_sym(lk_head(form)))
    return 0;
  V cell = ge_binding(lk_head(form), env, 1);
  if (!cell || lk_failed)
    return 0;
  V fn = lk_tail(cell), forms = lk_tail(form), values[4];
  if (fn == rd(ref_cells[SR_COIN]) && !forms && rready()) {
    op->kind = 2;
    return 1;
  }
  if (!rp(fn))
    return 0;
  RefSeen *known = ref_seen(fn, 0);
  if (!known || known->expected < 0 || !pe_eligible[known->expected])
    return 0;
  int n = 0;
  while (forms) {
    if (!lk_pair(forms) || n == 4 ||
        !ac_literal(lk_head(forms), env, &values[n]))
      return 0;
    n++;
    forms = lk_tail(forms);
  }
  V args = 0;
  while (n)
    args = lk_cons(values[--n], args);
  op->kind = 3;
  op->plan = pe_select(fn, args, &op->match);
  return !lk_failed && op->plan;
}
static V ac_next(AcOperand *op) {
  if (op->kind == 1)
    return op->value;
  if (op->kind == 2) {
    Gen before = rstate();
    if (!trial_drew) {
      trial_random_state = before;
      trial_drew = 1;
    }
    if (!region_drew) {
      region_random_state = before;
      region_drew = 1;
    }
    effect_clock++;
    draws++;
    rmetric(31, 1);
    return rcoin();
  }
  V result;
  return pe_execute(op->plan, &op->match, &result) ? result : lk_missing();
}
/* Source and numeric cells can also escape through caller-owned closures.
 * Decline if a pending operand could observe an evaluator cache being cleared.
 */
static int ac_disjoint(V x, V lookup, V origin, int *left, int depth) {
  if (x == lookup || x == origin)
    return 0;
  if (!lk_pair(x))
    return 1;
  if (x >= 0) {
    RefSeen *known = ref_seen(x, 0);
    if (known && known->expected >= 0)
      return 1;
  }
  if (--*left < 0 || depth >= 64)
    return 0;
  return ac_disjoint(lk_head(x), lookup, origin, left, depth + 1) &&
         ac_disjoint(lk_tail(x), lookup, origin, left, depth + 1);
}
static int ac_clean_env(V env) {
  V lookup = rh(rh(context)), origin = at(context, 3);
  for (int i = 0; env && i < 100; i++) {
    if (!lk_pair(env))
      return 0;
    V row = lk_head(env);
    if (!lk_pair(row) || row == lookup || row == origin || env == lookup ||
        env == origin)
      return 0;
    V key = lk_head(row);
    if (ge_sym(key)) {
      int id = ref_symbol(key);
      if (key == symbols[N_SCOPE] || key == symbols[N_GLOBE] ||
          (id >= 0 && (ref_cells[id] || ac_dependency[id])))
        return 0;
    }
    env = lk_tail(env);
  }
  return !env && !lk_failed;
}
static int ac_matches(V fn) {
  return ref_state == 1 && fn == ref_map[AC_MACRO] && !dynamic_bindings &&
         !effect_fence;
}
static V ac_sequence(int n, AcOperand *next) {
  V values[AC_LIMIT], result = 0;
  for (int i = 0; i < n; i++) {
    values[i] = ac_next(next);
    if (lk_failed)
      return 0;
  }
  while (n)
    result = lk_cons(values[--n], result);
  return result;
}
/* The selector returns before evaluating a callback that could observe or
 * retain one of the generated lexical cells. */
static int ac_trial(V fn, V forms, V env, V *out) {
  if (!ac_matches(fn) || !ge_has_protection || ge_template || private_dynamic ||
      !rnumroom() || !rready() || marker != rd(ref_cells[SR_MARK]) ||
      !ge_length(forms, 2) || !ac_clean_env(env))
    return 0;
  int mark = lk_used;
  V lookup = rh(rh(context)), origin = at(context, 3);
  int room = 512;
  if (!ac_disjoint(forms, lookup, origin, &room, 0))
    return 0;
  V bound;
  AcOperand next;
  int n;
  if (!ac_literal(lk_head(forms), env, &bound) || !nl_uint(bound, &n) ||
      n > AC_LIMIT ||
      (bound != lk_head(forms) &&
       !ac_disjoint(bound, lookup, origin, &room, 0)) ||
      !ac_operand(ge_at(forms, 1), env, &next)) {
    lk_used = mark;
    return 0;
  }
  V value = ac_sequence(n, &next);
  if (!lk_failed && n) {
    if (!clear_symbol_caches())
      return (lk_missing(), 0);
    private_writes++;
    effect_clock++;
  }
  if (lk_failed)
    return 0;
  rmetric(46, 1);
  rmetric(47, n);
  *out = value;
  return 1;
}
