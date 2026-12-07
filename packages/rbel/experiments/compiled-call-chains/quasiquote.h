extern V rnumroom(void);
/* Compile simple quasiquotes to the standard Bel construction forms. The
 * unchanged subtrees point at the author's original pair exactly as bqex
 * quotes them. Nested backquotes stay on the original expander. */
static V bq_three(V a, V b, V c) { return lk_cons(a, ge_l2(b, c)); }
static int bq_splice(V x) {
  return lk_pair(x) && lk_head(x) == ref_symbols[SR_SPLICE];
}
static int bq_node(V src, V *out, int depth, int *fuel) {
  if (depth > 48 || --*fuel < 0 || lk_failed)
    return -1;
  if (!lk_pair(src)) {
    *out = src ? ge_l2(sy(QUOTE), src) : 0;
    return 0;
  }
  V head = lk_head(src), tail = lk_tail(src);
  if (head == sy(BQUOTE))
    return -1;
  if (head == ref_symbols[SR_COMMA] || head == ref_symbols[SR_SPLICEAT]) {
    if (!ge_length(tail, 1))
      return -1;
    V value = lk_head(tail);
    *out = head == ref_symbols[SR_COMMA] ? value
                                         : ge_l2(ref_symbols[SR_SPLICE], value);
    return 1;
  }
  V a, b;
  int ca = bq_node(head, &a, depth + 1, fuel);
  if (ca < 0)
    return -1;
  int cb = bq_node(tail, &b, depth + 1, fuel);
  if (cb < 0)
    return -1;
  if (!ca && !cb) {
    *out = ge_l2(sy(QUOTE), src);
    return 0;
  }
  int sa = bq_splice(a), sb = bq_splice(b);
  if (sa) {
    if (!ge_length(a, 2))
      return -1;
    a = ge_l2(ref_symbols[SR_SPA], ge_at(a, 1));
  }
  if (sb) {
    if (!ge_length(b, 2))
      return -1;
    b = ge_l2(ref_symbols[SR_SPD], ge_at(b, 1));
  }
  V op = ref_symbols[sa ? SR_APPEND : SR_CONS];
  *out = sb ? lk_cons(rapplysym(), bq_three(op, a, b)) : bq_three(op, a, b);
  return 1;
}
static int bq_fast(V fn, V forms, V env, V *out) {
  if (ref_state != 1 || fn != rd(ref_cells[SR_BQUOTE]) || dynamic_bindings ||
      marker != rd(ref_cells[SR_MARK]) || !rnumroom() || !ge_length(forms, 1) ||
      lk_failed)
    return 0;
  int constructors[] = {SR_CONS, SR_APPEND, SR_SPA, SR_SPD};
  for (int i = 0; i < 4; i++) {
    int s = constructors[i];
    V cell = ge_binding(ref_symbols[s], env, 1);
    if (lk_failed || !cell || lk_tail(cell) != rd(ref_cells[s]))
      return 0;
  }
  int mark = lk_used, fuel = 256;
  int changed = bq_node(lk_head(forms), out, 0, &fuel);
  if (changed < 0 || lk_failed) {
    lk_used = mark;
    lk_failed = 0;
    return 0;
  }
  if (!changed) {
    lk_used = mark;
    *out = ge_l2(sy(QUOTE), lk_head(forms));
  }
  rmetric(30, 1);
  return 1;
}
