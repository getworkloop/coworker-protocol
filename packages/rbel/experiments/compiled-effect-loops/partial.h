/* Plans describe executions obtained by interpreting the source with
 * symbolic coins. A zero edge keeps the original Bel implementation. */
typedef struct {
  int a, d;
} PeEdge;
typedef struct {
  int begin, count, result, clear;
} PeLeaf;
typedef struct {
  int target, argument, inputs, count, decisions, leaves, root, words;
} PeCase;
typedef struct {
  PeCase call;
  int projections, count, checks, empty;
} BindingPlan;
#include <partial.inc>
typedef struct {
  V input[96], source[24], *projected;
  unsigned char assigned[96];
  unsigned matched_words;
} PeMatch;
static int pe_eq(int exp, V v, const PeCase *p, PeMatch *m) {
  int tag = exp & 7, id = exp >> 3;
  if (tag == 0)
    return v == id;
  if (tag == 1)
    return v == ref_symbols[id];
  if (tag == 2)
    return v == ref_map[id];
  if (tag == 5) {
    if (!ge_sym(v) || !spelling(v, pe_words[p->words + id]))
      return 0;
    unsigned bit = 1u << id;
    if (m->matched_words & bit)
      return m->source[id] == v;
    m->matched_words |= bit;
    m->source[id] = v;
    return 1;
  }
  if (tag != 3 || id >= p->count)
    return 0;
  if (m->assigned[id])
    return m->input[id] == v;
  if (!lk_pair(v))
    return 0;
  if (v >= 0) {
    RefSeen *f = ref_seen(v, 0);
    if (f || v == globe || v == marker || v == rh(rh(context)) ||
        v == at(context, 3))
      return 0;
  }
  for (int i = 0; i < p->count; i++)
    if (m->assigned[i] && m->input[i] == v)
      return 0;
  m->assigned[id] = 1;
  m->input[id] = v;
  PeEdge e = pe_inputs[p->inputs + id];
  return pe_eq(e.a, lk_head(v), p, m) && pe_eq(e.d, lk_tail(v), p, m);
}
static V pe_val(int code, const PeMatch *m, const V *made) {
  int id = code >> 3;
  switch (code & 7) {
  case 0:
    return id;
  case 1:
    return ref_symbols[id];
  case 2:
    return ref_map[id];
  case 3:
    return m->input[id];
  case 5:
    return m->source[id];
  case 6:
    return m->projected[id];
  default:
    return made[id];
  }
}
static int pe_constant_call(V fn, Args actual, V *out) {
  RefSeen *seen = ref_seen(fn, 0);
  if (!seen || seen->expected < 0 || !pe_constants[seen->expected] ||
      effect_fence || available < FRAMES * 18 + 64)
    return 0;
  int old_used = lk_used, old_failed = lk_failed;
  lk_failed = 0;
  V args = lk_args(actual);
  for (unsigned i = 0; !lk_failed && i < sizeof(pe_cases) / sizeof(pe_cases[0]);
       i++) {
    const PeCase *c = &pe_cases[i];
    if (c->target != seen->expected || c->root >= 0)
      continue;
    const PeLeaf *leaf = &pe_leaves[c->leaves + ~c->root];
    if (leaf->count || leaf->clear)
      continue;
    PeMatch match;
    match.matched_words = 0;
    for (int j = 0; j < c->count; j++)
      match.assigned[j] = 0;
    if (pe_eq(c->argument, args, c, &match)) {
      V value = pe_val(leaf->result, &match, 0);
      if (value >= 0) {
        lk_used = old_used;
        lk_failed = old_failed;
        *out = value;
        rmetric(48, 1);
        return 1;
      }
    }
  }
  lk_used = old_used;
  lk_failed = old_failed;
  return 0;
}
/* Within a sequence the operands, checked library and dynamic bindings stay
 * fixed. Match their structure once and run each draw against that match. */
static const PeCase *pe_select(V fn, V args, PeMatch *match) {
  if (fn <= 0 || (fn & 7) || ref_state != 1 || dynamic_bindings ||
      ge_depth_limit != GE_ROOMY_DEPTH || !ge_has_protection || !rnumroom() ||
      marker != rd(ref_cells[SR_MARK]) || effect_fence || !rready())
    return 0;
  RefSeen *s = ref_seen(fn, 0);
  if (!s || s->expected < 0 || !pe_eligible[s->expected])
    return 0;
  if (ge_template && !nl_arithmetic_scope(ge_template))
    return 0;
  if (private_dynamic) {
    rmetric(45, 1);
    return 0;
  }
  for (unsigned n = 0; n < sizeof(pe_cases) / sizeof(pe_cases[0]); n++) {
    const PeCase *p = &pe_cases[n];
    if (p->target != s->expected)
      continue;
    match->matched_words = 0;
    for (int i = 0; i < p->count; i++)
      match->assigned[i] = 0;
    if (!pe_eq(p->argument, args, p, match))
      continue;
    return p;
  }
  return 0;
}

static int pe_execute(const PeCase *plan, const PeMatch *match, V *out) {
  int node = plan->root, drawn = 0;
  Gen before = rstate();
  while (node > 0) {
    if (drawn >= 128) {
      node = 0;
      break;
    }
    PeEdge e = pe_decisions[plan->decisions + node - 1];
    node = rcoin() ? e.d : e.a;
    drawn++;
  }
  if (!node) {
    if (drawn)
      rrestore(before);
    rmetric(44, 1);
    return 0;
  }
  const PeLeaf *l = &pe_leaves[plan->leaves + ~node];
  if (LOCAL_CAPACITY - lk_used < l->count ||
      (l->clear && !clear_symbol_caches())) {
    if (drawn)
      rrestore(before);
    return 0;
  }
  V made[192];
  for (int i = 0; i < l->count; i++) {
    PeEdge e = pe_outputs[l->begin + i];
    made[i] = lk_cons(pe_val(e.a, match, made), pe_val(e.d, match, made));
  }
  *out = pe_val(l->result, match, made);
  if (drawn) {
    if (!trial_drew) {
      trial_random_state = before;
      trial_drew = 1;
    }
    if (!region_drew) {
      region_random_state = before;
      region_drew = 1;
    }
    draws += drawn;
    effect_clock += drawn;
    rmetric(31, drawn);
  }
  if (l->clear) {
    effect_clock++;
    private_writes++;
  }
  rmetric(41, 1);
  rmetric(42, drawn);
  rmetric(43, l->count);
  return 1;
}

static int pe_call(V fn, V args, V *out) {
  PeMatch match;
  const PeCase *plan = pe_select(fn, args, &match);
  return plan && pe_execute(plan, &match, out);
}
