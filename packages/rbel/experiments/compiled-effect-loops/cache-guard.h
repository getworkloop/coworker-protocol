/* Skip verified standard-library subgraphs while checking whether either
 * evaluator cache cell is reachable through program bindings or templates. */
enum { AC_VISIT = 8192 };
static V ac_seen[AC_VISIT], ac_pending[AC_VISIT];
static unsigned ac_stamps[AC_VISIT], ac_stamp;
static int ac_separate(V ctx) {
  if (ref_state != 1 || !rp(rh(ctx)))
    return 0;
  V lookup = rh(rh(ctx)), origin = at(ctx, 3);
  if (!rp(lookup) || !rp(origin) || lookup == origin)
    return 0;
  RefSeen *a = ref_seen(lookup, 0), *d = ref_seen(origin, 0);
  if ((a && a->expected >= 0) || (d && d->expected >= 0))
    return 0;
  if (++ac_stamp == 0) {
    for (unsigned i = 0; i < AC_VISIT; i++)
      ac_stamps[i] = 0;
    ac_stamp = 1;
  }
  int top = 0, visited = 0;
  ac_pending[top++] = globe;
  ac_pending[top++] = rh(origin);
  while (top) {
    V p = ac_pending[--top];
    if (p == lookup || p == origin)
      return 0;
    if (!rp(p))
      continue;
    RefSeen *known = ref_seen(p, 0);
    if (known && known->expected >= 0)
      continue;
    unsigned i = (hash(p) >> 16) & (AC_VISIT - 1);
    while (ac_stamps[i] == ac_stamp && ac_seen[i] != p)
      i = (i + 1) & (AC_VISIT - 1);
    if (ac_stamps[i] == ac_stamp)
      continue;
    if (++visited > AC_VISIT / 2 || top + 2 > AC_VISIT)
      return 0;
    ac_stamps[i] = ac_stamp;
    ac_seen[i] = p;
    ac_pending[top++] = rh(p);
    ac_pending[top++] = rd(p);
  }
  return 1;
}
