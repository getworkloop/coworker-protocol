

static int lk_failed, lk_work, lk_used, local_start, private_writes;
static int effect_fence;
static V private_dynamic;
static Gen effect_clock, draws;
static Gen trial_random_state, region_random_state;
static int trial_drew, region_drew, region_draws, region_writes;
extern V rready(void), rcoin(void);
extern Gen rstate(void);
extern void rrestore(Gen);
extern void rstoretail(V, V);
typedef struct {
  V lookup, origin, lookup_tail, origin_tail;
} CacheSnapshot;
static CacheSnapshot region_caches, trial_caches;
static void remember_caches(CacheSnapshot *saved, V lookup, V origin) {
  if (!saved->lookup)
    *saved = (CacheSnapshot){lookup, origin, rd(lookup), rd(origin)};
}
static void restore_caches(CacheSnapshot *saved) {
  if (!saved->lookup)
    return;
  if (rd(saved->lookup) != saved->lookup_tail)
    rstoretail(saved->lookup, saved->lookup_tail);
  if (rd(saved->origin) != saved->origin_tail)
    rstoretail(saved->origin, saved->origin_tail);
}
/* The evaluator clears these two guest cells on a local store. Restore their
 * actual tails if the enclosing trial or region retries. */
static int clear_symbol_caches(void) {
  V lookup = rh(rh(context)), origin = at(context, 3);
  if (!rp(lookup) || !rp(origin) || lookup == origin || !protect_ok ||
      is_global(lookup) || is_global(origin))
    return 0;
  if (region_caches.lookup &&
      (region_caches.lookup != lookup || region_caches.origin != origin))
    return 0;
  remember_caches(&region_caches, lookup, origin);
  remember_caches(&trial_caches, lookup, origin);
  if (rd(lookup))
    rstoretail(lookup, 0);
  if (rd(origin))
    rstoretail(origin, 0);
  return 1;
}
static V lk_match;
typedef struct {
  V a, d, heap;
  unsigned scope_mask;
  unsigned char binding, scope, written;
} LocalPair;
enum { LOCAL_CAPACITY = 4096 };
static LocalPair lk_pairs[LOCAL_CAPACITY];
#include "local-compaction.h"
static V lk_missing(void) {
  lk_failed = 1;
  return 0;
}
static V lk_pair(V v) { return v < 0 || rp(v); }
static V lk_cons(V a, V d) {
  if (lk_used >= LOCAL_CAPACITY)
    return lk_missing();
  lk_pairs[lk_used] = (LocalPair){a, d, -1};
  return ~lk_used++;
}
static V lk_head(V x) {
  return x < 0 ? lk_pairs[~x].a : rp(x) ? rh(x) : x ? lk_missing() : 0;
}
static V lk_tail(V x) {
  return x < 0 ? lk_pairs[~x].d : rp(x) ? rd(x) : x ? lk_missing() : 0;
}
static V lk_id(V x, V y) { return x == y; }
static V lk_type(V x) { return x < 0 ? rtype(context) : rtype(x); }
static V lk_args(Args args) {
  V xs = args.tail;
  for (int i = args.count; i > 0; i--)
    xs = lk_cons(args.prefix[i - 1], xs);
  return xs;
}
/* A missing bit rules out lexical shadowing. A zero mask denotes a
 * scope assembled by other code, and forces the ordinary row lookup. */
/* Compaction can move a private variable. Its scope-filter bit has to stay
 * stable until the call finishes. Lookup compares identities after the filter. */
static unsigned lk_name_bit(V name) {
  return name < 0 ? 1u : 1u << (hash(name) >> 27);
}
static V lk_extend(V name, V value, V rest) {
  unsigned mask = !rest ? 1u : rest < 0 ? lk_pairs[~rest].scope_mask : 0u;
  V cell = lk_cons(name, value);
  if (cell < 0)
    lk_pairs[~cell].binding = 1;
  V pair = lk_cons(cell, rest);
  if (pair < 0) {
    lk_pairs[~pair].scope = 1;
    if (mask)
      lk_pairs[~pair].scope_mask = mask | lk_name_bit(name);
  }
  return pair;
}
static V lk_scope(Env *e) {
  if (e->materialized >= 0)
    return e->materialized;
  V result = e->captured;
  for (int i = 0; i < e->count; i++)
    result = lk_extend(e->names[i], e->values[i], result);
  return result;
}
/* Ordinary results are child-first. Defer an escaping forward edge or cycle
 * to Bel, which can publish any graph through its real binding cells. */
static int local_exportable(V v) {
  if (!private_writes || v >= 0)
    return 1;
  int top = ~v;
  lk_pairs[top].heap = -3;
  int ok = 1;
  for (int i = top; i >= 0; i--) {
    LocalPair *p = &lk_pairs[i];
    if (p->heap != -3)
      continue;
    p->heap = -1;
    V edges[2] = {p->a, p->d};
    for (int j = 0; j < 2; j++)
      if (edges[j] < 0) {
        int child = ~edges[j];
        if (child >= i)
          ok = 0;
        else
          lk_pairs[child].heap = -3;
      }
  }
  return ok;
}
static V lk_export(V v) {
  if (v >= 0)
    return v;
  int n = ~v;
  lk_pairs[n].heap = -2;
  for (int i = n; i >= 0; i--) {
    LocalPair *p = &lk_pairs[i];
    if (p->heap != -2)
      continue;
    if (p->a < 0)
      lk_pairs[~p->a].heap = -2;
    if (p->d < 0)
      lk_pairs[~p->d].heap = -2;
  }
  for (int i = 0; i <= n; i++) {
    LocalPair *p = &lk_pairs[i];
    if (p->heap != -2)
      continue;
    V a = p->a >= 0 ? p->a : lk_pairs[~p->a].heap;
    V d = p->d >= 0 ? p->d : lk_pairs[~p->d].heap;
    p->heap = cons(a, d);
  }
  return lk_pairs[n].heap;
}
typedef struct {
  V key, spec, rows, world, value;
  Gen generation;
} LibraryGuard;
static LibraryGuard guards[64];
static V lk_bf_2dfast_2dshape(V, V);

static V lk_check_bindings(V rows, V ctx) {
  if (!ensure_protection(ctx))
    return 0;
  for (int i = 0; rows && i < 128; i++, rows = rd(rows)) {
    if (!rp(rows))
      return 0;
    V spec = rh(rows);
    if (!rp(spec))
      return 0;
    V cell = find(globe, rh(spec), 2048);
    if (cell <= 0 || !lk_bf_2dfast_2dshape(rd(cell), rd(spec)) || lk_failed)
      return 0;
  }
  return !rows;
}
/* When the evaluator has not checked a rule yet, compare every required
 * live binding against the same source template. Keep the result privately.
 * A store into a protected definition invalidates this comparison. */
static V lk_guard(V key, V spec, V ctx, V cache) {
  if (!rp(cache))
    return 0;
  V rows = rd(cache);
  Gen generation = world_version + watched_writes;
  LibraryGuard *guard = &guards[(hash(key) >> 16) & 63];
  if (guard->key == key && guard->spec == spec && guard->rows == rows &&
      guard->world == globe && guard->generation == generation)
    return guard->value;
  V found = find(rows, key, 128);
  if (found < 0)
    return 0;
  V valid = found ? rd(found) : lk_check_bindings(spec, ctx);
  if (!lk_failed)
    *guard = (LibraryGuard){key, spec, rows, globe, valid, generation};
  return valid;
}
static V lk_guard_text(const char *key, V cache) {
  V rows = rd(cache);
  for (int i = 0; rp(rows) && i < 128; i++, rows = rd(rows)) {
    V row = rh(rows);
    if (rp(row) && spelling(rh(row), key))
      return rd(row);
  }
  return 0;
}
static V lk_gcell(V name) {
  V row = lookup_cell(name, 0);
  return row < 0 ? lk_missing() : row;
}
