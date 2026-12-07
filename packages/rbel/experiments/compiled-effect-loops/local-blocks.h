/* Resolve a binding block against the current source and caller. Reads of
 * external pairs precede the commit. A read through either runtime cache
 * has to run in Bel because a local assignment can clear its tail. */
static int pe_binding_trial(V fn, V forms, V env, V *out) {
  if (!PE_BINDINGS || fn <= 0 || ref_state != 1 || !ge_has_protection ||
      ge_template || private_dynamic || dynamic_bindings || effect_fence)
    return 0;
  RefSeen *target = ref_seen(fn, 0);
  if (!target || target->expected < 0 || !pe_has_binding[target->expected])
    return 0;
  if (ge_depth_limit != GE_ROOMY_DEPTH || !rnumroom() || !rready() ||
      marker != rd(ref_cells[SR_MARK]) || !ac_clean_env(env))
    return 0;
  V lookup = rh(rh(context)), origin = at(context, 3);
  int allowance = 512;
  if (!ac_disjoint(forms, lookup, origin, &allowance, 0))
    return 0;
  for (unsigned i = 0; i < PE_BINDINGS; i++) {
    const BindingPlan *b = &pe_bindings[i];
    const PeCase *p = &b->call;
    if (p->target != target->expected)
      continue;
    PeMatch match;
    V values[64];
    match.projected = values;
    match.matched_words = 0;
    for (int j = 0; j < p->count; j++)
      match.assigned[j] = 0;
    if (!pe_eq(p->argument, forms, p, &match))
      continue;
    int valid = 1;
    for (int j = 0; j < b->count && valid; j++) {
      PeEdge term = pe_projections[b->projections + j];
      V v = pe_val(term.d, &match, 0);
      if (!term.a) {
        V row = ge_binding(v, env, 0);
        if (!row || row == lookup || row == origin || lk_failed)
          valid = 0;
        else
          values[j] = lk_tail(row);
      } else if (v == lookup || v == origin || (!v && term.a == 3) || (v && !lk_pair(v)))
        valid = 0;
      else
        values[j] = term.a == 2 ? lk_tail(v) : lk_head(v);
    }
    for (int j = 0; j < b->empty && valid; j++)
      if (values[pe_checks[b->checks + j]])
        valid = 0;
    if (valid && !lk_failed && pe_execute(p, &match, out)) {
      rmetric(49, 1);
      return 1;
    }
  }
  return 0;
}
