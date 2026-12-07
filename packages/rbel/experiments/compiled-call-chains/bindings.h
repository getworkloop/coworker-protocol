/* Execute the standard binding macros in their actual lexical and dynamic
 * environment. An unsupported form makes the enclosing trial retry in Bel. */
static int bx_live(int id, V env) {
  // bx_ready checked every dynamic binding. These names already have the
  // verified global definitions, so only a lexical shadow needs a lookup.
  V key = ref_symbols[id];
  unsigned mask = env < 0 ? lk_pairs[~env].scope_mask : 0;
  if (!env || (mask && !(mask & lk_name_bit(key))))
    return 1;
  V cell = ge_row(key, env);
  return !lk_failed && (!cell || lk_tail(cell) == rd(ref_cells[id]));
}
static int bx_ready(void) {
  if (ref_state != 1 || marker != rd(ref_cells[SR_MARK]) || !rnumroom())
    return 0;
  int count = 0;
  for (V rows = dynamic_bindings; rows; rows = rd(rows)) {
    if (++count > 8 || !rp(rows) || !rp(rh(rows)))
      return 0;
    V name = rh(rh(rows));
    if (name != ref_symbols[SR_LOCK] && name != ref_symbols[SR_ERR] &&
        name != ref_symbols[SR_INS] && name != ref_symbols[SR_OUTS])
      return 0;
  }
  return 1;
}
static int bx_capture(V env, V *capture) {
  if (!bx_live(SR_FN, env) || !bx_live(SR_LIST, env))
    return 0;
  V row = ge_binding(ref_symbols[SR_SCOPE], env, 0);
  *capture = row ? lk_tail(row) : env;
  return !lk_failed;
}
static V bx_expression(V forms) {
  if (!forms)
    return 0;
  if (!lk_pair(forms))
    return lk_missing();
  return lk_tail(forms) ? lk_cons(ref_symbols[SR_DO], ge_prepend(forms, 0))
                        : lk_head(forms);
}
static int bx_macro(V fn, V forms, V env, V *out) {
  if (ref_state != 1)
    return 0;
  int make = fn == rd(ref_cells[SR_FN]), sequence = fn == rd(ref_cells[SR_DO]);
  int single = fn == rd(ref_cells[SR_LET]),
      simultaneous = fn == rd(ref_cells[SR_WITH]),
      successive = fn == rd(ref_cells[SR_WITHS]);
  if (!(make || sequence || single || simultaneous || successive) ||
      !bx_ready())
    return 0;
  if (make) {
    if (!lk_pair(forms) || !bx_live(SR_LIST, env))
      return 0;
    V row = ge_binding(ref_symbols[SR_SCOPE], env, 0);
    V scope = row ? lk_tail(row) : env;
    V expr = bx_expression(lk_tail(forms));
    *out = lk_cons(
        sy(LIT), lk_cons(sy(CLO), lk_cons(scope, ge_l2(lk_head(forms), expr))));
    return 1;
  }
  if (sequence) {
    if (!forms) {
      *out = 0;
      return 1;
    }
    for (int i = 0; i < 40 && lk_pair(forms) && !lk_failed; i++) {
      V term = lk_head(forms);
      forms = lk_tail(forms);
      if (!forms) {
        *out = ge_eval(term, env);
        return 1;
      }
      V capture;
      if (!bx_capture(env, &capture))
        break;
      V var = lk_cons(marker, 0), value = ge_eval(term, env);
      env = lk_extend(var, lk_cons(value, 0), capture);
    }
    *out = lk_missing();
    return 1;
  }
  if (!lk_pair(forms))
    return 0;
  V pairs = lk_head(forms), body = lk_tail(forms);
  if (successive) {
    while (pairs && !lk_failed) {
      if (!ge_tick() || !lk_pair(pairs) || !lk_pair(lk_tail(pairs)) ||
          !bx_live(SR_LET, env))
        break;
      V capture;
      if (!bx_capture(env, &capture))
        break;
      V name = lk_head(pairs), value = ge_eval(ge_at(pairs, 1), env);
      if (lk_failed ||
          !ge_bind(lk_cons(name, 0), lk_cons(value, 0), &capture, 0))
        break;
      env = capture;
      pairs = lk_tail(lk_tail(pairs));
      if (!bx_live(SR_WITHS, env))
        break;
    }
    if (pairs || lk_failed || !bx_live(SR_WITHS, env)) {
      *out = lk_missing();
      return 1;
    }
    *out = ge_eval(lk_cons(ref_symbols[SR_DO], ge_prepend(body, 0)), env);
    return 1;
  }
  V capture;
  if (!bx_capture(env, &capture))
    return 0;
  V names[32], operands[32], values[32];
  int count = 0;
  if (single) {
    if (!lk_pair(body))
      return 0;
    names[0] = pairs;
    operands[0] = lk_head(body);
    count = 1;
    body = lk_tail(body);
  } else {
    while (pairs && !lk_failed) {
      if (count == 32 || !lk_pair(pairs) || !lk_pair(lk_tail(pairs))) {
        *out = lk_missing();
        return 1;
      }
      names[count] = lk_head(pairs);
      operands[count++] = ge_at(pairs, 1);
      pairs = lk_tail(lk_tail(pairs));
    }
  }
  V expr = bx_expression(body);
  for (int i = 0; i < count && !lk_failed; i++)
    values[i] = ge_eval(operands[i], env);
  if (lk_failed) {
    *out = 0;
    return 1;
  }
  V params = 0, args = 0;
  while (count) {
    --count;
    params = lk_cons(names[count], params);
    args = lk_cons(values[count], args);
  }
  if (lk_failed || !ge_bind(params, args, &capture, 0)) {
    *out = lk_missing();
    return 1;
  }
  *out = ge_eval(expr, capture);
  return 1;
}
