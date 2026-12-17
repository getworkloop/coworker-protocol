# Compare execution strategies

Run from the repository root using [these instructions](FOUR-WAY.md).
Each row describes one fresh process. Only diagnostic rows request counters.
The host checks the final line for wall measurements and reads per-call
seconds from the native benchmark driver otherwise.

```rbel code
(namespace nil)
(set modes '("baseline" "pgo" "planner" "combined"))
(set project "areas/rbel/performance/projects/execution-planner")
(set echo-base "areas/performance/projects/rbel-performance/benchmarks/echo-probe/benchmark-echo")

(set workloads
  (list
    (list "control" "" "--benchmark" (append project "/control.rbel.md"))
    (list "corpus" "8 passed, 0 failed" "test" "--dir" project)
    (list "graph" "" "--benchmark" "areas/rbel/benchmark-graph-micro.rbel.md")
    (list "echo" "" "--benchmark" (append echo-base ".rbel.md"))
    (list "conjunction" "" "--benchmark" (append echo-base "-conjunction.rbel.md"))
    (list "turns" "" "--benchmark" (append echo-base "-turns.rbel.md"))
    (list "assembly" "pack-assembly-checks-passed" "projects/cwp-launch/tests/pack-assembly.rbel.md")))

(def expectations (name mode)
  (let enabled (or (= mode "planner") (= mode "combined"))
    (if (= name "control")
          (if enabled
            "candidates=101 disabled=0 builds=101 indexed_probes=3737 skipped_cells=116453"
            "candidates=101 disabled=101 builds=0 indexed_probes=0 skipped_cells=0")
        enabled ""
        "builds=0 indexed_probes=0")))

(def emit-row (fields)
  (map (car fields) prc)
  (if (cdr fields)
    (do (prc \tab) (emit-row (cdr fields)))
    (prc \lf)))

(def trials (job order remaining)
  (when (> remaining 0)
    (map order (fn (mode) (emit-row (cons "measure" (cons mode (cons "" job))))))
    (trials job (append (cdr order) (list (car order))) (- remaining 1))))

(def experiment (rounds)
  (map modes (fn (mode) (emit-row (list "warm" mode "" "startup" "t" "--eval" "t"))))
  (map workloads (fn (job)
    (map modes (fn (mode)
      (emit-row (cons "diagnose" (cons mode (cons (expectations (car job) mode) job))))))
    (trials job modes rounds)))
  nil)
```
