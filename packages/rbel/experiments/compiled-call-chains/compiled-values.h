/* Temporaries retain pointer identity until a successful call exports its
 * result. A discarded call restores random state and symbol-cache cells. */
/* Negative values index the private pair arena. Nonnegative values are real Bel
 * handles. A miss discards the arena before any guest operation can observe it.
 */
static V ge_template;
static int ge_proved, ge_compiled_count, ge_reused_count;
static V ge_native(int, V, V);
static V ge_form(V, V);
static int ge_steps, ge_level, ge_calls;
enum { GE_INITIAL_WORK = 12000, GE_INITIAL_DEPTH = 96, GE_ROOMY_DEPTH = 256 };
static int ge_step_limit = GE_INITIAL_WORK, ge_step_ceiling = GE_INITIAL_WORK;
static int ge_depth_limit = GE_INITIAL_DEPTH, ge_peak_depth;
extern char __stack_low;

static void ge_allowance(int roomy) {
  written_count = 0;
  ge_step_limit = GE_INITIAL_WORK;
  ge_step_ceiling = roomy ? available / 3 : GE_INITIAL_WORK;
  ge_depth_limit = roomy ? GE_ROOMY_DEPTH : GE_INITIAL_DEPTH;
}
static V ge_eval(V form, V env);
static V ge_apply(V fn, V args, V env);
static int ge_tick(void) {
  if (lk_failed)
    return 0;
  if (++ge_steps > ge_step_limit) {
    lk_missing();
    return 0;
  }
  return 1;
}
static int ge_sym(V v) { return v >= 0 && (v & 7) == 1; }
static V ge_at(V xs, int i) {
  while (i-- && !lk_failed)
    xs = lk_tail(xs);
  return lk_head(xs);
}
static int ge_length(V xs, int count) {
  for (int i = 0; i < count; i++) {
    if (!lk_pair(xs))
      return 0;
    xs = lk_tail(xs);
  }
  return !xs;
}
static V ge_l2(V x, V y) { return lk_cons(x, lk_cons(y, 0)); }
static int ge_tag(V x, V tag) {
  if (x >= 0)
    return (x && !(x & 7) && describe(x)->kind == tag);
  V tail = lk_pairs[~x].d;
  return lk_pairs[~x].a == sy(LIT) && lk_pair(tail) && lk_head(tail) == tag;
}
static V ge_row(V key, V rows) {
  for (int i = 0; rows; i++) {
    if (i >= 512 || !lk_pair(rows))
      return lk_missing();
    V c = lk_head(rows);
    if (!lk_pair(c))
      return lk_missing();
    if (lk_head(c) == key)
      return c;
    rows = lk_tail(rows);
  }
  return 0;
}
static V ge_binding(V key, V env, int op) {
  if (private_dynamic) {
    V row = ge_row(key, private_dynamic);
    if (row || lk_failed)
      return row;
  }
  if (dynamic_bindings) {
    V binding = dynamic_cell(key);
    if (binding)
      return binding < 0 ? lk_missing() : binding;
  }
  unsigned mask = env < 0 ? lk_pairs[~env].scope_mask : 0u;
  V r = mask && !(mask & lk_name_bit(key)) ? 0 : ge_row(key, env);
  if (r || lk_failed)
    return r;
  if (op && key == sy(BQUOTE) && ge_template)
    return ge_template;
  if (key < 0)
    return 0;
  V row = lookup_cell(key, 0);
  return row < 0 ? lk_missing() : row;
}
static int ge_variable(V v) {
  return ge_sym(v) || (lk_pair(v) && lk_head(v) == marker);
}
static V ge_value(V key, V env) {
  if (!key || key == 1 || key == ro() || key == rapplysym())
    return key;
  V r = ge_binding(key, env, 0);
  if (r)
    return lk_tail(r);
  if (key == symbols[N_SCOPE])
    return env;
  if (key == symbols[N_GLOBE])
    return globe;
  return lk_missing();
}
static V ge_prepend(V prefix, V tail) {
  V v[128];
  int n = 0;
  for (; prefix; prefix = lk_tail(prefix)) {
    if (n >= 128 || !lk_pair(prefix))
      return lk_missing();
    v[n++] = lk_head(prefix);
  }
  while (n)
    tail = lk_cons(v[--n], tail);
  return tail;
}
static V ge_quote_args(V args) {
  V vals[32];
  int n = 0;
  for (; args; args = lk_tail(args)) {
    if (n >= 32 || !lk_pair(args))
      return lk_missing();
    vals[n++] = ge_l2(sy(QUOTE), lk_head(args));
  }
  V out = 0;
  while (n)
    out = lk_cons(vals[--n], out);
  return out;
}
static V ge_quasi(V p, V env, int level, int nest) {
  if (!ge_tick() || !lk_pair(p))
    return p;
  if (level >= 72)
    return lk_missing();
  V head = lk_head(p), tail = lk_tail(p);
  int unquote = ge_sym(head) && named(head, &comma, "comma"),
      multi = ge_sym(head) && named(head, &comma_at, "comma-at");
  if (head == sy(BQUOTE) || unquote || multi) {
    if (!ge_length(tail, 1))
      return lk_missing();
    V arg = lk_head(tail);
    if (head == sy(BQUOTE))
      return ge_l2(head, ge_quasi(arg, env, level + 1, nest + 1));
    if (nest) {
      if (nest == 1 && lk_pair(arg) && ge_sym(lk_head(arg)) &&
          named(lk_head(arg), &comma_at, "comma-at"))
        return lk_missing();
      return ge_l2(head, ge_quasi(arg, env, level + 1, nest - 1));
    }
    return unquote ? ge_eval(arg, env) : lk_missing();
  }
  int splice = !nest && lk_pair(head) && ge_sym(lk_head(head)) &&
               named(lk_head(head), &comma_at, "comma-at");
  V h;
  if (splice) {
    if (!ge_length(lk_tail(head), 1))
      return lk_missing();
    h = ge_eval(ge_at(head, 1), env);
  } else
    h = ge_quasi(head, env, level + 1, nest);
  if (lk_failed)
    return 0;
  V t;
  if (!nest && lk_pair(tail) && ge_sym(lk_head(tail)) &&
      named(lk_head(tail), &comma_at, "comma-at")) {
    if (!ge_length(lk_tail(tail), 1))
      return lk_missing();
    V vals = ge_eval(ge_at(tail, 1), env);
    if (!ge_length(vals, 1))
      return lk_missing();
    t = lk_head(vals);
  } else
    t = ge_quasi(tail, env, level + 1, nest);
  return splice ? ge_prepend(h, t) : lk_cons(h, t);
}
static int ge_bind(V ps, V vals, V *env, int level) {
  if (level > 24) {
    lk_missing();
    return 0;
  }
  for (int i = 0; i < 36 && ge_tick(); i++) {
    if (!ps)
      return !vals;
    if (ge_variable(ps)) {
      if (ps == 1 || ps == ro() || ps == rapplysym())
        return 0;
      *env = lk_extend(ps, vals, *env);
      return !lk_failed;
    }
    if (!lk_pair(ps))
      return 0;
    V key = lk_head(ps);
    if (key == 1) {
      if (!ge_length(ps, 3) || !ge_at(ps, 2))
        return 0;
      V pred = ge_eval(ge_at(ps, 2), *env);
      if (lk_failed || !ge_tag(pred, sy(CLO)) && !ge_tag(pred, sy(PRIM)))
        return 0;
      if (!ge_apply(pred, lk_cons(vals, 0), *env) || lk_failed)
        return 0;
      ps = ge_at(ps, 1);
      continue;
    }
    if (key == ro() || key == sy(LIT))
      return 0;
    int got = lk_pair(vals);
    V v = got ? lk_head(vals) : 0;
    if (got)
      vals = lk_tail(vals);
    else if (vals)
      return 0;
    if (lk_pair(key) && lk_head(key) == ro()) {
      if (!ge_length(key, 2) && !ge_length(key, 3))
        return 0;
      if (!got)
        v = ge_eval(ge_at(key, 2), *env);
      key = ge_at(key, 1);
    } else if (!got)
      return 0;
    if (!ge_bind(key, v, env, level + 1))
      return 0;
    ps = lk_tail(ps);
  }
  return 0;
}
/* Macro recipes hold real syntax and capture fresh private pairs in child-first
 * order. The heap generation covers changes made through aliases and
 * collection. */
typedef struct {
  V head, tail;
} ExpansionEdge;
#define EXP_N 160
typedef struct {
  Gen epoch;
  V macro, forms, origin, templ, world, root;
  Gen signature;
  int count;
  ExpansionEdge graph[EXP_N];
} Expansion;
static Expansion ge_expansions[1024];
static V ge_capture(Expansion *e, V object, int first, V *seen, int *ok,
                    int depth) {
  if (object >= 0)
    return object;
  if (~object < first || depth >= EXP_N) {
    *ok = 0;
    return 0;
  }
  for (int i = 0; i < e->count; i++)
    if (seen[i] == object)
      return ~i;
  V a = ge_capture(e, lk_head(object), first, seen, ok, depth + 1);
  if (!*ok)
    return 0;
  V b = ge_capture(e, lk_tail(object), first, seen, ok, depth + 1);
  if (!*ok || e->count >= EXP_N) {
    *ok = 0;
    return 0;
  }
  int i = e->count++;
  e->graph[i] = (ExpansionEdge){a, b};
  seen[i] = object;
  return ~i;
}
static V ge_recipe(Expansion *e) {
  V copy[EXP_N];
  for (int i = 0; i < e->count; i++) {
    ExpansionEdge n = e->graph[i];
    copy[i] = lk_cons(n.head >= 0 ? n.head : copy[~n.head],
                      n.tail >= 0 ? n.tail : copy[~n.tail]);
  }
  return e->root >= 0 ? e->root : copy[~e->root];
}
extern Gen rdata(void);
#include "quasiquote.h"
static V ge_expand(V mac, V forms, V env) {
  V built;
  if (bq_fast(mac, forms, env, &built))
    return built;
  V old = ge_template, origin = at(context, 3), proc = ge_at(mac, 2);
  Expansion *e = 0;
  Gen epoch = rdata(), effects = effect_clock;
  if (!private_dynamic && dynamic_id && mac >= 0 && forms >= 0 && old >= 0 &&
      ge_tag(proc, sy(CLO))) {
    unsigned h = (((unsigned)mac >> 3) * 1789u + ((unsigned)forms >> 3) * 71u +
                  ((unsigned)old >> 3));
    e = &ge_expansions[(h ^ (h >> 12)) & 1023];
    if (e->signature == dynamic_id && e->epoch == epoch && e->macro == mac &&
        e->forms == forms && e->world == globe && e->origin == origin &&
        e->templ == old) {
      rmetric(17, 1);
      return ge_recipe(e);
    }
  }
  V row = ge_row(mac, rh(origin));
  if (lk_failed)
    return 0;
  if (row)
    ge_template = lk_tail(row);
  int first = lk_used;
  V data = ge_apply(proc, forms, env);
  ge_template = old;
  if (e && !lk_failed && effects == effect_clock) {
    V seen[EXP_N];
    int ok = 1;
    e->count = 0;
    e->epoch = 0;
    e->root = ge_capture(e, data, first, seen, &ok, 0);
    if (ok) {
      e->signature = dynamic_id;
      e->macro = mac;
      e->forms = forms;
      e->world = globe;
      e->origin = origin;
      e->templ = old;
      e->epoch = epoch;
      rmetric(18, 1);
    }
  }
  return data;
}
#include "bindings.h"
static V ge_macro(V fn, V forms, V env) {
  V result;
  if (bx_macro(fn, forms, env, &result)) {
    rmetric(36, 1);
    return result;
  }
  if (ge_proved) {
    if (fn == macro_values[N_FN] && ge_length(forms, 2)) {
      V list = ge_binding(symbols[N_LIST], env, 0);
      if (list && lk_tail(list) == macro_values[N_LIST]) {
        V cell = ge_binding(symbols[N_SCOPE], env, 0),
          scope = cell ? lk_tail(cell) : env;
        return lk_cons(
            sy(LIT), lk_cons(sy(CLO), lk_cons(scope, ge_l2(lk_head(forms),
                                                           ge_at(forms, 1)))));
      }
    } else if (fn == macro_values[N_LET] && lk_pair(forms) &&
               lk_pair(lk_tail(forms))) {
      V body = ge_prepend(lk_tail(lk_tail(forms)), 0);
      V lam = lk_cons(symbols[N_FN], lk_cons(lk_cons(lk_head(forms), 0), body));
      return ge_eval(ge_l2(lam, ge_at(forms, 1)), env);
    } else if (fn == macro_values[N_OR]) {
      if (!forms)
        return 0;
      if (!lk_pair(forms))
        return lk_missing();
      V temp = lk_cons(marker, 0), rest = ge_prepend(lk_tail(forms), 0);
      V branch = lk_cons(
          sy(IF), lk_cons(temp, ge_l2(temp, lk_cons(symbols[N_OR], rest))));
      return ge_eval(
          lk_cons(symbols[N_LET], lk_cons(temp, ge_l2(lk_head(forms), branch))),
          env);
    } else if (fn == macro_values[N_AND]) {
      if (!forms)
        return 1;
      V vals[64];
      int n = 0;
      while (forms) {
        if (!lk_pair(forms) || n >= 64)
          return lk_missing();
        vals[n++] = lk_head(forms);
        forms = lk_tail(forms);
      }
      V out = vals[--n];
      while (n)
        out = lk_cons(sy(IF), ge_l2(vals[--n], out));
      return ge_eval(out, env);
    }
  }
  V expansion = ge_expand(fn, forms, env);
  return lk_failed ? 0 : ge_eval(expansion, env);
}

/* Operand evaluation has finished before the selected primitive is
 * inspected. Values go directly from the caller's Wasm locals to it. */
static int ge_small_primitive(V fn, int count, V a, V b, V *out) {
  V name;
  if (fn >= 0) {
    if (!fn || (fn & 7))
      return 0;
    name = describe(fn)->prim;
  } else {
    if (!ge_tag(fn, sy(PRIM)))
      return 0;
    name = ge_at(fn, 2);
  }
  if (count <= 2 && name == sy(ID))
    *out = (a == b);
  else if (count <= 2 && name == sy(JOIN))
    *out = lk_cons(a, b);
  else if (count <= 1 && name == sy(CAR))
    *out = lk_head(a);
  else if (count <= 1 && name == sy(CDR))
    *out = lk_tail(a);
  else if (count <= 1 && name == sy(TYPE))
    *out = lk_type(a);
  else
    return 0;
  ge_tick();
  ge_calls++;
  return 1;
}
#include "numeric-loop.h"
static V ge_exec(V fn, V args, V env) {
  if (fn == rapplysym() ||
      ge_tag(fn, sy(PRIM)) && ge_at(fn, 2) == rapplysym()) {
    if (!lk_pair(args))
      return lk_missing();
    V f = lk_head(args), rest = lk_tail(args), prefix[32], tail = 0;
    int n = 0;
    while (rest) {
      if (!lk_pair(rest) || n >= 32)
        return lk_missing();
      tail = lk_head(rest);
      rest = lk_tail(rest);
      if (rest)
        prefix[n++] = tail;
    }
    while (n)
      tail = lk_cons(prefix[--n], tail);
    return ge_apply(f, tail, env);
  }
  if (ge_tag(fn, sy(PRIM))) {
    V name = ge_at(fn, 2), a = lk_head(args), rest = lk_tail(args),
      b = lk_head(rest);
    if (lk_failed)
      return 0;
    if (name == sy(ID) || name == sy(JOIN)) {
      if (lk_tail(rest))
        return lk_missing();
      return name == sy(ID) ? a == b : lk_cons(a, b);
    }
    if (!effect_fence && ref_state == 1 &&
        (name == ref_symbols[SR_COIN] || name == ref_symbols[SR_XDR] ||
         name == ref_symbols[SR_XAR]) &&
        rnumroom()) {
      if (name == ref_symbols[SR_COIN] && !args && rready()) {
        if (!trial_drew) {
          trial_random_state = rstate();
          trial_drew = 1;
          if (!region_drew) {
            region_random_state = trial_random_state;
            region_drew = 1;
          }
        }
        effect_clock++;
        draws++;
        rmetric(31, 1);
        return rcoin();
      }
      int head_store = name == ref_symbols[SR_XAR];
      if ((head_store || name == ref_symbols[SR_XDR]) && ge_length(args, 2) &&
          a < 0 && ~a >= local_start && !lk_pairs[~a].scope &&
          !(head_store && lk_pairs[~a].binding) &&
          !(lk_pair(b) && lk_head(b) == sy(LIT) && lk_pair(lk_tail(b)) &&
            ge_at(b, 1) == sy(MAC)) &&
          clear_symbol_caches()) {
        effect_clock++;
        private_writes++;
        rmetric(33, 1);
        record_local_write(a);
        if (head_store)
          lk_pairs[~a].a = b;
        else
          lk_pairs[~a].d = b;
        return b;
      }
    }
    if (rest)
      return lk_missing();
    if (name == sy(CAR))
      return lk_head(a);
    if (name == sy(CDR))
      return lk_tail(a);
    if (name == sy(TYPE))
      return lk_type(a);
    if (ge_sym(name) && named(name, &bqprim, "mx-bquote") && ge_length(args, 1))
      return ge_l2(sy(QUOTE), ge_quasi(a, env, 0, 0));
    return lk_missing();
  }
  if (ge_tag(fn, sy(CLO))) {
    V result;
    if (nl_arith(fn, args, &result) || nl_try(fn, args, &result))
      return result;
    if (fn >= 0 && fast_candidate(fn)) {
      int mark = lk_used;
      lk_work = 0;
      V r = lk_bf_2dfast(fn, args, env, context, 0, queue);
      if (!lk_failed && lk_pair(r) && !lk_head(r) && ge_at(r, 1) == context &&
          ge_at(r, 2) == sy(RET))
        return lk_tail(lk_tail(lk_tail(r)));
      lk_failed = 0;
      lk_used = mark;
    }
    V scope, params, body;
    int kind = 0;
    if (fn >= 0) {
      int saved = ticks;
      Entry *callee = entry(fn);
      ticks = saved;
      if (callee->captured < 0 || callee->params < 0 || callee->body < 0)
        return lk_missing();
      scope = callee->captured;
      params = callee->params;
      body = callee->body;
      kind = callee->which;
    } else {
      scope = ge_at(fn, 2);
      params = ge_at(fn, 3);
      body = ge_at(fn, 4);
    }
    if (!ge_bind(params, args, &scope, 0) || lk_failed)
      return lk_missing();
    if (body >= 0) {
      if (fn < 0) {
        int saved = ticks;
        kind = shape(body, 0);
        ticks = saved;
      }
      if (kind > 1) {
        ge_compiled_count++;
        return ge_native(kind, body, scope);
      }
    }
    return ge_eval(body, scope);
  }
  if (ge_tag(fn, sy(MAC))) {
    V form = ge_expand(fn, ge_quote_args(args), env);
    return lk_failed ? 0 : ge_eval(form, env);
  }
  /* The live virtual-function table supplies an ordinary Bel expander. */
  if (symbols[N_VIRTUAL] && lk_pair(fn) && lk_head(fn) == sy(LIT) &&
      lk_pair(lk_tail(fn))) {
    V tag = ge_at(fn, 1);
    if (ge_sym(tag) && spelling(tag, "cont"))
      return lk_missing();
    V table = ge_binding(symbols[N_VIRTUAL], env, 0);
    if (!table || lk_failed)
      return lk_missing();
    V row = ge_row(tag, lk_tail(table));
    if (!row || lk_failed)
      return lk_missing();
    V quoted = ge_quote_args(args);
    if (lk_failed)
      return 0;
    V expansion = ge_apply(lk_tail(row), ge_l2(fn, quoted), env);
    if (lk_failed)
      return 0;
    V value = ge_eval(expansion, env);
    if (!lk_failed)
      rmetric(29, 1);
    return value;
  }
  return lk_missing();
}
/* Call keys number input pairs on first visit, preserving aliases and cycles.
 * Recipes refer to a protected global, the current input, or a fresh output
 * node. A write into the protected global graph invalidates the recipe. */
#define GE_KEYS 80
#define GE_RESULT 72
#define GE_SLOTS 2048
typedef struct {
  V a, d;
} GeEdge;
typedef struct {
  V fn, world, origin, templ, root;
  Gen signature;
  unsigned hash;
  int n;
  GeEdge data[GE_KEYS];
} GeKey;
typedef struct {
  GeKey key;
  V inputs[GE_KEYS];
  unsigned slot;
  int first;
} GeRecord;
typedef struct {
  GeKey key;
  Gen epoch;
  V out;
  int count;
  GeEdge graph[GE_RESULT];
} GeReused;
typedef struct {
  V fn;
  Gen world;
  unsigned hot;
} GeHeat;
static GeReused ge_values[GE_SLOTS];
static GeRecord ge_stack[48];
static GeHeat ge_heat[4096];
static int ge_top;
static unsigned gc_hash(V x) { return ((unsigned)x * 0x9e3779b9u) >> 24; }
static unsigned ge_mix(unsigned h, V v) {
  return (h ^ (unsigned)v) * 16777619u;
}
typedef struct {
  V key;
  unsigned stamp;
  int pos;
} GeIndex;
static GeIndex ge_index[256];
static unsigned ge_stamp;
static V ge_keyval(GeRecord *r, V x, int *ok) {
  if (x >= 0 && (!x || (x & 7) || is_global(x)))
    return x;
  if (!lk_pair(x)) {
    *ok = 0;
    return 0;
  }
  unsigned j = gc_hash(x);
  while (ge_index[j].stamp == ge_stamp) {
    if (ge_index[j].key == x)
      return ~ge_index[j].pos;
    j = (j + 1) & 255;
  }
  if (r->key.n == GE_KEYS) {
    *ok = 0;
    return 0;
  }
  int i = r->key.n++;
  ge_index[j] = (GeIndex){x, ge_stamp, i};
  r->inputs[i] = x;
  V a = ge_keyval(r, lk_head(x), ok);
  if (!*ok)
    return 0;
  V d = ge_keyval(r, lk_tail(x), ok);
  r->key.data[i] = (GeEdge){a, d};
  return ~i;
}
static V ge_saveval(GeReused *r, GeRecord *frame, V value, V *seen, int *ok,
                    int depth) {
  if (value >= 0 && (!value || (value & 7) || is_global(value)))
    return value;
  for (int i = 0; i < frame->key.n; i++)
    if (frame->inputs[i] == value)
      return ~(GE_RESULT + i);
  if (value >= 0 || ~value < frame->first || depth >= GE_RESULT) {
    *ok = 0;
    return 0;
  }
  for (int i = 0; i < r->count; i++)
    if (seen[i] == value)
      return ~i;
  V a = ge_saveval(r, frame, lk_head(value), seen, ok, depth + 1);
  if (!*ok)
    return 0;
  V d = ge_saveval(r, frame, lk_tail(value), seen, ok, depth + 1);
  if (!*ok || r->count == GE_RESULT) {
    *ok = 0;
    return 0;
  }
  int i = r->count++;
  seen[i] = value;
  r->graph[i] = (GeEdge){a, d};
  return ~i;
}
static V ge_valpart(GeRecord *frame, V v, V *made) {
  return v >= 0            ? v
         : ~v >= GE_RESULT ? frame->inputs[~v - GE_RESULT]
                           : made[~v];
}
static V ge_loadval(GeReused *r, GeRecord *frame) {
  if (r->out >= 0)
    return r->out;
  V made[GE_RESULT];
  for (int i = 0; i < r->count; i++)
    made[i] = lk_cons(ge_valpart(frame, r->graph[i].a, made),
                      ge_valpart(frame, r->graph[i].d, made));
  return ge_valpart(frame, r->out, made);
}
static int ge_keyeq(GeKey *k, GeKey *b) {
  if (k->signature != b->signature || k->fn != b->fn || k->hash != b->hash ||
      k->root != b->root || k->world != b->world || k->origin != b->origin ||
      k->templ != b->templ || k->n != b->n)
    return 0;
  for (int i = 0; i < k->n; i++)
    if (k->data[i].a != b->data[i].a || k->data[i].d != b->data[i].d)
      return 0;
  return 1;
}
static void ge_keycopy(GeKey *dst, GeKey *src) {
  dst->signature = src->signature;
  dst->fn = src->fn;
  dst->world = src->world;
  dst->origin = src->origin;
  dst->templ = src->templ;
  dst->root = src->root;
  dst->n = src->n;
  dst->hash = src->hash;
  for (int i = 0; i < src->n; i++)
    dst->data[i] = src->data[i];
}
static int ge_has_protection;
static Gen ge_value_epoch(void) { return rworldgen() + watched_writes; }
static V ge_memoexec(V fn, V args, V env) {
  if (private_dynamic || !dynamic_id || !ge_has_protection || ge_top >= 48 ||
      fn < 0 || !ge_tag(fn, sy(CLO)) || !is_global(fn) ||
      (ge_template && (ge_template < 0 || !is_global(ge_template))))
    return ge_exec(fn, args, env);
  GeHeat *entry = &ge_heat[(hash(fn) >> 16) & 4095];
  if (entry->fn != fn || entry->world != world_version)
    *entry = (GeHeat){fn, world_version, 0};
  int before = ge_steps;
  Gen effects = effect_clock;
  if (!entry->hot) {
    V result = ge_exec(fn, args, env);
    if (!lk_failed && ge_steps - before >= 64) {
      entry->fn = fn;
      entry->world = world_version;
      entry->hot = 1;
    }
    return result;
  }
  GeRecord *f = &ge_stack[ge_top++];
  GeKey *k = &f->key;
  k->signature = dynamic_id;
  k->fn = fn;
  k->world = globe;
  k->templ = ge_template;
  k->origin = at(context, 3);
  k->n = 0;
  if (++ge_stamp == 0) {
    for (int i = 0; i < 256; i++)
      ge_index[i].stamp = 0;
    ge_stamp++;
  }
  int ok = 1;
  k->root = ge_keyval(f, args, &ok);
  if (!ok) {
    ge_top--;
    return ge_exec(fn, args, env);
  }
  unsigned h = ge_mix(ge_mix(ge_mix(2166136261u, fn), ge_template), k->root);
  for (int i = 0; i < k->n; i++)
    h = ge_mix(ge_mix(h, k->data[i].a), k->data[i].d);
  if (dynamic_id != 1)
    h = ge_mix(h, (V)dynamic_id);
  k->hash = h;
  f->slot = (h ^ (h >> 16)) & (GE_SLOTS - 1);
  f->first = lk_used;
  GeReused *stored = &ge_values[f->slot];
  if (stored->epoch == ge_value_epoch() && ge_keyeq(k, &stored->key)) {
    V result = ge_loadval(stored, f);
    ge_reused_count++;
    ge_top--;
    rmetric(19, 1);
    return result;
  }
  V result = ge_exec(fn, args, env);
  if (!lk_failed && effects == effect_clock && ge_steps - before >= 36) {
    V seen[GE_RESULT];
    stored->epoch = 0;
    stored->count = 0;
    stored->out = ge_saveval(stored, f, result, seen, &ok, 0);
    if (ok) {
      ge_keycopy(&stored->key, k);
      stored->epoch = ge_value_epoch();
      rmetric(20, 1);
    }
  }
  ge_top--;
  return result;
}
static V ge_apply(V fn, V args, V env) {
  if (!ge_tick())
    return 0;
  if (++ge_level > ge_depth_limit ||
      (!(ge_level & 15) && (unsigned)__builtin_frame_address(0) <
                           (unsigned)&__stack_low + 16384u)) {
    ge_level--;
    return lk_missing();
  }
  ge_calls++;
  if (ge_level > ge_peak_depth) {
    rmetric(39, ge_level - ge_peak_depth);
    ge_peak_depth = ge_level;
  }
  int first = lk_used;
  V v = ge_memoexec(fn, args, env);
  int reclaimed = compact_locals(first, &v);
  if (reclaimed) {
    rmetric(38, reclaimed);
    /* Give a returning computation more work as it releases temporary pairs.
     * Guest heap headroom bounds the cost of a trial that might still retry. */
    if (ge_step_limit < ge_step_ceiling) {
      ge_step_limit += 2 * reclaimed;
      if (ge_step_limit > ge_step_ceiling)
        ge_step_limit = ge_step_ceiling;
    }
  }
  ge_level--;
  return v;
}
static V ge_sequence(V forms, V env) {
  V out = 0;
  while (forms && ge_tick()) {
    if (!lk_pair(forms))
      return lk_missing();
    out = ge_eval(lk_head(forms), env);
    forms = lk_tail(forms);
  }
  return out;
}
static V ge_form(V p, V env) {
  if (!p || p == 1)
    return p;
  if (ge_variable(p))
    return ge_value(p, env);
  if (!lk_pair(p))
    return p;
  V h = lk_head(p), xs = lk_tail(p);
  if (h == sy(LIT))
    return p;
  if (h == sy(QUOTE))
    return ge_length(xs, 1) ? lk_head(xs) : lk_missing();
  if (h == sy(IF)) {
    while (xs && ge_tick()) {
      if (!lk_pair(xs))
        return lk_missing();
      V value = ge_eval(lk_head(xs), env);
      xs = lk_tail(xs);
      if (lk_failed || !xs)
        return value;
      if (!lk_pair(xs))
        return lk_missing();
      if (value)
        return ge_eval(lk_head(xs), env);
      xs = lk_tail(xs);
    }
    return 0;
  }
  if (h >= 0 && (h & 7) == 2) {
    V letters = p;
    while (letters && ge_tick()) {
      if (!lk_pair(letters) || lk_head(letters) < 0 ||
          (lk_head(letters) & 7) != 2)
        break;
      letters = lk_tail(letters);
    }
    if (!letters)
      return p;
  }
  if (h == sy(WHERE) && !effect_fence && ref_state == 1 &&
      (ge_length(xs, 1) || ge_length(xs, 2))) {
    V name = lk_head(xs);
    if (name != 1 && name != ro() && name != rapplysym() && ge_variable(name)) {
      V cell = ge_binding(name, env, 0);
      if (cell && !lk_failed)
        return ge_l2(cell, ref_symbols[SR_LOC_D]);
    }
    return lk_missing();
  }
  if (h == sy(DYN) && !effect_fence && ref_state == 1 && ge_length(xs, 3) &&
      lk_head(xs) == ref_symbols[SR_LOCK]) {
    V value = ge_eval(ge_at(xs, 1), env);
    if (lk_failed)
      return 0;
    V old = private_dynamic;
    private_dynamic = lk_extend(lk_head(xs), value, old);
    if (lk_failed) {
      private_dynamic = old;
      return 0;
    }
    rmetric(35, 1);
    V result = ge_eval(ge_at(xs, 2), env);
    private_dynamic = old;
    return result;
  }
  if (h == sy(WHERE) || h == sy(DYN) || h == sy(CCC) || h == sy(THREAD) ||
      h == sy(AFTER))
    return lk_missing();
  V fn = 0;
  if (ge_sym(h)) {
    V cell = ge_binding(h, env, 1);
    if (lk_failed)
      return 0;
    if (cell)
      fn = lk_tail(cell);
    else if (spelling(h, "do"))
      return ge_sequence(xs, env);
    else if (h == symbols[N_FN] && lk_pair(xs) && ge_length(lk_tail(xs), 1))
      return lk_cons(
          sy(LIT),
          lk_cons(sy(CLO), lk_cons(env, ge_l2(lk_head(xs), ge_at(xs, 1)))));
    else
      return lk_missing();
  } else
    fn = ge_eval(h, env);
  if (lk_failed)
    return 0;
  if (ge_tag(fn, sy(MAC))) {
    return ge_macro(fn, xs, env);
  }
  V values[32];
  int n = 0;
  while (xs && ge_tick()) {
    if (!lk_pair(xs) || n >= 32)
      return lk_missing();
    values[n++] = ge_eval(lk_head(xs), env);
    xs = lk_tail(xs);
  }
  if (lk_failed)
    return 0;
  V direct;
  if (n <= 2 && ge_small_primitive(fn, n, n ? values[0] : 0,
                                   n > 1 ? values[1] : 0, &direct))
    return direct;
  V args = 0;
  while (n)
    args = lk_cons(values[--n], args);
  return ge_apply(fn, args, env);
}
static V ge_eval(V p, V env) {
  if (!ge_tick())
    return 0;
  if (++ge_level > ge_depth_limit + 48) {
    ge_level--;
    return lk_missing();
  }
  V result = ge_form(p, env);
  ge_level--;
  return result;
}
/* Sample a failing closure occasionally. New arguments can take a branch
 * the compiler can finish even when earlier calls needed the evaluator. */
typedef struct {
  V fn;
  Gen version;
  unsigned fail, seen;
} GeScore;
static GeScore ge_score[4096];
static int ge_try(V fn, Args args, Env *env, V *out) {
  if (available < FRAMES * 18 + 128 || !rp(fn))
    return 0;
  unsigned j = (hash(fn) >> 16) & 4095;
  GeScore *s = &ge_score[j];
  if (s->fn != fn || s->version != world_version)
    *s = (GeScore){fn, world_version, 0, 0};
  if (s->fail >= 2 && ((++s->seen) & 63))
    return 0;
  names(context);
  ge_compiled_count = ge_reused_count = 0;
  lk_failed = lk_used = lk_work = ge_level = ge_steps = ge_calls = 0;
  ge_has_protection = ensure_protection(context);
  ge_top = 0;
  ge_proved = !dynamic_bindings && certified();
  ge_template = at(context, 4);
  ge_allowance(ref_state == 1 && rnumroom());
  V argv = lk_args(args), scope = lk_scope(env);
  Gen start_draws = draws;
  trial_drew = 0;
  trial_caches = (CacheSnapshot){0};
  local_start = lk_used;
  private_dynamic = 0;
  private_writes = 0;
  V v = ge_apply(fn, argv, scope);
  compiled_work += ge_steps;
  rmetric(40, ge_steps);
  rmetric(12, 1);
  if (lk_failed || available < FRAMES * 18 + 48 + lk_used + 6 ||
      !local_exportable(v)) {
    restore_caches(&trial_caches);
    if (draws != start_draws) {
      rrestore(trial_random_state);
      rmetric(32, (int)(draws - start_draws));
    }
    s->fail++;
    rmetric(14, ge_steps);
    return 0;
  }
  *out = lk_export(v);
  region_writes += private_writes;
  region_draws += (int)(draws - start_draws);
  callcount += ge_compiled_count;
  if (ge_reused_count)
    rmetric(8, ge_reused_count);
  s->fail = 0;
  rmetric(13, 1);
  rmetric(15, ge_calls);
  rmetric(16, lk_used);
  return !broken;
}

#include "guest.inc"
