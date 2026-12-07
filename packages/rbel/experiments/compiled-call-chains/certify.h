/* Compare the live library with the original Bel values. The correspondence
 * is one-to-one, including repeated operands and captured lexical cells. */
typedef struct {
  V head, tail;
} RefEdge;
#include "reference.inc"
extern V rpublished(void);
static V ref_world, ref_origin, ref_map[SR_PAIRS], ref_symbols[SR_COUNT],
    ref_cells[SR_COUNT];
static int ref_queue[SR_PAIRS], ref_top, ref_state, ref_reason;
static unsigned ref_pass, ref_pair_count;
#define REF_SLOTS 65536
typedef struct {
  V object;
  int expected;
  unsigned pass, fields;
} RefSeen;
static RefSeen ref_table[REF_SLOTS];
static unsigned ref_slot(V x) { return (hash(x) >> 16) & (REF_SLOTS - 1); }
static RefSeen *ref_seen(V x, int create) {
  unsigned h = ref_slot(x);
  for (int n = 0; n < 64; n++) {
    RefSeen *s = &ref_table[(h + n) & (REF_SLOTS - 1)];
    if (s->pass != ref_pass) {
      if (!create)
        return 0;
      *s = (RefSeen){x, -1, ref_pass, 0};
      return s;
    }
    if (s->object == x)
      return s;
  }
  return 0;
}
/* Keep the previous table readable by the write barrier even after a store
 * invalidates the certificate. Discard a dependent guard before replacing it. */
static int reference_global(V p) {
  RefSeen *s = ref_seen(p, 0);
  return s && s->expected >= 0;
}
static void discard_reference_guard(void) {
  if (protect_uses_reference) {
    protect_ok = 0;
    protect_uses_reference = 0;
  }
}
static int ref_watch(V x, unsigned fields) {
  RefSeen *s = ref_seen(x, 1);
  if (!s)
    return 0;
  s->fields |= fields;
  return 1;
}
void num_write(V object, int fields) {
  if (!ref_state || !ref_pass)
    return;
  RefSeen *s = ref_seen(object, 0);
  if (s && (s->fields & fields))
    ref_state = 0;
}
void num_public(void) {
  if (ref_state < 0)
    ref_state = 0;
}
void num_reset(void) {
  discard_reference_guard();
  ref_state = 0;
  ref_world = 0;
}
static int ref_symbol(V x) {
  if ((x & 7) != 1)
    return -1;
  V chars = rnamelist(x);
  unsigned h = 2166136261u;
  char name[64];
  int n = 0;
  while (chars) {
    if (!rp(chars) || n >= 63)
      return -1;
    V ch = rh(chars);
    if ((ch & 7) != 2 || (unsigned)ch >> 3 >= 128)
      return -1;
    name[n++] = (char)((unsigned)ch >> 3);
    h = (h ^ (unsigned char)name[n - 1]) * 16777619u;
    chars = rd(chars);
  }
  name[n] = 0;
  for (int probes = 0; probes < 1024; probes++) {
    int i = sr_lookup[(h + probes) & 1023];
    if (i < 0)
      return -1;
    const char *text = sr_names[i];
    int j = 0;
    while (j < n && text[j] == name[j])
      j++;
    if (j == n && text[j] == 0) {
      ref_symbols[i] = x;
      return i;
    }
  }
  return -1;
}
static int ref_equal(V expected, V actual) {
  if (expected == REF_WORLD)
    return actual == globe;
  if (expected >= 0) {
    if ((expected & 7) != 1)
      return expected == actual;
    int i = (unsigned)expected >> 3;
    if (ref_symbols[i])
      return actual == ref_symbols[i];
    return ref_symbol(actual) == i;
  }
  if (actual == globe || !rp(actual))
    return 0;
  int pos = ~expected;
  if (ref_map[pos])
    return actual == ref_map[pos];
  RefSeen *s = ref_seen(actual, 1);
  if (!s || s->expected >= 0)
    return 0;
  ref_map[pos] = actual;
  s->expected = pos;
  ref_pair_count++;
  s->fields = 3;
  ref_queue[ref_top++] = pos;
  return 1;
}
static int ref_graph(void) {
  while (ref_top) {
    int i = ref_queue[--ref_top];
    V obj = ref_map[i];
    RefEdge e = sr_edges[i];
    if (!ref_equal(e.head, rh(obj)) || !ref_equal(e.tail, rd(obj))) {
      ref_reason = 100000 + i;
      return 0;
    }
  }
  return 1;
}
static int ref_verify(V ctx, V origin) {
  discard_reference_guard();
  ref_pair_count = 0;
  if (!rp(origin) || !rp(rh(ctx)) || ++ref_pass == 0)
    return 0;
  for (int i = 0; i < SR_PAIRS; i++)
    ref_map[i] = 0;
  for (int i = 0; i < SR_COUNT; i++) {
    ref_symbols[i] = 0;
    ref_cells[i] = 0;
  }
  ref_top = 0;
  V rows = globe;
  int n = 0;
  while (rows) {
    if (!rp(rows) || !rp(rh(rows)) || ++n > 2048)
      return 0;
    V cell = rh(rows);
    if (!ref_watch(rows, 3) || !ref_watch(cell, 1))
      return 0;
    int id = ref_symbol(rh(cell));
    if (id >= 0 && !ref_cells[id]) {
      if (sr_roots[id] == REF_ABSENT || !ref_watch(cell, 2) ||
          !ref_equal(sr_roots[id], rd(cell))) {
        ref_reason = 1000 + id;
        return 0;
      }
      ref_cells[id] = cell;
    }
    rows = rd(rows);
  }
  for (int i = 0; i < SR_COUNT; i++)
    if (sr_roots[i] != REF_ABSENT && !ref_cells[i]) {
      ref_reason = 2000 + i;
      return 0;
    }
  if (!ref_graph())
    return 0;
  V templates = rh(origin);
  n = 0;
  if (!ref_watch(origin, 1) || !ref_watch(rh(ctx), 2))
    return 0;
  for (V xs = templates; xs; xs = rd(xs)) {
    if (!rp(xs) || !rp(rh(xs)) || ++n > 2048 || !ref_watch(xs, 3) ||
        !ref_watch(rh(xs), 3))
      return 0;
  }
  for (int i = 0; i < SR_TEMPLATES; i++) {
    RefEdge e = sr_templates[i];
    if (!ref_map[~e.head]) {
      ref_reason = 7000 + i;
      return 0;
    }
    V c = find(templates, ref_map[~e.head], 2048);
    if (c < 0 || !ref_equal(e.tail, c ? rd(c) : 0)) {
      ref_reason = 3000 + i;
      return 0;
    }
    if (!ref_graph())
      return 0;
  }
  return 1;
}
static void ref_prepare(V ctx) {
  V origin = at(ctx, 3);
  if (ref_world == globe && ref_origin == origin && ref_state)
    return;
  if (!rpublished())
    return;
  ref_world = globe;
  ref_origin = origin;
  ref_reason = 0;
  ref_state = ref_verify(ctx, origin) ? 1 : -1;
  rmetric(23, 1);
  rmetric(24, ref_state == 1);
  if (ref_state < 0)
    rmetric(25, ref_reason ? ref_reason : 1);
}
