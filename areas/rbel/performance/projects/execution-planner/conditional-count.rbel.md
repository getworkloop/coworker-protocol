# Count open requests

Only open requests advance the count. Closed requests pass the same number
to the next call. The result is an ordinary RBel number, including when
every request is closed.

```rbel code
(namespace nil)
(define-function count-open (rows n)
  (if (not rows) n
      (identical? (first (first rows)) 'open)
        (count-open (rest rows) (+ n 1))
      (count-open (rest rows) n)))

(set requests '((closed sam) (open joe) (open ann) (closed pat)))
(repeat 5 (set requests (append requests requests)))
(set start 0 expected 64)
```

The benchmark counts 128 requests and checks the resulting number.
The fixture is built before timing starts.

```rbel id=conditional-count example calls=20
(= (count-open requests start) expected)
=> t
```

## When the running count matters

Stop at the requested limit. Testing the intermediate value makes this
loop ineligible even when the input never reaches that limit.

```rbel code
(define-function count-until (rows n limit)
  (if (not rows) n
      (= n limit) n
      (identical? (first (first rows)) 'open)
        (count-until (rest rows) (+ n 1) limit)
      (count-until (rest rows) n limit)))
(set cap 65)
```

```rbel id=observed-count example calls=5
(= (count-until requests start cap) expected)
=> t
```

## Compare the same executable

Use an optimized build without profile-guided optimization. The two modes
below change the planner setting on the same executable. Run diagnostics
separately so the counters stay out of the timings.

```sh
case_file=areas/rbel/performance/projects/execution-planner/conditional-count.rbel.md
sh coworkers/rbel-bootstrap/build.sh /tmp/rbel-counter --no-pgo
for mode in baseline planner; do
  RBEL_PLANNER_STATS=1 RBEL_BUILD_MODE=$mode /tmp/rbel-counter --benchmark "$case_file"
done
for mode in baseline planner planner baseline; do
  RBEL_BUILD_MODE=$mode /tmp/rbel-counter --benchmark "$case_file"
done
```

Expect `conditional_counts=0` in baseline mode and `conditional_counts=21`
with planning enabled. The latter includes one correctness check and 20
timed calls. The control contributes zero. Each time is in seconds per
call and includes building and comparing the final RBel value. The
benchmark runs the correctness check before timing, so measure process
elapsed time separately to include initial planning.

The [planner](../../../../../coworkers/rbel-bootstrap/planner/counter.rs)
recognizes a tail argument that either passes through unchanged or adds a
constant. The loop must contain an addition. The evaluator checks the
current bindings and the values at entry. Its existing limit is 65,535.
If the loop performs no additions, the caller receives the original object.
An addition, even by zero, produces a fresh number. A failed check leaves
the original arguments available for ordinary evaluation.
