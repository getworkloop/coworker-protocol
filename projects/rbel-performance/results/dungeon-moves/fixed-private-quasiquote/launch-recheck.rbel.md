# RBel nanosecond benchmarks

These cases do a small fixed amount of work, such as binding one call, taking an immediate exit, or copying a short, fixed spine. The current target is below 1 ms. The runner reports in nanoseconds.

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 0-nano` from the repository root.

## Repeated bootstrap closure calls

Create one bootstrap closure and prepare its arguments before starting the clock. Call it 100,000 times in the same evaluator. Time the batch and report elapsed time per call. This targets the explicit host-call path that the first VM can lower.

```rbel id=bootstrap-closure-calls example timing=closure calls=100000
((rbel-closure (args) (rbel-host-call car args)) (quote ((result))))
=> result
```

## Prepared generic VM calls

Each case returns the symbol bound to `result`. The captured cases prepare an
inner closure that reads its enclosing binding. Each control reads an
argument instead. Both use the same arguments and a single-symbol body. The
dotted parameter cases bind a rest list with either one or two elements.
Callable creation and argument evaluation take place before timing.

```rbel id=vm-captured-fixed-one example timing=closure calls=100000
(((rbel-closure (result) (rbel-closure (first) result)) 'answer)
 'answer)
=> answer
```

```rbel id=vm-uncaptured-fixed-one example timing=closure calls=100000
((rbel-closure (result) result) 'answer)
=> answer
```

```rbel id=vm-captured-fixed-two example timing=closure calls=100000
(((rbel-closure (result) (rbel-closure (first second) result)) 'answer)
 'answer 'second)
=> answer
```

```rbel id=vm-uncaptured-fixed-two example timing=closure calls=100000
((rbel-closure (result second) result) 'answer 'second)
=> answer
```

```rbel id=vm-captured-rest-two example timing=closure calls=100000
(((rbel-closure (result) (rbel-closure (first . rest) result)) 'answer)
 'answer 'second)
=> answer
```

```rbel id=vm-uncaptured-rest-two example timing=closure calls=100000
((rbel-closure (result . rest) result) 'answer 'second)
=> answer
```

```rbel id=vm-captured-rest-three example timing=closure calls=100000
(((rbel-closure (result) (rbel-closure (first . rest) result)) 'answer)
 'answer 'second 'third)
=> answer
```

```rbel id=vm-uncaptured-rest-three example timing=closure calls=100000
((rbel-closure (result . rest) result) 'answer 'second 'third)
=> answer
```

## Public Bel closure call

Call a named closure with two ordinary parameters in the loaded evaluator.
The body returns its second argument so the timed work is in evaluation,
application, and binding.

```rbel code
(def benchmark-second (first second) second)
```

```rbel id=bel-two-parameter-call example calls=10
(benchmark-second 'left 'right)
=> right
```

## Bel list allocation

Build a fresh list of singleton lists on each call and discard the result.

```rbel id=bel-list-allocation example calls=5
(join (join 'a nil) (join (join 'b nil) nil))
=> ((a) (b))
```

## Small prepared bootstrap list calls

`some` checks one item with `no`. `reduce` folds two prepared items with `join`.

```rbel id=bootstrap-some-no-one example timing=closure calls=2000
((rbel-closure (f xs) (some f xs)) no (quote ((a))))
=> nil
```

```rbel id=bootstrap-reduce-join-two example timing=closure calls=2000
((rbel-closure (f xs) (reduce f xs)) join (quote (a b)))
=> (a . b)
```

## Private append with prepared arguments

Copy eight pairs onto a dotted tail inside the bootstrap VM. The caller and both arguments are prepared before timing.

```rbel id=runtime-append-eight example timing=closure calls=1000
((rbel-closure (items tail) (append items tail))
 (quote (a b c d e f g h)) (quote last))
=> (a b c d e f g h . last)
```

## First association-list hit

The first row matches by identity. The rest of the 16-entry list is outside the search.

```rbel id=public-get-first-id example
(get 'first '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)) id)
=> (first . first-value)
```

```rbel id=public-get-first-id-long example calls=10000
(get 'first '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)) id)
=> (first . first-value)
```

## Short-circuit and continuation exits

`apply or` reaches its second operand. The continuation and `catch` cases take an immediate nonlocal exit.

```rbel id=launch-apply-or example calls=10
(apply or '(nil t))
=> t
```

```rbel id=launch-apply-or-long example calls=10000
(apply or '(nil t))
=> t
```

```rbel id=launch-apply-or-100k example calls=100000
(apply or '(nil t))
=> t
```

```rbel id=bel-continuation-dynamic-abort example
(ccc (fn (c)
       (dyn abort c
         (do (abort 'a)
             (car 'b)))))
=> a
```

```rbel id=bel-catch-throw example
(catch
  (throw 'a)
  (/ 1 0))
=> a
```

```rbel id=bel-catch-throw-long example calls=10000
(catch
  (throw 'a)
  (/ 1 0))
=> a
```
