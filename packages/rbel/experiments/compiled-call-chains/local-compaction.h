/* Pairs older than a call can reach its temporaries only through a store.
 * Keep those edges and the returned value, including shared tails and cycles. */
static int written_pairs[LOCAL_CAPACITY], written_count;
static unsigned visited[LOCAL_CAPACITY], visit_epoch;
static int worklist[LOCAL_CAPACITY], work_count, new_index[LOCAL_CAPACITY];

static void record_local_write(V value) {
  int index = ~value;
  if (!lk_pairs[index].written) {
    lk_pairs[index].written = 1;
    written_pairs[written_count++] = index;
  }
}

static void keep_local(V value, int first) {
  if (value >= 0 || ~value < first)
    return;
  int index = ~value;
  if (visited[index] != visit_epoch) {
    visited[index] = visit_epoch;
    worklist[work_count++] = index;
  }
}

static V moved_local(V value, int first) {
  return value >= 0 || ~value < first ? value : ~new_index[~value];
}

static int compact_locals(int first, V *result) {
  int end = lk_used;
  /* Short calls generally leave little garbage. Reclaim their temporaries
   * sooner as more of the arena belongs to still-running callers. */
  int threshold = (LOCAL_CAPACITY - end) / 8;
  if (threshold > 192)
    threshold = 192;
  if (threshold < 8)
    threshold = 8;
  if (lk_failed || end - first < threshold)
    return 0;
  if (++visit_epoch == 0) {
    for (int i = 0; i < LOCAL_CAPACITY; i++)
      visited[i] = 0;
    visit_epoch = 1;
  }
  work_count = 0;
  keep_local(*result, first);
  for (int j = 0; j < written_count; j++) {
    int index = written_pairs[j];
    if (index < first) {
      keep_local(lk_pairs[index].a, first);
      keep_local(lk_pairs[index].d, first);
    }
  }
  while (work_count) {
    LocalPair *pair = &lk_pairs[worklist[--work_count]];
    keep_local(pair->a, first);
    keep_local(pair->d, first);
  }
  int next = first;
  for (int i = first; i < end; i++)
    if (visited[i] == visit_epoch)
      new_index[i] = next++;
  if (next == end)
    return 0;

  int remaining_writes = 0;
  for (int j = 0; j < written_count; j++) {
    int index = written_pairs[j];
    if (index < first) {
      LocalPair *pair = &lk_pairs[index];
      pair->a = moved_local(pair->a, first);
      pair->d = moved_local(pair->d, first);
      written_pairs[remaining_writes++] = index;
    } else if (visited[index] == visit_epoch) {
      written_pairs[remaining_writes++] = new_index[index];
    }
  }
  written_count = remaining_writes;
  for (int i = first; i < end; i++) {
    if (visited[i] == visit_epoch) {
      LocalPair pair = lk_pairs[i];
      pair.a = moved_local(pair.a, first);
      pair.d = moved_local(pair.d, first);
      lk_pairs[new_index[i]] = pair;
    }
  }
  *result = moved_local(*result, first);
  lk_used = next;
  return end - next;
}
