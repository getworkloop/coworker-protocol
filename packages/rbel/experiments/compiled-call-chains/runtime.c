/* Generated Wasm bodies use ordinary Bel values. Run until they return or need
 * an ordinary guest operation. On that boundary, rebuild the original Bel
 * continuation around the pending instruction, including evaluated operands. */
typedef int V;
typedef unsigned long long Gen;
/* Reads of the guest heap can be reused until a call can change it. */
extern __attribute__((pure)) V rh(V), rd(V), rp(V);
extern V rjoin(V, V), rclosure(V, V), rtype(V),
    rroom(void);
extern V rindex(V), rcap(void);
extern V rnamelist(V), rfastslot(void), rscopesym(void);
extern V sy(int), rmarker(V), rhook(V), rfind(V, V), ro(void), rapplysym(void);
extern void rcontext(V), rmetric(int, int);
extern Gen rworldgen(void);
enum {
  IF,
  LIT,
  QUOTE,
  MAC,
  CLO,
  PRIM,
  EVAL,
  CALL,
  RET,
  ID,
  CAR,
  CDR,
  TYPE,
  JOIN,
  WHERE,
  DYN,
  CCC,
  AFTER,
  THREAD,
  BQUOTE,
  THEN,
  CALLMARK,
  K_IF,
  K_ARG,
  K_OP,
  K_MAC
};
enum { PAUSE = -2, ABORT = -3 };
enum { ENTERS, CALLS, RETURNS, EDGES, RESUMES, WORLD_SCANS, LOCAL_WRITES };
enum { FRAMES = 96 };
static V context, queue, marker, pendingop, pendinga, pendingb, pendenv,
    pendctx;
static int available, depth, ticks, broken, frame_count, callcount;
typedef struct {
  V kind, fn, forms, env, ctx, previous;
} Frame;
static Frame suspended[FRAMES];
typedef struct {
  V key, value;
  Gen gen;
} Slot;
static Slot shapes[8192], globals[2048];
static Gen version, world_version, filled;
static V shape_marker = -1;
static V globe, filled_globe;
static int complete;
enum { N_FN, N_LET, N_OR, N_AND, N_LIST, N_SCOPE, N_GLOBE, N_VIRTUAL, N_COUNT };
static const char *const labels[] = {"fn",   "let",   "or",    "and",
                                     "list", "scope", "globe", "virfns"};
static V symbols[N_COUNT], macro_values[N_COUNT];
static int spelling(V symbol, const char *name) {
  if ((symbol & 7) != 1)
    return 0;
  V xs = rnamelist(symbol);
  for (int i = 0; name[i]; i++) {
    if (!rp(xs) || rh(xs) != ((name[i] << 3) | 2))
      return 0;
    xs = rd(xs);
  }
  return !xs;
}
static void names(V ctx);
static int certified(void);
/* The code cache depends on the pairs the compiler actually inspected.
 * A store to any watched cell advances the generation before the write.
 * Collisions in this bit set cause an extra invalidation. */
static unsigned watched[16384];
static Gen mutations, watch_world;
static void observe(V p) {
  unsigned bit = ((unsigned)p >> 3) & ((16384u << 5) - 1);
  watched[bit >> 5] |= 1u << (bit & 31);
}
#define WORLD_WORDS (1u << 18)
typedef struct {
  unsigned stamp, bits;
} Marks;
static Marks protected[WORLD_WORDS];
static V scanstack[4096], protect_globe, protect_templates;
static Gen protect_epoch;
static unsigned mark_stamp, scantop;
static int protect_ok, disabled;
static int protect_uses_reference;
static int reference_global(V p);
static int is_global(V p) {
  unsigned index = (unsigned)rindex(p), word = index >> 5;
  if (word >= WORLD_WORDS)
    return 1;
  return (protected[word].stamp == mark_stamp &&
          (protected[word].bits & (1u << (index & 31)))) ||
         (protect_uses_reference && reference_global(p));
}
static int add_global(V p) {
  if (!p || (p & 7))
    return 1;
  if (!rp(p))
    return 0;
  unsigned index = (unsigned)rindex(p), word = index >> 5;
  if (word >= WORLD_WORDS)
    return 0;
  Marks *m = &protected[word];
  unsigned bit = 1u << (index & 31);
  if (m->stamp != mark_stamp) {
    m->stamp = mark_stamp;
    m->bits = 0;
  }
  if ((m->bits & bit) || (protect_uses_reference && reference_global(p)))
    return 1;
  if (scantop == 4096)
    return 0;
  m->bits |= bit;
  scanstack[scantop++] = p;
  return 1;
}
static Gen watched_writes;
void notify_write(V p) {
  if (protect_ok && is_global(p)) {
    watched_writes++;
    protect_ok = 0;
  }
  unsigned bit = ((unsigned)p >> 3) & ((16384u << 5) - 1);
  if (watched[bit >> 5] & (1u << (bit & 31)))
    mutations++;
}
static void observe_fields(V p, int n) {
  while (n-- && rp(p)) {
    observe(p);
    p = rd(p);
  }
}
static V cons(V a, V b) {
  if (broken || a < 0 || b < 0 || --available < FRAMES * 18 + 48) {
    broken = 1;
    return 0;
  }
  return rjoin(a, b);
}
static V at(V xs, int n) {
  while (n-- > 0) {
    if (!rp(xs))
      return -1;
    xs = rd(xs);
  }
  return rp(xs) ? rh(xs) : -1;
}
static int budget(void) { return !broken && ++ticks < 18000; }
typedef struct {
  Gen gen;
  V fn, kind, prim;
} Callable;
static Callable callables[4096];
static Callable *describe(V fn) {
  unsigned h = ((((unsigned)fn >> 3) * 2654435761u) >> 16) & 4095;
  Callable *c = &callables[h];
  if (version && c->gen == version && c->fn == fn)
    return c;
  c->fn = fn;
  c->gen = version;
  c->kind = c->prim = -1;
  if (rp(fn)) {
    observe(fn);
    if (rh(fn) == sy(LIT) && rp(rd(fn))) {
      V tags = rd(fn);
      observe(tags);
      c->kind = rh(tags);
      if (c->kind == sy(PRIM) && rp(rd(tags))) {
        V name = rd(tags);
        observe(name);
        c->prim = rh(name);
      }
    }
  }
  return c;
}
static V tag(V v) { return describe(v)->kind; }
static V find(V xs, V key, int bound) {
  for (int i = 0; xs && i < bound; i++) {
    if (!rp(xs))
      return -1;
    V row = rh(xs);
    if (!rp(row))
      return -1;
    if (rh(row) == key)
      return row;
    xs = rd(xs);
  }
  return xs ? -1 : 0;
}
static unsigned hash(V key) {
  unsigned h = (unsigned)key;
  return (h >> 3) * 2654435761u;
}
static void populate(void) {
  if (filled == world_version && filled_globe != globe)
    for (int i = 0; i < 2048; i++)
      globals[i].gen = 0;
  complete = 0;
  filled = world_version;
  filled_globe = globe;
  V xs = globe;
  for (int n = 0; xs && n < 2048; n++) {
    if (!rp(xs))
      return;
    V cell = rh(xs);
    if (!rp(cell))
      return;
    V key = rh(cell);
    unsigned idx = (hash(key) >> 16) & 2047;
    for (int i = 0; i < 16; i++) {
      Slot *s = &globals[(idx + i) & 2047];
      if (s->gen != world_version) {
        s->gen = world_version;
        s->key = key;
        s->value = cell;
        break;
      }
      if (s->key == key)
        break;
      if (i == 15)
        return;
    }
    xs = rd(xs);
  }
  complete = !xs;
}
static V lookup_cell(V key, V env) {
  V row = find(env, key, 128);
  if (row)
    return row;
  if (filled != world_version || filled_globe != globe)
    populate();
  if (!complete)
    return rfind(key, env);
  unsigned idx = (hash(key) >> 16) & 2047;
  for (int i = 0; i < 16; i++) {
    Slot *s = &globals[(idx + i) & 2047];
    if (s->gen != world_version)
      return 0;
    if (s->key == key)
      return s->value;
  }
  return rfind(key, env);
}
#include "certify.h"
typedef struct {
  V *prefix;
  int count;
  V tail;
} Args;
typedef struct {
  V captured, materialized;
  int count;
  V names[18], values[18];
} Env;

static V materialize_env(Env *env) {
  if (env->materialized >= 0)
    return env->materialized;
  V result = env->captured;
  for (int i = 0; i < env->count; i++)
    result = cons(cons(env->names[i], env->values[i]), result);
  env->materialized = result;
  return result;
}
/* Direct lexical slots still honor dynamic shadowing. A control operation
 * returns to the scheduler before it can replace this chain. */
static V dynamic_bindings;
#define DYNAMIC_KEYS 8
typedef struct {
  V names[DYNAMIC_KEYS], values[DYNAMIC_KEYS];
  int count;
  Gen id;
} DynamicSignature;
static DynamicSignature signatures[64];
static V dynamic_cells[DYNAMIC_KEYS];
static int dynamic_count;
static Gen dynamic_id, last_dynamic_id = 1;

/* Cache a pure result across scopes only when all their names and values are
 * equal immediate values. Pair-valued bindings use the ordinary lookup. */
static void read_dynamic_bindings(V rows) {
  dynamic_bindings = rows;
  dynamic_count = 0;
  dynamic_id = 1;
  if (!rows)
    return;
  DynamicSignature current;
  unsigned h = 2166136261u;
  while (rows) {
    if (dynamic_count == DYNAMIC_KEYS || !rp(rows) || !rp(rh(rows)))
      goto uncommon;
    V cell = rh(rows), name = rh(cell), value = rd(cell);
    if ((name & 7) != 1 || (value && (value & 7) != 1 && (value & 7) != 2))
      goto uncommon;
    int i = dynamic_count++;
    dynamic_cells[i] = cell;
    current.names[i] = name;
    current.values[i] = value;
    h = ((h ^ (unsigned)name) * 16777619u ^ (unsigned)value) * 16777619u;
    rows = rd(rows);
  }
  current.count = dynamic_count;
  DynamicSignature *stored = &signatures[(h ^ (h >> 16)) & 63];
  if (stored->count == current.count) {
    int i = 0;
    while (i < current.count && stored->names[i] == current.names[i] &&
           stored->values[i] == current.values[i])
      i++;
    if (i == current.count) {
      dynamic_id = stored->id;
      return;
    }
  }
  if (last_dynamic_id == (Gen)-1) {
    dynamic_id = 0;
    return;
  }
  current.id = ++last_dynamic_id;
  /* Write only the occupied slots. */
  for (int i = 0; i < current.count; i++) {
    stored->names[i] = current.names[i];
    stored->values[i] = current.values[i];
  }
  stored->count = current.count;
  dynamic_id = stored->id = current.id;
  return;
uncommon:
  dynamic_id = 0;
  dynamic_count = -1;
}
/* If evaluation read a dynamic binding, an unfinished recursive call
 * should expose its ordinary continuation at the call boundary. */
static int read_dynamic;
static V deferred_bindings;
static Gen deferred_world;
static V dynamic_cell(V key) {
  if (dynamic_count < 0) {
    V row = find(dynamic_bindings, key, 128);
    if (row > 0)
      read_dynamic = 1;
    return row;
  }
  for (int i = 0; i < dynamic_count; i++)
    if (rh(dynamic_cells[i]) == key) {
      read_dynamic = 1;
      return dynamic_cells[i];
    }
  return 0;
}
static V getval(V key, Env *env) {
  if (dynamic_bindings) {
    V cell = dynamic_cell(key);
    if (cell)
      return cell < 0 ? -4 : rd(cell);
  }
  for (int i = env->count - 1; i >= 0; i--)
    if (env->names[i] == key)
      return env->values[i];
  V row = lookup_cell(key, env->captured);
  return row > 0 ? rd(row) : row < 0 ? -4 : -1;
}
static V arglist(Args args) {
  V out = args.tail;
  for (int i = args.count; i > 0; i--)
    out = cons(args.prefix[i - 1], out);
  return out;
}
static int take(Args *args, V *value) {
  if (args->count) {
    *value = *args->prefix++;
    args->count--;
    return 1;
  }
  if (!args->tail)
    return 0;
  if (!rp(args->tail))
    return -1;
  *value = rh(args->tail);
  args->tail = rd(args->tail);
  return 1;
}
static int pause_eval(V p, Env *env) {
  pendingop = sy(EVAL);
  pendinga = p;
  pendenv = materialize_env(env);
  pendctx = context;
  return PAUSE;
}
static int pause_call(V fn, Args args, Env *env) {
  pendingop = sy(CALL);
  pendinga = fn;
  pendingb = arglist(args);
  pendenv = materialize_env(env);
  pendctx = context;
  return PAUSE;
}
static void save(V kind, V fn, V forms, Env *env, V previous) {
  if (frame_count >= FRAMES) {
    broken = 1;
    return;
  }
  suspended[frame_count++] =
      (Frame){kind, fn, forms, materialize_env(env), context, previous};
}
/* A cached guard only describes definitions and templates reachable from
 * this world's global cells. A local write cannot change that graph. The
 * ordinary mutation and both ordinary symbol caches remain in use. */
static int ensure_protection(V ctx) {
  if (disabled || !rp(ctx) || !rp(rh(ctx)) ||
      rcap() > (int)(32 * WORLD_WORDS) || !rhook(ctx))
    return 0;
  V origin = at(ctx, 3), world = rd(rh(ctx));
  if (!rp(origin) || !rp(rh(rh(ctx))))
    return 0;
  V templates = rh(origin);
  Gen epoch = rworldgen();
  if (!protect_ok || protect_epoch != epoch || world != protect_globe ||
      templates != protect_templates) {
    if (++mark_stamp == 0) {
      disabled = 1;
      return 0;
    }
    protect_ok = 0;
    scantop = 0;
    protect_epoch = epoch;
    protect_globe = world;
    protect_templates = templates;
    /* The verified graph is closed except for its edge to the world, which
     * is an explicit scan root. The scan still follows every user binding. */
    protect_uses_reference = ref_state == 1 && ref_world == world &&
                             ref_origin == origin;
    if (!add_global(world) || !add_global(templates))
      return 0;
    unsigned visited = protect_uses_reference ? ref_pair_count : 0;
    while (scantop) {
      if (++visited > 196608)
        return 0;
      V p = scanstack[--scantop];
      if (!add_global(rd(p)) || !add_global(rh(p)))
        return 0;
    }
    protect_ok = 1;
    rmetric(WORLD_SCANS, 1);
  }
  return 1;
}
int local_write(V cell, V value, V ctx) {
  if (disabled || !rp(cell) || !rp(ctx) || !rp(rh(ctx)) ||
      rcap() > (int)(32 * WORLD_WORDS) || !rhook(ctx))
    return 0;
  if (rp(value) && rh(value) == sy(LIT) && rp(rd(value)) &&
      rh(rd(value)) == sy(MAC))
    return 0;
  V origin = at(ctx, 3), world = rd(rh(ctx));
  if (!rp(origin) || !rp(rh(rh(ctx))))
    return 0;
  if (cell == origin || cell == rh(ctx) || cell == rh(rh(ctx)))
    return 0;
  if (!ensure_protection(ctx))
    return 0;
  if (is_global(cell))
    return 0;
  rmetric(LOCAL_WRITES, 1);
  return 1;
}
static V l2(V a, V b) { return cons(a, cons(b, 0)); }
static V l4(V a, V b, V c, V d) { return cons(a, cons(b, l2(c, d))); }
static V l5(V a, V b, V c, V d, V e) { return cons(a, l4(b, c, d, e)); }
static V l7(V a, V b, V c, V d, V e, V f, V g) {
  return cons(a, cons(b, l5(c, d, e, f, g)));
}
static int pause_macro(V fn, V forms, Env *env) {
  V proc = at(fn, 2), origin = at(context, 3);
  if (proc < 0 || !rp(origin))
    return ABORT;
  V row = find(rh(origin), fn, 512);
  if (row < 0)
    return ABORT;
  pause_call(proc, (Args){0, 0, forms}, env);
  if (row)
    pendctx = l5(rh(context), at(context, 1), at(context, 2), origin, rd(row));
  save(K_MAC, fn, forms, env, 0);
  return PAUSE;
}
static int readexpr(V p, Env *env) {
  if (p == 0 || p == 1 || (p & 7) == 2 || (p & 7) == 3)
    return p;
  if ((p & 7) == 1 || (rp(p) && rh(p) == marker)) {
    if (p == ro() || p == rapplysym())
      return p;
    V v = getval(p, env);
    if (v >= 0)
      return v;
    if (v == -1 && (p == symbols[N_SCOPE] || spelling(p, "scope"))) {
      symbols[N_SCOPE] = p;
      return materialize_env(env);
    }
    if (v == -1 && p == symbols[N_GLOBE])
      return globe;
    return pause_eval(p, env);
  }
  if (!rp(p))
    return pause_eval(p, env);
  V head = rh(p), tail = rd(p);
  if (head == sy(LIT))
    return p;
  if (head == sy(QUOTE) && rp(tail) && !rd(tail))
    return rh(tail);
  if ((head & 7) == 2) {
    V xs = p;
    for (int i = 0; xs && i < 128 && rp(xs) && (rh(xs) & 7) == 2; i++)
      xs = rd(xs);
    if (!xs)
      return p;
  }
  return pause_eval(p, env);
}
static int apply(V, Args, Env *);
static int macro_call(V, V, Env *);
#include "bodies.inc"

static int shape(V p, int level) {
  if (!rp(p))
    return 1;
  unsigned i = (hash(p) >> 16) & 8191;
  Slot *slot = &shapes[i];
  if (version && slot->gen == version && slot->key == p)
    return slot->value;
  if (level == 24 || !budget())
    return 0;
  observe(p);
  V head = rh(p);
  int result = 0;
  if (head == marker || head == sy(LIT) || head == sy(QUOTE) || (head & 7) == 2)
    result = 1;
  else if (head != sy(BQUOTE) && head != sy(WHERE) && head != sy(DYN) &&
           head != sy(CCC) && head != sy(AFTER) && head != sy(THREAD)) {
    int kind = head == sy(IF) ? 1 : 2, n = 0, k[9];
    unsigned h = kind;
    V xs = kind == 1 ? rd(p) : p;
    for (; xs && n < 9; n++) {
      if (!rp(xs))
        goto done;
      observe(xs);
      k[n] = shape(rh(xs), level + 1);
      if (!k[n])
        goto done;
      h = 31 * h + (unsigned)k[n];
      xs = rd(xs);
    }
    if (xs)
      goto done;
    for (int j = 0; j <= SHAPE_MASK; j++) {
      const Shape *candidate = &patterns[(h + j) & SHAPE_MASK];
      if (!candidate->id)
        break;
      if (candidate->kind != kind || candidate->n != n)
        continue;
      int same = 1;
      for (int c = 0; c < n; c++)
        if (k[c] != candidate->child[c]) {
          same = 0;
          break;
        }
      if (same) {
        result = candidate->id;
        break;
      }
    }
  }
done:
  if (!broken) {
    slot->gen = version;
    slot->key = p;
    slot->value = result;
  }
  return result;
}
static Gen names_gen, proof_gen;
static V names_world, proof_plan, proof_rows;
static int proof;
static void names(V ctx) {
  if (names_gen == world_version && names_world == globe)
    return;
  names_gen = world_version;
  names_world = globe;
  V scope_name = rscopesym();
  if (spelling(scope_name, "scope"))
    symbols[N_SCOPE] = scope_name;
  if (filled != world_version || filled_globe != globe)
    populate();
  for (int i = 0; i < N_COUNT; i++)
    macro_values[i] = 0;
  V xs = globe;
  for (int n = 0; rp(xs) && n < 2048; n++, xs = rd(xs)) {
    V row = rh(xs);
    if (!rp(row))
      break;
    V key = rh(row);
    for (int i = 0; i < N_COUNT; i++)
      if (!macro_values[i] &&
          (key == symbols[i] || (!symbols[i] && spelling(key, labels[i])))) {
        symbols[i] = key;
        macro_values[i] = rd(row);
        break;
      }
  }
}
static int certified(void) {
  V plan = rh(rfastslot());
  if (!rp(plan))
    return 0;
  V rows = rd(plan);
  if (proof_gen == world_version && proof_plan == plan && proof_rows == rows)
    return proof;
  proof_gen = world_version;
  proof_plan = plan;
  proof_rows = rows;
  proof = 0;
  for (int i = 0; rp(rows) && i < 128; i++, rows = rd(rows)) {
    V row = rh(rows);
    if (rp(row) && spelling(rh(row), "tree-comparison")) {
      proof = rd(row) == 1;
      break;
    }
  }
  return proof;
}
#include "library-support.h"
#include <library.inc>
static V spine_copy(V xs) {
  V data[48];
  int n = 0;
  for (; rp(xs) && n < 48; xs = rd(xs))
    data[n++] = rh(xs);
  if (xs)
    return -1;
  V out = 0;
  while (n)
    out = cons(data[--n], out);
  return out;
}
static int eval_new(V form, Env *env) {
  if (broken)
    return ABORT;
  if (depth >= 72 || !budget())
    return pause_eval(form, env);
  int n = shape(form, 0);
  if (!n)
    return pause_eval(form, env);
  depth++;
  int v = compiled(n, form, env);
  depth--;
  return v;
}
static int expand_live(V fn, V forms, Env *env) {
  if (depth >= 64 || !budget())
    return pause_macro(fn, forms, env);
  V proc = at(fn, 2), origin = at(context, 3);
  if (proc < 0 || !rp(origin))
    return ABORT;
  V row = find(rh(origin), fn, 512);
  if (row < 0)
    return ABORT;
  V outer = context;
  if (row) {
    context = l5(rh(outer), at(outer, 1), at(outer, 2), origin, rd(row));
    rcontext(context);
  }
  depth++;
  int result = apply(proc, (Args){0, 0, forms}, env);
  depth--;
  context = outer;
  rcontext(outer);
  if (result == PAUSE) {
    save(K_MAC, fn, forms, env, 0);
    return PAUSE;
  }
  if (result < 0)
    return result;
  return eval_new(result, env);
}
static int macro_call(V fn, V forms, Env *env) {
  if (dynamic_bindings || !certified())
    return expand_live(fn, forms, env);
  names(context);
  if (fn == macro_values[N_FN]) {
    if (!rp(forms) || !rp(rd(forms)) || rd(rd(forms)))
      return expand_live(fn, forms, env);
    V list = getval(symbols[N_LIST], env);
    if (list != macro_values[N_LIST])
      return expand_live(fn, forms, env);
    if (!symbols[N_SCOPE])
      return expand_live(fn, forms, env);
    V scope = getval(symbols[N_SCOPE], env);
    if (scope == -1)
      scope = materialize_env(env);
    if (scope < 0)
      return expand_live(fn, forms, env);
    return l5(sy(LIT), sy(CLO), scope, rh(forms), rh(rd(forms)));
  }
  if (fn == macro_values[N_LET]) {
    if (!rp(forms) || !rp(rd(forms)))
      return expand_live(fn, forms, env);
    V body = spine_copy(rd(rd(forms)));
    if (body < 0)
      return expand_live(fn, forms, env);
    V lambda = cons(symbols[N_FN], cons(cons(rh(forms), 0), body));
    return eval_new(l2(lambda, rh(rd(forms))), env);
  }
  if (fn == macro_values[N_OR]) {
    if (!forms)
      return 0;
    if (!rp(forms))
      return expand_live(fn, forms, env);
    V tail = spine_copy(rd(forms));
    if (tail < 0)
      return expand_live(fn, forms, env);
    V tmp = cons(marker, 0);
    V branch = l4(sy(IF), tmp, tmp, cons(symbols[N_OR], tail));
    return eval_new(l4(symbols[N_LET], tmp, rh(forms), branch), env);
  }
  if (fn == macro_values[N_AND]) {
    if (!forms)
      return 1;
    V terms[48];
    int n = 0;
    while (rp(forms) && n < 48) {
      terms[n++] = rh(forms);
      forms = rd(forms);
    }
    if (forms || !n)
      return ABORT;
    V form = terms[--n];
    while (n)
      form = cons(sy(IF), l2(terms[--n], form));
    return eval_new(form, env);
  }
  return expand_live(fn, forms, env);
}
typedef struct {
  V fn, marker, body, params, captured;
  int which;
  Gen gen;
} Entry;
static Entry entries[2048];
static V savedplan, blockedfn[128], blockedrow[128];
static Gen savedworld;
static int fast_candidate(V fn) {
  V plan = rh(rfastslot());
  if (!rp(plan))
    return 0;
  if (savedplan != plan || savedworld != world_version) {
    for (int i = 0; i < 128; i++)
      blockedfn[i] = 0;
    V qs = rh(plan);
    for (int i = 0; rp(qs) && i < 96; i++, qs = rd(qs)) {
      V row = rh(qs);
      if (!rp(row))
        break;
      V f = rh(row);
      unsigned j = (hash(f) >> 16) & 127;
      while (blockedfn[j] && blockedfn[j] != f)
        j = (j + 1) & 127;
      if (!blockedfn[j]) {
        blockedfn[j] = f;
        blockedrow[j] = row;
      }
    }
    savedplan = plan;
    savedworld = world_version;
  }
  unsigned j = (hash(fn) >> 16) & 127;
  for (int i = 0; i < 128 && blockedfn[j]; i++, j = (j + 1) & 127)
    if (blockedfn[j] == fn) {
      lk_match = blockedrow[j];
      return 1;
    }
  return 0;
}
static Entry *entry(V fn) {
  Entry *e = &entries[(hash(fn) >> 16) & 2047];
  if (e->fn == fn && e->gen == version && e->marker == marker)
    return e;
  observe_fields(fn, 5);
  V captured = at(fn, 2), p = at(fn, 3), body = at(fn, 4);
  e->fn = fn;
  e->gen = version;
  e->marker = marker;
  e->captured = captured;
  e->params = p;
  e->body = body;
  e->which = captured < 0 || p < 0 || body < 0 ? 0 : shape(body, 0);
  return e;
}
static int add_name(Env *scope, V key, V v) {
  if (scope->count >= 16 || key == 1 || key == ro() || key == rapplysym())
    return 0;
  if (scope->materialized >= 0)
    scope->materialized = cons(cons(key, v), scope->materialized);
  scope->names[scope->count] = key;
  scope->values[scope->count++] = v;
  return 1;
}
static int spec_fields(V param, V *pattern, V *expr) {
  V rest = rd(param);
  *pattern = 0;
  *expr = 0;
  if (rest) {
    if (!rp(rest))
      return 0;
    *pattern = rh(rest);
    rest = rd(rest);
  }
  if (rest) {
    if (!rp(rest) || rd(rest))
      return 0;
    *expr = rh(rest);
  }
  return 1;
}
/* A predicate or default can be arbitrary Bel. If it needs an effect, its
 * pending instruction is discarded here and the existing binder resumes from
 * the already-evaluated argument list. The speculative prefix only read
 * values and allocated fresh pairs. */
static int bind_pattern(V ps, Args vals, Env *scope, int level) {
  if (level >= 18)
    return 0;
  for (int visits = 0; visits < 40; visits++) {
    if (!ps)
      return !vals.count && !vals.tail;
    if ((ps & 7) == 1 || (rp(ps) && rh(ps) == marker))
      return add_name(scope, ps, arglist(vals));
    if (!rp(ps))
      return 0;
    V key = rh(ps), val = 0, pattern = 0, expr = 0;
    if (key == 1) {
      if (!spec_fields(ps, &pattern, &expr) || !expr)
        return 0;
      V actual = arglist(vals);
      V form = l2(expr, l2(sy(QUOTE), actual));
      int valid = eval_new(form, scope);
      if (valid <= 0)
        return 0;
      ps = pattern;
      continue;
    }
    if (key == sy(LIT) || key == ro())
      return 0;
    int got = take(&vals, &val);
    if (got < 0)
      return 0;
    if ((key & 7) == 1 && got) {
      if (!add_name(scope, key, val))
        return 0;
    } else {
      if (rp(key) && rh(key) == ro()) {
        if (!spec_fields(key, &pattern, &expr))
          return 0;
        if (!got) {
          val = eval_new(expr, scope);
          if (val < 0)
            return 0;
        }
        key = pattern;
      } else if (!got)
        return 0;
      if (!bind_pattern(key, (Args){0, 0, val}, scope, level + 1))
        return 0;
    }
    ps = rd(ps);
  }
  return 0;
}
static V bqprim = -1, comma = -1, comma_at = -1;
static int named(V sym, V *cached, const char *label) {
  if (*cached >= 0)
    return *cached == sym;
  if (spelling(sym, label)) {
    *cached = sym;
    return 1;
  }
  return 0;
}
static int unary(V form, V *v) {
  if (!rp(form))
    return 0;
  V tail = rd(form);
  if (!rp(tail) || rd(tail))
    return 0;
  *v = rh(tail);
  return 1;
}
static int splice(V v) { return rp(v) && named(rh(v), &comma_at, "comma-at"); }
static V quasiquote(V form, Env *env, int nesting, int level) {
  if (!rp(form))
    return form;
  if (level > 64 || !budget())
    return ABORT;
  V op = rh(form), tail = rd(form), inner = 0, one = 0;
  if (op == sy(BQUOTE)) {
    if (!unary(form, &inner))
      return ABORT;
    V v = quasiquote(inner, env, nesting + 1, level + 1);
    return v < 0 ? v : l2(op, v);
  }
  int unquote = named(op, &comma, "comma");
  if (unquote || named(op, &comma_at, "comma-at")) {
    if (!unary(form, &inner))
      return ABORT;
    if (!nesting)
      return unquote ? eval_new(inner, env) : ABORT;
    if (nesting == 1 && splice(inner)) {
      if (!unary(inner, &one))
        return ABORT;
      V v = eval_new(one, env);
      return v < 0 ? v : cons(op, v);
    }
    V v = quasiquote(inner, env, nesting - 1, level + 1);
    return v < 0 ? v : l2(op, v);
  }
  int front = !nesting && splice(op);
  V h, t;
  if (front) {
    if (!unary(op, &inner))
      return ABORT;
    h = eval_new(inner, env);
  } else
    h = quasiquote(op, env, nesting, level + 1);
  if (h < 0)
    return h;
  if (!nesting && splice(tail)) {
    if (!unary(tail, &inner))
      return ABORT;
    t = eval_new(inner, env);
    if (t < 0)
      return t;
    if (!rp(t) || rd(t))
      return ABORT;
    t = rh(t);
  } else
    t = quasiquote(tail, env, nesting, level + 1);
  if (t < 0)
    return t;
  if (!front)
    return cons(h, t);
  V prefix[64];
  int n = 0;
  while (rp(h) && n < 64) {
    prefix[n++] = rh(h);
    h = rd(h);
  }
  if (h)
    return ABORT;
  while (n)
    t = cons(prefix[--n], t);
  return t;
}
static Gen compiled_work;
#include "compiled-values.h"
#include "composed-calls.h"
static int actual_apply(V fn, Args args, Env *env) {
  if (broken)
    return ABORT;
  if (depth >= 72 || !budget())
    return pause_call(fn, args, env);
  Callable *selected = describe(fn);
  V kind = selected->kind, prim = selected->prim;
  if (fn == rapplysym() || prim == rapplysym()) {
    Args rest = args;
    V inner, next, prefix[16];
    int n = 0;
    if (take(&rest, &inner) != 1)
      goto slow;
    int got = take(&rest, &next);
    if (got < 0)
      goto slow;
    if (!got)
      next = 0;
    while (rest.count || rest.tail) {
      if (n >= 16)
        goto slow;
      prefix[n++] = next;
      if (take(&rest, &next) != 1)
        goto slow;
    }
    depth++;
    int v = apply(inner, (Args){prefix, n, next}, env);
    depth--;
    return v;
  }
  if (prim >= 0) {
    Args rest = args;
    V a = 0, b = 0;
    int first = take(&rest, &a), second = take(&rest, &b);
    if (first < 0 || second < 0 || rest.count || rest.tail)
      goto slow;
    if (prim == sy(ID))
      return a == b;
    if (prim == sy(JOIN))
      return cons(a, b);
    if (second)
      goto slow;
    if (prim == sy(TYPE))
      return rtype(a);
    if (prim == sy(CAR) || prim == sy(CDR)) {
      if (!a)
        return 0;
      if (!rp(a))
        goto slow;
      return prim == sy(CAR) ? rh(a) : rd(a);
    }
    if (first == 1 && !second && named(prim, &bqprim, "mx-bquote")) {
      int saved = frame_count;
      depth++;
      effect_fence++;
      V v = quasiquote(a, env, 0, 0);
      effect_fence--;
      depth--;
      if (v >= 0)
        return l2(sy(QUOTE), v);
      frame_count = saved;
    }
    goto slow;
  }
  if (kind == sy(CLO)) {
    V v;
    if (nl_live(fn, args, &v))
      return v;
    if (ge_try(fn, args, env, &v))
      return v;
    Entry *e = entry(fn);
    int which = e->which;
    int native = which && eligible[which] && prefer_native[which];
    if (!native && fast_candidate(fn)) {
      lk_failed = lk_work = lk_used = 0;
      V argv = lk_args(args), local = lk_scope(env);
      V result = lk_bf_2dfast(fn, argv, local, context, 0, queue);
      if (!broken && !lk_failed && lk_pair(result) && lk_head(result) == 0 &&
          lk_head(lk_tail(result)) == context &&
          lk_head(lk_tail(lk_tail(result))) == sy(RET)) {
        rmetric(7, 1);
        return lk_export(lk_tail(lk_tail(lk_tail(result))));
      }
      goto slow;
    }
    if (!which || !eligible[which])
      goto slow;
    V ps = e->params, body = e->body;
    Env scope;
    scope.captured = e->captured;
    scope.materialized = -1;
    scope.count = 0;
    int previous_frames = frame_count;
    effect_fence++;
    int bound = bind_pattern(ps, args, &scope, 0);
    effect_fence--;
    if (!bound) {
      frame_count = previous_frames;
      goto slow;
    }
    depth++;
    callcount++;
    int value = compiled(which, body, &scope);
    depth--;
    return value;
  }
slow:
  return pause_call(fn, args, env);
}
static V continuation_at[97];
static void publish_stages(void);
static V materialize(V k) {
  /* Reserve space for all frames before publishing the continuation. The
   * enclosing region can still restore its random state and cache cells. */
  available = rroom() + FRAMES * 18 + 48;
  continuation_at[frame_count] = k;
  for (int i = frame_count - 1; i >= 0; i--) {
    Frame f = suspended[i];
    V c;
    if (f.kind == K_IF)
      c = l4(f.forms, f.env, f.ctx, k);
    else if (f.kind == K_MAC)
      c = l5(f.fn, f.forms, f.env, f.ctx, k);
    else if (f.kind == K_OP)
      c = l7(0, f.fn, f.forms, f.env, f.ctx, k, queue);
    else
      c = l7(f.fn, f.forms, f.env, f.ctx, f.previous, k, 1);
    V cb = rclosure(sy(f.kind), c);
    k = cons(cons(sy(THEN), cb), k);
    continuation_at[i] = k;
  }
  return k;
}

/* Completed calls can survive unrelated writes and random draws. A record is
 * valid only for this runtime world and the same global definitions and macro
 * templates. Any write or external effect while recording cancels that call.
 * The key preserves every shared edge in the argument graph. */
extern Gen rdata(void);
#define CALL_CACHE_SLOTS 4096
#define RESULT_LIMIT 80
#define ARGUMENT_LIMIT 112
#define PENDING_LIMIT 256
typedef struct {
  V p;
  Gen when;
} PairBirth;
typedef struct {
  V a, d;
} GraphPair;
typedef struct {
  V fn, world, origin, templ, root;
  unsigned hash;
  int n, prefix;
  GraphPair data[ARGUMENT_LIMIT];
} CallKey;
typedef struct {
  CallKey key;
  Gen epoch;
  V out;
  int n, cost;
  GraphPair g[RESULT_LIMIT];
} CachedCall;
typedef struct {
  CallKey key;
  V in[ARGUMENT_LIMIT], k;
  unsigned slot;
  Gen start, epoch, work_start;
} PendingCall;
static CachedCall cached_calls[CALL_CACHE_SLOTS];
static PendingCall pending[PENDING_LIMIT];
static PairBirth pair_births[65536];
static Gen allocated, events = 1, stack_epoch;
static int pending_n;
static CallKey probe;
static V initial[ARGUMENT_LIMIT];
static int key_overflow;
static Gen record_epoch(void) { return rworldgen() + watched_writes; }
static unsigned birth_slot(V x) {
  return (((unsigned)x >> 3) * 2654435761u) >> 16;
}
void note_new(V x) { pair_births[birth_slot(x)] = (PairBirth){x, ++allocated}; }
void note_effect(void) {
  events++;
  pending_n = 0;
}
static Gen observed_epoch(void) { return events + rdata() + effect_clock; }
static unsigned keymix(unsigned h, V x) {
  return (h ^ (unsigned)x) * 16777619u;
}
static V key_value(V x) {
  if (!x || (x & 7) || is_global(x))
    return x;
  if (!rp(x)) {
    key_overflow = 1;
    return 0;
  }
  for (int i = 0; i < probe.n; i++)
    if (initial[i] == x)
      return ~i;
  if (probe.n == ARGUMENT_LIMIT) {
    key_overflow = 1;
    return 0;
  }
  int n = probe.n++;
  initial[n] = x;
  V a = key_value(rh(x));
  if (key_overflow)
    return 0;
  V d = key_value(rd(x));
  probe.data[n] = (GraphPair){a, d};
  return ~n;
}
static void copy_key(CallKey *to, CallKey *from) {
  to->prefix = from->prefix;
  to->fn = from->fn;
  to->world = from->world;
  to->origin = from->origin;
  to->templ = from->templ;
  to->n = from->n;
  to->root = from->root;
  to->hash = from->hash;
  for (int i = 0; i < from->n; i++)
    to->data[i] = from->data[i];
}
static int same_key(CallKey *a, CallKey *b) {
  if (a->prefix != b->prefix || a->hash != b->hash || a->fn != b->fn ||
      a->world != b->world || a->origin != b->origin || a->templ != b->templ ||
      a->n != b->n || a->root != b->root)
    return 0;
  for (int i = 0; i < a->n; i++)
    if (a->data[i].a != b->data[i].a || a->data[i].d != b->data[i].d)
      return 0;
  return 1;
}
/* Record references to this call's inputs by index. Copy only cells with a
 * confirmed allocation after the call started. Missing birth information,
 * oversized results, and cyclic results decline replay. */
static V capture_graph(CachedCall *c, V x, PendingCall *p, V *seen, int dep,
                       int *ok) {
  if (!x || (x & 7) || is_global(x))
    return x;
  for (int i = 0; i < p->key.n; i++)
    if (p->in[i] == x)
      return ~(RESULT_LIMIT + i);
  PairBirth b = pair_births[birth_slot(x)];
  if (b.when <= p->start || b.p != x || dep >= RESULT_LIMIT) {
    *ok = 0;
    return 0;
  }
  for (int i = 0; i < c->n; i++)
    if (seen[i] == x)
      return ~i;
  V a = capture_graph(c, rh(x), p, seen, dep + 1, ok);
  if (!*ok)
    return 0;
  V v = capture_graph(c, rd(x), p, seen, dep + 1, ok);
  if (!*ok || c->n == RESULT_LIMIT) {
    *ok = 0;
    return 0;
  }
  int i = c->n++;
  seen[i] = x;
  c->g[i] = (GraphPair){a, v};
  return ~i;
}
static V restore_input(int index) {
  if (initial[index])
    return initial[index];
  V a = probe.data[index].a, d = probe.data[index].d;
  initial[index] =
      cons(a >= 0 ? a : restore_input(~a), d >= 0 ? d : restore_input(~d));
  return initial[index];
}
static V restore_part(V p, V *made) {
  if (p >= 0)
    return p;
  int i = ~p;
  return i < RESULT_LIMIT ? made[i] : restore_input(i - RESULT_LIMIT);
}
static V replay_graph(CachedCall *c) {
  if (c->out >= 0)
    return c->out;
  V made[RESULT_LIMIT];
  for (int i = 0; i < c->n; i++)
    made[i] =
        cons(restore_part(c->g[i].a, made), restore_part(c->g[i].d, made));
  return restore_part(c->out, made);
}
typedef struct {
  V fn;
  Gen world;
  unsigned seen, hot;
} Heat;
static Heat heatmap[4096];
static PendingCall inner[88], stages[160];
static int native_depth, staged, external_start;
static Heat *heat(V fn) {
  Heat *e = &heatmap[birth_slot(fn) & 4095];
  if (e->fn != fn || e->world != world_version)
    *e = (Heat){fn, world_version, 0, 0};
  return e;
}
static V make_args(Args args) {
  int first = probe.n;
  for (int i = 0; i < args.count; i++) {
    if (probe.n == ARGUMENT_LIMIT) {
      key_overflow = 1;
      return 0;
    }
    initial[probe.n++] = 0;
  }
  for (int i = 0; i < args.count; i++) {
    probe.data[first + i].a = key_value(args.prefix[i]);
    if (key_overflow)
      return 0;
    probe.data[first + i].d = ~(first + i + 1);
  }
  V tail = key_value(args.tail);
  if (!args.count)
    return tail;
  probe.data[first + args.count - 1].d = tail;
  return ~first;
}
static V check_call(V fn, Args args, V ctx, PendingCall *p, int force) {
  p->key.fn = 0;
  if (!rp(fn) || at(fn, 1) != sy(CLO))
    return -1;
  if (!protect_ok || protect_epoch != world_version || protect_globe != globe) {
    if (!ensure_protection(ctx))
      return -1;
  }
  if (!is_global(fn))
    return -1;
  V template = at(ctx, 4);
  if (template && !(template & 7) && !is_global(template))
    return -1;
  if (available < FRAMES * 18 + 48 + RESULT_LIMIT + ARGUMENT_LIMIT + 5)
    return -1;
  Heat *heatmap_entry = heat(fn);
  unsigned count = ++heatmap_entry->seen;
  if (!heatmap_entry->hot && !force && count > 4 && (count & 31))
    return -1;
  Gen epoch = observed_epoch();
  p->key.fn = fn;
  p->key.n = -1;
  p->key.world = rh(ctx);
  p->key.origin = at(ctx, 3);
  p->key.templ = at(ctx, 4);
  p->epoch = epoch;
  p->start = allocated;
  p->work_start = compiled_work;
  if (!heatmap_entry->hot && !force)
    return -1;
  probe.n = key_overflow = 0;
  probe.fn = fn;
  probe.world = rh(ctx);
  probe.origin = at(ctx, 3);
  probe.templ = at(ctx, 4);
  probe.prefix = args.count;
  probe.root = make_args(args);
  if (key_overflow)
    return -1;
  unsigned h = keymix(
      keymix(keymix(keymix(keymix(2166136261u, fn), probe.world), probe.templ),
             probe.prefix),
      probe.root);
  for (int i = 0; i < probe.n; i++)
    h = keymix(keymix(h, probe.data[i].a), probe.data[i].d);
  probe.hash = h;
  unsigned slot = (h ^ (h >> 16)) & (CALL_CACHE_SLOTS - 1);
  CachedCall *c = &cached_calls[slot];
  if (c->epoch == record_epoch() && same_key(&probe, &c->key)) {
    p->key.fn = 0;
    rmetric(8, 1);
    rmetric(10, c->cost);
    return replay_graph(c);
  }
  copy_key(&p->key, &probe);
  for (int i = 0; i < probe.n; i++)
    p->in[i] = initial[i];
  p->slot = slot;
  return -1;
}
static void finish_call(PendingCall *p, V result, V ctx) {
  if (!p->key.fn || result < 0 || p->epoch != observed_epoch())
    return;
  Gen pairs = allocated - p->start;
  Gen cost = pairs + (compiled_work - p->work_start) / 2;
  if (cost < 96 || cost > 0x3fffffff || !protect_ok ||
      p->key.world != rh(ctx) || p->key.origin != at(ctx, 3) ||
      p->key.templ != at(ctx, 4))
    return;
  if (cost >= 160)
    heat(p->key.fn)->hot = 1;
  if (p->key.n < 0)
    return;
  CachedCall *c = &cached_calls[p->slot];
  c->epoch = 0;
  c->n = 0;
  V seen[RESULT_LIMIT];
  int ok = 1;
  c->out = capture_graph(c, result, p, seen, 0, &ok);
  if (ok) {
    copy_key(&c->key, &p->key);
    c->epoch = record_epoch();
    c->cost = (int)pairs;
    rmetric(9, 1);
  }
}
static void copy_work(PendingCall *to, PendingCall *from) {
  copy_key(&to->key, &from->key);
  for (int i = 0; i < from->key.n; i++)
    to->in[i] = from->in[i];
  to->slot = from->slot;
  to->k = from->k;
  to->start = from->start;
  to->work_start = from->work_start;
  to->epoch = from->epoch;
}
static V whole_call(V fn, V args, V ctx, V k) {
  Gen epoch = observed_epoch();
  if (stack_epoch != epoch) {
    stack_epoch = epoch;
    pending_n = 0;
  }
  if (pending_n >= PENDING_LIMIT)
    return -1;
  PendingCall *p = &pending[pending_n];
  V v = check_call(fn, (Args){0, 0, args}, ctx, p, 1);
  if (p->key.fn) {
    p->k = k;
    pending_n++;
    rmetric(11, 1);
  }
  return v;
}
/* A native call returning PAUSE has not returned to Bel yet. Match it to the
 * real continuation rebuilt by materialize, and wait for its return task. */
static void publish_stages(void) {
  Gen epoch = observed_epoch();
  if (stack_epoch != epoch) {
    pending_n = 0;
    stack_epoch = epoch;
  }
  for (int i = staged - 1; i >= 0 && pending_n < PENDING_LIMIT; i--) {
    PendingCall *from = &stages[i];
    if (from->epoch != epoch)
      continue;
    PendingCall *to = &pending[pending_n++];
    copy_work(to, from);
    to->k = continuation_at[from->k];
  }
  staged = 0;
}
void on_task(V task, V q) {
  if (!pending_n)
    return;
  Gen epoch = observed_epoch();
  if (stack_epoch != epoch || !rp(task) || !rp(q) || rh(q) || rd(q)) {
    pending_n = 0;
    return;
  }
  if (at(task, 2) != sy(RET))
    return;
  V k = rh(task), ctx = at(task, 1), value = rd(rd(rd(task)));
  while (pending_n) {
    PendingCall *p = &pending[pending_n - 1];
    if (p->k != k)
      return;
    pending_n--;
    finish_call(p, value, ctx);
  }
}
static int apply(V fn, Args args, Env *env) {
  int external = external_start;
  external_start = 0;
  V immediate;
  if (!external && cc_live(fn, args, &immediate))
    return immediate;
  if (dynamic_bindings || external || native_depth >= 88 || !rp(fn) ||
      tag(fn) != sy(CLO))
    return actual_apply(fn, args, env);
  PendingCall *p = &inner[native_depth++];
  int initial_frames = frame_count;
  V v = check_call(fn, args, context, p, 0);
  if (v < 0) {
    v = actual_apply(fn, args, env);
    if (p->key.fn && !broken) {
      if (v >= 0)
        finish_call(p, v, context);
      else if (v == PAUSE && staged < 160 &&
               !(frame_count == initial_frames && pendingop == sy(CALL) &&
                 pendinga == fn)) {
        PendingCall *target = &stages[staged++];
        copy_work(target, p);
        target->k = frame_count;
      }
    }
  }
  native_depth--;
  return v;
}
static V run_region(int evaluating, V a, V b, V env, V ctx, V k, V q) {
  if (!rp(q) || rh(q) || rd(q) || !rhook(ctx))
    return -1;
  V bindings = at(ctx, 2);
  if (bindings < 0)
    return -1;
  if (bindings && bindings == deferred_bindings &&
      deferred_world == rworldgen())
    return -1;
  read_dynamic = 0;
  read_dynamic_bindings(bindings);
  if (dynamic_bindings)
    rmetric(21, 1);
  context = ctx;
  queue = q;
  rcontext(ctx);
  marker = rmarker(ctx);
  if (marker == -1)
    return -1;
  if (shape_marker != marker) {
    for (int i = 0; i < 8192; i++)
      shapes[i].gen = 0;
    shape_marker = marker;
  }
  available = rroom();
  if (available < FRAMES * 18 + 128 || !rp(rh(ctx)))
    return -1;
  globe = rd(rh(ctx));
  world_version = rworldgen();
  if (watch_world != world_version) {
    watch_world = world_version;
    for (int i = 0; i < 16384; i++)
      watched[i] = 0;
  }
  version = world_version + mutations;
  ticks = depth = frame_count = broken = callcount = 0;
  ref_prepare(ctx);
  rmetric(ENTERS, 1);
  Env outer;
  outer.captured = env;
  outer.materialized = env;
  outer.count = 0;
  int result;
  native_depth = staged = 0;
  external_start = !evaluating;
  if (!evaluating && !dynamic_bindings) {
    // A completed pure call already has its result. The cache is useful for
    // closures that still need a general evaluator or continuation.
    V immediate;
    if (cc_live(a, (Args){0, 0, b}, &immediate)) {
      rmetric(RETURNS, 1);
      return cons(k, cons(ctx, cons(sy(RET), immediate)));
    }
    int reused = whole_call(a, b, ctx, k);
    if (reused >= 0 && !broken)
      return cons(k, cons(ctx, cons(sy(RET), reused)));
  }
  if (evaluating) {
    int which = shape(a, 0);
    if (which <= 1)
      return -1;
    result = compiled(which, a, &outer);
  } else
    result = apply(a, (Args){0, 0, b}, &outer);
  if (broken || result == ABORT)
    return -1;
  if (result == PAUSE && !frame_count && pendctx == ctx && pendenv == env &&
      pendinga == a &&
      ((evaluating && pendingop == sy(EVAL)) ||
       (!evaluating && pendingop == sy(CALL) && pendingb == b)))
    return -1;
  rmetric(CALLS, callcount);
  if (result == PAUSE) {
    if (read_dynamic) {
      deferred_bindings = dynamic_bindings;
      deferred_world = world_version;
      return -1;
    }
    if (rroom() < 16 * frame_count + 16)
      return -1;
    rmetric(EDGES, 1);
    rmetric(RESUMES, frame_count);
    k = materialize(k);
    publish_stages();
    V payload = pendingop == sy(EVAL) ? cons(pendinga, pendenv)
                                      : cons(pendinga, cons(pendingb, pendenv));
    return cons(k, cons(pendctx, cons(pendingop, payload)));
  }
  rmetric(RETURNS, 1);
  if (dynamic_bindings)
    rmetric(22, 1);
  return cons(k, cons(ctx, cons(sy(RET), result)));
}

V region_run(int evaluating, V a, V b, V env, V ctx, V k, V q) {
  region_caches = (CacheSnapshot){0};
  region_drew = region_draws = region_writes = 0;
  V result = run_region(evaluating, a, b, env, ctx, k, q);
  if (result < 0) {
    restore_caches(&region_caches);
    if (region_drew)
      rrestore(region_random_state);
    if (region_draws)
      rmetric(32, region_draws);
  } else if (region_writes)
    rmetric(34, region_writes);
  return result;
}
