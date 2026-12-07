/* Compile a pure tail call to a counted loop when its live arithmetic has
 * canonical nonnegative integer semantics. Numeric temporaries never escape.
 * Values selected from pairs retain their original guest identity. */
enum NlOp {
  NL_ARG,
  NL_CONST,
  NL_CAR,
  NL_CDR,
  NL_ID,
  NL_ADD,
  NL_SUB,
  NL_EQ,
  NL_LT,
  NL_GT,
  NL_NO,
  NL_MUL,
  NL_DIV,
  NL_LE,
  NL_GE,
  NL_FIRST_UNARY,
  NL_INC = NL_FIRST_UNARY,
  NL_DEC,
  NL_WHOLE,
  NL_PINT
};
enum NlUse { NL_AS_VALUE, NL_AS_INTEGER, NL_AS_TEST };
enum NlType { NL_VALUE, NL_INTEGER, NL_POSITIVE, NL_PAIR };
enum { NL_ARGS = 5, NL_CODE = 40, NL_LIMIT = 128, NL_SLOTS = 128 };
typedef struct {
  int op, a, b;
  V literal;
} NlIns;
typedef struct {
  V fn, name[NL_ARGS];
  Gen epoch;
  unsigned library;
  int count, type[NL_ARGS], scalar, raw, total, cond, answer, next[NL_ARGS];
  int recurse_true, valid;
  NlIns code[NL_CODE];
} NlPlan;
static NlPlan nl_plans[NL_SLOTS];
extern Gen rdata(void);
extern V rnumroom(void);
static V nl_global(int i) { return rd(ref_cells[i]); }
static int nl_ready(void) {
  return ref_state == 1 && !dynamic_bindings && !ge_template &&
         marker == nl_global(SR_MARK) && rnumroom();
}
static int nl_one(V xs) {
  return lk_pair(xs) && lk_head(xs) == 1 && !lk_tail(xs);
}
/* Real numbers are ordinary, mutable Bel graphs. Read both components each
 * time and leave all other representations to their current Bel definitions. */
static int nl_real_components(V value, V *numerator, V *denominator) {
  if (!ge_length(value, 4) || lk_head(value) != sy(LIT) ||
      ge_at(value, 1) != ref_symbols[SR_NUM])
    return 0;
  V real = ge_at(value, 2), imag = ge_at(value, 3), plus = ref_symbols[SR_ADD];
  if (!ge_length(real, 3) || lk_head(real) != plus ||
      !ge_length(imag, 3) || lk_head(imag) != plus || ge_at(imag, 1) ||
      !nl_one(ge_at(imag, 2)))
    return 0;
  *numerator = ge_at(real, 1);
  *denominator = ge_at(real, 2);
  return 1;
}
static int nl_count_units(V units, int limit, int *out) {
  int count = 0;
  for (; units; units = lk_tail(units))
    if (!lk_pair(units) || lk_head(units) != 1 || ++count > limit)
      return 0;
  *out = count;
  return 1;
}
static int nl_uint(V value, int *out) {
  V numerator, denominator;
  return nl_real_components(value, &numerator, &denominator) &&
         nl_one(denominator) && nl_count_units(numerator, NL_LIMIT, out);
}
static V nl_lookup(NlPlan *p, V key) {
  if (!ge_sym(key) || key == sy(IF) || key == sy(QUOTE) || key == sy(LIT) ||
      key == sy(CCC) || key == sy(DYN) || key == sy(WHERE) ||
      key == sy(THREAD) || key == sy(AFTER) || key == sy(BQUOTE) || key == 1 ||
      key == ro() || key == rapplysym())
    return -1;
  for (int i = 0; i < p->count; i++)
    if (key == p->name[i])
      return -1;
  V row = lookup_cell(key, 0);
  return row > 0 ? rd(row) : -1;
}
static int nl_put(NlPlan *p, int op, int a, int b, V lit) {
  if (p->total >= NL_CODE)
    return -1;
  int i = p->total++;
  p->code[i] = (NlIns){op, a, b, lit};
  return i;
}
/* The requested representation propagates inward from arithmetic and
 * comparisons. Identity, list operations, and the result require real values.
 */
static int nl_expr(NlPlan *p, V form, enum NlUse mode, int level) {
  if (level > 8 || p->total >= NL_CODE)
    return -1;
  for (int i = 0; i < p->count; i++)
    if (form == p->name[i]) {
      if (mode == NL_AS_INTEGER)
        p->scalar |= 1 << i;
      else
        p->raw |= 1 << i;
      return nl_put(p, NL_ARG, i, 0, 0);
    }
  if (!rp(form)) {
    if (mode != NL_AS_INTEGER && (form == 0 || form == 1 || (form & 7) == 2))
      return nl_put(p, NL_CONST, 0, 0, form);
    return -1;
  }
  V key = rh(form), args = rd(form);
  if (key == sy(LIT) || (key == sy(QUOTE) && ge_length(args, 1))) {
    V value = key == sy(QUOTE) ? rh(args) : form;
    int num;
    if (mode == NL_AS_INTEGER) {
      if (!nl_uint(value, &num))
        return -1;
      value = num;
    }
    return nl_put(p, NL_CONST, 0, 0, value);
  }
  V op = nl_lookup(p, key);
  if (op <= 0)
    return -1;
  int k, children, arity;
  if (mode == NL_AS_INTEGER) {
    children = NL_AS_INTEGER;
    arity = 2;
    if (op == nl_global(SR_ADD))
      k = NL_ADD;
    else if (op == nl_global(SR_SUB))
      k = NL_SUB;
    else
      return -1;
  } else if (mode == NL_AS_TEST &&
             (op == nl_global(SR_EQ) || op == nl_global(SR_LT) ||
              op == nl_global(SR_GT))) {
    k = op == nl_global(SR_EQ) ? NL_EQ : op == nl_global(SR_LT) ? NL_LT : NL_GT;
    children = NL_AS_INTEGER;
    arity = 2;
  } else if (mode == NL_AS_TEST && op == nl_global(SR_NO)) {
    k = NL_NO;
    children = NL_AS_TEST;
    arity = 1;
  } else if (op == nl_global(SR_CAR)) {
    k = NL_CAR;
    children = NL_AS_VALUE;
    arity = 1;
  } else if (op == nl_global(SR_CDR)) {
    k = NL_CDR;
    children = NL_AS_VALUE;
    arity = 1;
  } else if (op == nl_global(SR_ID)) {
    k = NL_ID;
    children = NL_AS_VALUE;
    arity = 2;
  } else
    return -1;
  if (!ge_length(args, arity))
    return -1;
  int a = nl_expr(p, rh(args), children, level + 1);
  if (a < 0)
    return -1;
  int b = 0;
  if (arity == 2 && (b = nl_expr(p, at(args, 1), children, level + 1)) < 0)
    return -1;
  return nl_put(p, k, a, b, 0);
}
static int nl_make(NlPlan *p, V fn) {
  if (!ge_length(fn, 5) || at(fn, 2))
    return 0;
  V body = at(fn, 4), params = at(fn, 3);
  if (!rp(body) || rh(body) != sy(IF) || !ge_length(rd(body), 3))
    return 0;
  p->count = p->total = p->raw = p->scalar = 0;
  for (; params; params = rd(params)) {
    if (!rp(params) || p->count == NL_ARGS)
      return 0;
    V name = rh(params);
    int ty = NL_VALUE;
    if (rp(name)) {
      if (!ge_length(name, 3) || rh(name) != 1)
        return 0;
      V test = nl_lookup(p, at(name, 2));
      if (test == nl_global(SR_PAIR))
        ty = NL_PAIR;
      else if (test == nl_global(SR_PINT))
        ty = NL_POSITIVE;
      else if (test == nl_global(SR_WHOLE) || test == nl_global(SR_INT))
        ty = NL_INTEGER;
      else
        return 0;
      name = at(name, 1);
    }
    if (!ge_sym(name) || name == 1 || name == ro() || name == rapplysym())
      return 0;
    for (int i = 0; i < p->count; i++)
      if (p->name[i] == name)
        return 0;
    int i = p->count++;
    p->name[i] = name;
    p->type[i] = ty;
    if (ty == NL_POSITIVE || ty == NL_INTEGER)
      p->scalar |= 1 << i;
  }
  V arms = rd(body), yes = at(arms, 1), no = at(arms, 2);
  int tail_yes = rp(yes) && nl_lookup(p, rh(yes)) == fn;
  int tail_no = rp(no) && nl_lookup(p, rh(no)) == fn;
  if (tail_yes == tail_no)
    return 0;
  V tail = rd(tail_yes ? yes : no);
  if (!ge_length(tail, p->count))
    return 0;
  p->recurse_true = tail_yes;
  p->cond = nl_expr(p, rh(arms), NL_AS_TEST, 0);
  if (p->cond < 0)
    return 0;
  p->answer = nl_expr(p, tail_yes ? no : yes, NL_AS_VALUE, 0);
  if (p->answer < 0)
    return 0;
  if (!p->scalar)
    return 0;
  int scalar = p->scalar;
  for (int i = 0; i < p->count; i++, tail = rd(tail)) {
    p->next[i] = nl_expr(p, rh(tail),
                         (scalar & (1 << i)) ? NL_AS_INTEGER : NL_AS_VALUE, 0);
    if (p->next[i] < 0)
      return 0;
  }
  return scalar == p->scalar && !(p->scalar & p->raw);
}
static int nl_eval(NlPlan *p, V *args, V *r, int from, int to) {
  for (int i = from; i <= to; i++) {
    NlIns ins = p->code[i];
    V v;
    switch (ins.op) {
    case NL_ARG:
      v = args[ins.a];
      break;
    case NL_CONST:
      v = ins.literal;
      break;
    case NL_CAR:
    case NL_CDR: {
      V value = r[ins.a];
      if (value && !lk_pair(value))
        return 0;
      v = ins.op == NL_CAR ? lk_head(value) : lk_tail(value);
      break;
    }
    case NL_ID:
    case NL_EQ:
      v = r[ins.a] == r[ins.b];
      break;
    case NL_LT:
      v = r[ins.a] < r[ins.b];
      break;
    case NL_GT:
      v = r[ins.a] > r[ins.b];
      break;
    case NL_NO:
      v = !r[ins.a];
      break;
    case NL_ADD:
    case NL_SUB:
      v = ins.op == NL_ADD ? r[ins.a] + r[ins.b] : r[ins.a] - r[ins.b];
      if ((unsigned)v > NL_LIMIT)
        return 0;
      break;
    default:
      return 0;
    }
    r[i] = v;
  }
  return 1;
}
static int nl_try(V fn, V supplied, V *out) {
  if (fn <= 0 || ref_state != 1 || dynamic_bindings || ge_template || lk_failed)
    return 0;
  NlPlan *p = &nl_plans[(hash(fn) >> 16) & (NL_SLOTS - 1)];
  Gen epoch = rdata();
  if (p->epoch != epoch || p->fn != fn || p->library != ref_pass) {
    p->library = ref_pass;
    p->fn = fn;
    p->epoch = epoch;
    p->valid = nl_make(p, fn);
  }
  if (!p->valid || !nl_ready() || !ge_length(supplied, p->count))
    return 0;
  V args[NL_ARGS], r[NL_CODE];
  for (int i = 0; i < p->count; i++, supplied = lk_tail(supplied)) {
    V v = lk_head(supplied);
    if ((p->scalar >> i) & 1) {
      if (!nl_uint(v, &args[i]))
        return 0;
    } else
      args[i] = v;
  }
  for (int step = 0; step <= NL_LIMIT; step++) {
    for (int i = 0; i < p->count; i++) {
      if ((p->type[i] == NL_POSITIVE && !args[i]) ||
          (p->type[i] == NL_PAIR && !(p->scalar & (1 << i)) &&
           !lk_pair(args[i])))
        return 0;
    }
    if (!nl_eval(p, args, r, 0, p->cond))
      return 0;
    if (!!r[p->cond] != p->recurse_true) {
      if (!nl_eval(p, args, r, p->cond + 1, p->answer))
        return 0;
      *out = r[p->answer];
      rmetric(26, 1);
      rmetric(27, step + 1);
      return 1;
    }
    if (!nl_eval(p, args, r, p->answer + 1, p->total - 1))
      return 0;
    for (int i = 0; i < p->count; i++)
      args[i] = r[p->next[i]];
  }
  return 0;
}
/* In a checked numeric operation all operands are already values. These
 * four runtime bindings affect streams, locking, and error handling. The
 * admitted arithmetic does no I/O, takes no locks, and succeeds. */
static int nl_arithmetic_scope(V templ) {
  if (ref_state != 1 || templ || marker != nl_global(SR_MARK) || !rnumroom())
    return 0;
  int count = 0;
  for (V xs = dynamic_bindings; xs; xs = rd(xs)) {
    if (!rp(xs) || !rp(rh(xs)) || ++count > 8)
      return 0;
    V n = rh(rh(xs));
    if (n != ref_symbols[SR_INS] && n != ref_symbols[SR_OUTS] &&
        n != ref_symbols[SR_LOCK] && n != ref_symbols[SR_ERR])
      return 0;
  }
  return 1;
}
static int nl_selected(V fn) {
  if (ref_state != 1 || fn <= 0)
    return 0;
  if (fn == nl_global(SR_ADD))
    return NL_ADD;
  if (fn == nl_global(SR_SUB))
    return NL_SUB;
  if (fn == nl_global(SR_MUL))
    return NL_MUL;
  if (fn == nl_global(SR_DIV))
    return NL_DIV;
  if (fn == nl_global(SR_LE))
    return NL_LE;
  if (fn == nl_global(SR_GE))
    return NL_GE;
  if (fn == nl_global(SR_LT))
    return NL_LT;
  if (fn == nl_global(SR_GT))
    return NL_GT;
  if (fn == nl_global(SR_EQ))
    return NL_EQ;
  if (fn == nl_global(SR_INC))
    return NL_INC;
  if (fn == nl_global(SR_DEC))
    return NL_DEC;
  if (fn == nl_global(SR_INT) || fn == nl_global(SR_WHOLE))
    return NL_WHOLE;
  if (fn == nl_global(SR_PINT))
    return NL_PINT;
  return 0;
}
static V nl_link(int guest, V a, V b) {
  return guest ? cons(a, b) : lk_cons(a, b);
}
static V nl_ratio(int guest, V units, V denominator) {
  return nl_link(guest, ref_symbols[SR_ADD],
                 nl_link(guest, units, nl_link(guest, denominator, 0)));
}
/* simplify builds each nonzero quotient by appending i1. Its final cell
 * is the live global i1. The two components otherwise have fresh spines. */
static V nl_units(int guest, int count, V one) {
  V units = count ? one : 0;
  for (int i = 1; i < count; i++)
    units = nl_link(guest, 1, units);
  return units;
}
static V nl_box_ratio(int guest, int numerator, int denominator) {
  V one = nl_global(SR_ONE);
  V units = nl_units(guest, numerator, one);
  V den = nl_units(guest, denominator, one);
  V real = nl_ratio(guest, units, den), imag = nl_ratio(guest, 0, one);
  return nl_link(guest, sy(LIT),
                 nl_link(guest, ref_symbols[SR_NUM],
                         nl_link(guest, real, nl_link(guest, imag, 0))));
}
/* Keep the ordinary resource path for large unary intermediates. In
 * particular Bel's recip squares its operand before dividing by that square. */
enum { NL_RATIO_COMPONENT = 32, NL_RATIO_INTERMEDIATE = 512 };
typedef struct {
  int num, den;
} NlFraction;
static int nl_fraction(V value, NlFraction *f) {
  V numerator, denominator;
  return nl_real_components(value, &numerator, &denominator) &&
         nl_count_units(numerator, NL_RATIO_COMPONENT, &f->num) &&
         nl_count_units(denominator, NL_RATIO_COMPONENT, &f->den) && f->den;
}
static int nl_gcd(int a, int b) {
  while (b) {
    int remainder = a % b;
    a = b;
    b = remainder;
  }
  return a;
}
static int nl_rational(int op, V left, V right, int guest, V *out) {
  NlFraction a, b;
  if (!nl_fraction(left, &a) || !nl_fraction(right, &b))
    return 0;
  int num, den;
  if (op == NL_DIV) {
    if (!b.num || b.num * b.den * b.den > NL_RATIO_INTERMEDIATE ||
        b.den * b.num * b.num > NL_RATIO_INTERMEDIATE)
      return 0;
    num = a.num * b.den;
    den = a.den * b.num;
  } else {
    num = a.num * b.den + b.num * a.den;
    den = a.den * b.den;
  }
  if (num > NL_RATIO_INTERMEDIATE || den > NL_RATIO_INTERMEDIATE)
    return 0;
  int gcd = nl_gcd(num, den);
  num /= gcd;
  den /= gcd;
  if (num > NL_LIMIT || den > NL_LIMIT)
    return 0;
  if (guest ? available < FRAMES * 18 + 64 + num + den
            : lk_used + num + den + 12 >= LOCAL_CAPACITY)
    return 0;
  *out = nl_box_ratio(guest, num, den);
  rmetric(28, 1);
  return 1;
}
static int nl_calc(int op, V first, V second, int guest, V *out) {
  int a, b = 1;
  if (op == NL_DIV)
    return nl_rational(op, first, second, guest, out);
  if (!nl_uint(first, &a))
    return op == NL_ADD && nl_rational(op, first, second, guest, out);
  if (op < NL_FIRST_UNARY && !nl_uint(second, &b))
    return op == NL_ADD && nl_rational(op, first, second, guest, out);
  switch (op) {
  case NL_GE:
    *out = a >= b;
    break;
  case NL_LE:
    *out = a <= b;
    break;
  case NL_LT:
    *out = a < b;
    break;
  case NL_GT:
    *out = a > b;
    break;
  case NL_EQ:
    *out = a == b;
    break;
  case NL_WHOLE:
    *out = 1;
    break;
  case NL_PINT:
    *out = a > 0;
    break;
  default: {
    int result = (op == NL_ADD || op == NL_INC) ? a + b
                 : op == NL_MUL                 ? a * b
                                                : a - b;
    if ((unsigned)result > NL_LIMIT)
      return 0;
    if (guest ? available < FRAMES * 18 + 64 + result
              : lk_used + result + 12 >= LOCAL_CAPACITY)
      return 0;
    *out = nl_box_ratio(guest, result, 1);
    break;
  }
  }
  rmetric(28, 1);
  return 1;
}
static int nl_arith(V fn, V args, V *out) {
  int op = nl_selected(fn);
  if (!op || !nl_arithmetic_scope(ge_template) ||
      !ge_length(args, op < NL_FIRST_UNARY ? 2 : 1))
    return 0;
  return nl_calc(op, lk_head(args), ge_at(args, 1), 0, out);
}
static int nl_live(V fn, Args args, V *out) {
  int op = nl_selected(fn);
  V first, second = 0;
  if (!op || !nl_arithmetic_scope(at(context, 4)) || take(&args, &first) != 1)
    return 0;
  if (op < NL_FIRST_UNARY && take(&args, &second) != 1)
    return 0;
  if (args.count || args.tail)
    return 0;
  return nl_calc(op, first, second, 1, out);
}
