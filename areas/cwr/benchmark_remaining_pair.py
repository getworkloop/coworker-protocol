"""Compare both CWR plans from one shared checkpoint per interpreter.

Run from the repository root. Validate the fixture against ordinary commits
with --verify before using the bulk fixture for a new publication.
"""
import argparse
import os
import subprocess
import sys
import tempfile
import time

from benchmark_remaining import source


BULK = '''
  ; Build the real schema, parent and first task. All remaining tasks
  ; have exactly the same field values, roles, posting keys and pins.
  ; The owner list and every posting contain exactly these references.
  (set initial (cwr/get--graph-state graph))
  (cwr/commit--entities graph (list (owner project (list item))))
  (cwr/commit--entities graph (list (row item)))
  (set template (cwr/get--graph-state graph)
       trees (third (drop template 2))
       task (cwr/latest-entry graph item)
       parent (cwr/latest-entry graph project)
       newest (reverse keys)
       posting-refs nil
       populate (function (tree)
                  (map tree (function ((k v))
                    (if (= k 'entry)
                        (do (unless (= (second v) (list item)) (error 'unexpected-posting))
                            (list k (list (first v) posting-refs)))
                        (list k (populate v))))))
       index nil
       members nil
       owner-row (append (take (first parent) 3) (list (second (owner project keys)))
                         (drop (first parent) 4))
       history (prepend (second initial) owner-row)
       pending keys version 1)
  (while pending
    (set version (+ version 1))
    ; index--changes visits each batch in reverse log order, then
    ; prepends each posting. Preserve even trie sibling order.
    (with (batch nil chunk (take pending 100))
      (set posting-refs (append chunk posting-refs))
      (each key chunk
        (set members (cwr/with-entry members (cwr/key-path (third key)) t)))
      (each key (reverse chunk)
        (with (path (cwr/key-path (third key))
               saved (prepend (prepend (drop (first task) 2) version) key))
          (bel/push saved batch)
          (set index (cwr/with-entry index path (prepend (rest task) saved)))))
      (set history (append batch history) pending (drop pending 100)))
    (mark "batch"))
  (set index (append (populate (filter (record/get trees 'task)
                     (function ((k v)) (contains? '(postings reverse) k)))) index)
       owner-entry (list owner-row (list (list 'backlog (list newest members newest))) (third parent))
       rebuilt (record/with trees 'task index 'project
                 (cwr/with-entry (record/get trees 'project) (cwr/key-path (third project)) owner-entry))
       snapshot (append (list version history (third template) (cwr/entity-plan template) rebuilt)
                        (drop template 5)))
  (bel/xar (second graph) snapshot)
  (mark "fixture")
'''

VERIFY = '''
  (set oracle (list (first graph) (list initial)) pending keys)
  (cwr/commit--entities oracle (list (owner project keys)))
  (while pending
    (cwr/commit--entities oracle (map (take pending 100) row))
    (set pending (drop pending 100)))
  (unless (= snapshot (cwr/get--graph-state oracle)) (error 'fixture-diverged))
  (mark "verified")
'''


def paired(n, runs, verify):
    # Reuse the publication and probes of the standalone large workload.
    text = source(n, runs, counters=True, large=True)
    setup, rest = text.split('  (mark "seed")', 1)
    # Generic verifier binaries bundle their own, older ~cwr. Load
    # it first, then explicitly load this checkout's runtime and schema.
    setup = setup.replace('(namespace nil)', '(namespace nil)\n(require "~cwr")\n'
                          '(require "~@/areas/cwp/pack-composition.rbel.md")\n'
                          '(require "~@/areas/cwr/runtime.rbel.md")')
    _, measured = rest.split('    (mark "batch"))', 1)
    probes, trial = measured.split('    (mark "start")', 1)
    trial = trial.split('  (stop)', 1)[0]
    return setup + '  (mark "seed")\n' + BULK + (VERIFY if verify else '') + probes + '''
  (set eligible cwr/plan--live-counts? prior nil)
  (each strategy '(ivm scan)
    (bel/xar (second graph) snapshot)
    (set events nil cwr/plan--live-counts? (if (= strategy 'scan) (function (query) nil) eligible))
    (mark (to-text strategy))
''' + trial + '''
    (stop)
    (when prior (unless (= prior events) (error 'different-events)))
    (set prior events))
  (mark "verified-events")
  nil)
```
'''


def run(args):
    env = dict(os.environ, CWR_DISABLE_INCREMENTAL="0")
    with tempfile.NamedTemporaryFile(mode="w", dir=".", suffix=".rbel.md") as doc:
        doc.write(paired(args.size, args.runs, args.verify))
        doc.flush()
        last = start = time.perf_counter()
        with subprocess.Popen([os.getenv("RBEL", "coworkers/bin/rbel"), os.path.basename(doc.name)],
                              stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True, env=env) as proc:
            print("size,plan,phase,touched,checks,ms,elapsed_ms", flush=True)
            mode = "setup"
            observed = []
            for line in proc.stderr:
                now = time.perf_counter()
                fields = line.split()
                if len(fields) != 3 or fields[0] not in (
                    "seed", "batch", "fixture", "verified", "ivm", "scan", "subscribe", "complete", "verified-events"
                ):
                    print(line, end="", file=sys.stderr)
                    continue
                phase, touched, checks = fields
                if phase in ("ivm", "scan"):
                    mode = phase
                if phase in ("subscribe", "complete"):
                    observed.append((mode, phase, int(touched), int(checks)))
                print(args.size, mode, *fields, round(1000*(now-last), 3), round(1000*(now-start), 3),
                      sep=",", flush=True)
                last = now
            expected = []
            for mode, work in (("ivm", 1), ("scan", args.size)):
                expected.append((mode, "subscribe", args.size, args.size))
                expected.extend([(mode, "complete", work, work)] * args.runs)
            if proc.wait() or observed != expected or phase != "verified-events":
                raise RuntimeError("failed workload or unexpected work")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("size", type=int)
    parser.add_argument("runs", type=int)
    parser.add_argument("--verify", action="store_true")
    opts = parser.parse_args()
    if not 1 <= opts.runs <= opts.size:
        parser.error("runs must be positive and at most size")
    run(opts)
