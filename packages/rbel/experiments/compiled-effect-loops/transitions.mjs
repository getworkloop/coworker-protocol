// All positive transitions draw one coin. Partition by both successors until
// all states in each class agree on every possible sequence of future coins.
export function minimize(root, states) {
  if (root <= 0) return { root, decisions: [] };
  let group = states.map(() => 1), count = 1;
  for (;;) {
    const classes = new Map();
    const target = (x) => x <= 0 ? x : group[x - 1];
    const next = states.map(([a, d]) => {
      const key = target(a) + "," + target(d);
      if (!classes.has(key)) classes.set(key, classes.size + 1);
      return classes.get(key);
    });
    group = next;
    if (classes.size === count) break;
    count = classes.size;
  }
  const target = (x) => x <= 0 ? x : group[x - 1];
  const decisions = new Array(count);
  states.forEach(([a, d], i) => {
    decisions[group[i] - 1] = [target(a), target(d)];
  });
  return { root: target(root), decisions };
}
