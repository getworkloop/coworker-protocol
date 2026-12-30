"""Time synchronous writes with #851's publication. Run at repository root."""
import argparse
import csv
import os
import subprocess
import sys
import tempfile
import time

PHASES = ("subscribe", "unchanged", "complete", "unrelated", "revoke", "restore")


def source(n, repeats, counters, large=False):
    # Scatter the UUID branch digits deterministically.
    keys = " ".join(f'(release task "01940000-0000-7000-8000-{(i*7919)%65536:04x}{i:08x}")'
                    for i in range(1, n + 1))
    instrumentation = '''
  (set original cwr/derived-children derive cwr/derive--columns
       cwr/derived-children
       (function (g actor ref at field deps (optional subset))
         (set touched (+ touched (if subset (length (first subset)) size)))
         (original g actor ref at field deps subset))
       cwr/derive--columns
       (function (actor def data current visible g ref at deps (optional wanted) (optional path))
         (when wanted (set checks (+ checks 1)))
         (derive actor def data current visible g ref at deps wanted path)))
''' if counters else ''
    setup = f'''\n```rbel code
(namespace nil)
(require "~@/areas/cwp/memos/task-entity.rbel.md")
(do
  (set size {n} keys '({keys}) item (first keys)
       graph (planning/create--graph)
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       project '(release project "01940000-0000-7000-8000-000000000032")
       unrelated '(release project "01940000-0000-7000-8000-000000000033")
       pin (cwp/revision-ref (record/get (record/get planning/publication 'types) 'project))
       query (list 'entity-query '(id uuid) (list pin '(remaining-count integer)))
       bindings (list (list 'id (third project)))
       data (record/create 'status 'assigned 'summary "Build" 'manager 'lee 'assignee 'sam
                           'reviewer 'pat 'project project)
       row (function (key) (list key data '(lee sam pat)))
       owner (function (key refs) (list key (record/create 'name "Launch" 'backlog refs) '(lee sam pat)))
       done (record/with data 'status 'done)
       touched 0 checks 0 events nil
       mark (function (label)
              (rbel/write-text (append label " " (to-text touched) " " (to-text checks) (list \\lf)) rbel/stderr)
              (set touched 0 checks 0)))
'''
    subscribe = '''    (mark "start")
    (set stop (cwr/subscribe--entity-query lee '(manage) query bindings
                (function (status at result)
                  (unless (= status 'ok) (error 'subscription-failed))
                  (bel/push (record/get result 'remaining-count 'hidden) events))))
    (mark "subscribe")
'''
    if large:
        return setup + '''  (mark "seed")
  (cwr/commit--entities graph (list (owner project keys)))
  (mark "owner")

  (set pending keys)
  (while pending
    (cwr/commit--entities graph (map (take pending 100) row))
    (set pending (drop pending 100))
    (mark "batch"))
  ''' + instrumentation + '\n' + subscribe + f'''
  (set pending keys left size)
  (while (> left (- size {repeats}))
    (cwr/mutate--entity sam (bel/pop pending) 'complete nil '(work))
    (mark "complete")
    (set left (- left 1))
    (unless (= (first events) left) (error 'wrong-count)))
  (unless (and (= (length events) (+ 1 {repeats})) (= (first (reverse events)) size)
               (= 1 (second (first (cwr/latest-entry graph project)))))
    (error 'wrong-events))
  (stop)
  nil)
```
'''
    return setup + f'''  (cwr/commit--entities graph (list (owner project keys)))
  (cwr/commit--entities graph (map keys row))
  {instrumentation}
  (set runs {repeats})
  (while (> runs 0)
    (set events nil)
    (cwr/commit--entities graph (list (row item)))
{subscribe}    (cwr/commit--entities graph (list (row item)))
    (mark "unchanged")
    (cwr/mutate--entity sam item 'complete nil '(work))
    (mark "complete")
    (cwr/commit--entities graph (list (owner unrelated nil)))
    (mark "unrelated")
    (cwr/commit--entities graph (list (list item done '(sam pat))))
    (mark "revoke")
    (cwr/commit--entities graph (list (list item done '(lee sam pat))))
    (mark "restore")
    (stop)
    (unless (= events (list (- size 1) 'hidden (- size 1) size)) (error 'wrong-events))
    (set runs (- runs 1)))
  nil)
```
'''


def measure(size, mode, count, counters, writer, block):
    env = dict(os.environ, CWR_DISABLE_INCREMENTAL=str(int(mode == "scan")))
    with tempfile.NamedTemporaryFile(mode="w", dir=".", suffix=".rbel.md") as doc:
        doc.write(source(size, count + 1, counters))
        doc.flush()
        with subprocess.Popen([os.getenv("RBEL", "coworkers/bin/rbel"), os.path.basename(doc.name)],
                              stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True, env=env) as child:
            run = -1
            phases = []
            for line in child.stderr:
                now = time.perf_counter_ns()
                if line.split()[:1] == ["start"]:
                    run += 1
                elif line.split()[:1] and line.split()[0] in PHASES:
                    phase, touched, checks = line.split()
                    phases.append(phase)
                    if run:
                        writer.writerow([size, mode, block, run, phase,
                                         "" if counters else round((now - last) / 1e6, 3),
                                         touched if counters else "", checks if counters else ""])
                        sys.stdout.flush()
                else:
                    print(line, file=sys.stderr, end="")
                    continue
                last = now
            if child.wait() or phases != list(PHASES) * (count + 1):
                raise RuntimeError("workload failed")


if __name__ == "__main__":
    os.environ.setdefault("RBEL_BUILD_MODE", "planner")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sizes", nargs="+", type=int, default=[1, 16, 64])
    parser.add_argument("--blocks", type=int, default=2)
    parser.add_argument("--runs", type=int, default=10)
    args = parser.parse_args()
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow("size,mode,block,run,phase,ms,touched,checks".split(","))
    for size in args.sizes:
        for block in range(args.blocks + 1):
            for mode in (("scan", "ivm") if block % 2 == 0 else ("ivm", "scan")):
                measure(size, mode, args.runs if block else 1, not block, writer, block)
