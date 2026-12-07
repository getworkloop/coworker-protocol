/* Two closures can capture different bindings and contain separate copies of
 * the same body. A fingerprint is only a hint about the cost of a trial. A
 * collision can change the allowance, and all values and effects still go
 * through the evaluator. */
enum {
  GE_RETRY_WORK = 1024,
  GE_RETRY_SLOTS = 256,
  GE_BODY_NODE_LIMIT = 256,
  GE_BODY_PENDING_LIMIT = 32,
  GE_FULL_RETRY_INTERVAL = 64
};
typedef struct {
  Gen generation, key;
  unsigned probes;
  /* Zero after two different closures have failed on this body. */
  V first_failed_closure;
} GeBodyFailure;
static GeBodyFailure ge_body_failures[GE_RETRY_SLOTS];
static Gen ge_failure_generation;

/* Hash the complete tree or leave the call on its original budget. An
 * explicit stack and a node limit also bound cyclic and very large bodies. */
static Gen ge_body_key(V body) {
  V pending[GE_BODY_PENDING_LIMIT], value = body;
  unsigned top = 0;
  Gen key = 14695981039346656037ull;
  for (unsigned nodes = 0; nodes < GE_BODY_NODE_LIMIT; nodes++) {
    int pair = rp(value);
    Gen token = pair ? 1 : (Gen)(unsigned)value << 1;
    key = (key ^ token) * 1099511628211ull;
    if (pair) {
      if (top == sizeof(pending) / sizeof(pending[0]))
        break;
      pending[top++] = rd(value);
      value = rh(value);
    } else if (top) {
      value = pending[--top];
    } else {
      return key;
    }
  }
  return 0;
}

static GeBodyFailure *ge_failure_slot(V fn, Gen *key) {
  V body = at(fn, 4);
  if (body <= 0 || (body & 7))
    return 0;
  *key = ge_body_key(body);
  return *key
      ? &ge_body_failures[(*key ^ (*key >> 32)) & (GE_RETRY_SLOTS - 1)]
      : 0;
}

/* The first failing closure keeps its allowance until a sibling fails too.
 * A sibling can use the hint immediately. Periodic full trials let a longer
 * successful path recover the original allowance. */
static __attribute__((noinline)) void ge_limit_failed_body(V fn) {
  Gen key;
  GeBodyFailure *failure = ge_failure_slot(fn, &key);
  if (failure && failure->generation == version && failure->key == key &&
      failure->first_failed_closure != fn &&
      ++failure->probes % GE_FULL_RETRY_INTERVAL != 0)
    ge_step_limit = ge_step_ceiling = GE_RETRY_WORK;
}

static __attribute__((noinline)) void ge_body_outcome(V fn, int failed) {
  Gen key;
  GeBodyFailure *slot = ge_failure_slot(fn, &key);
  if (!slot)
    return;
  if (slot->generation == version && slot->key == key) {
    if (!failed)
      slot->key = 0;
    else if (slot->first_failed_closure != fn)
      slot->first_failed_closure = 0;
  } else if (failed) {
    *slot = (GeBodyFailure){version, key, 0, fn};
    ge_failure_generation = version;
  }
}
