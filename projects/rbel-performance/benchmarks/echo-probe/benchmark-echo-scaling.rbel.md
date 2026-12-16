# Echo search scaling

Compare sizes within this document. Keep the original search probes separate.
Varying keys run from 1 to N. Fixed misses use separate rows with the
same key value and query zero. The last row is selected independently.
The duplicate check distinguishes equal keys by row identity.

```rbel code
(namespace nil)
(def bench/build (size key)
  (let rows nil
    (repeat size
      (push (list (list 'graph 'response (or key size)) 'done) rows)
      (set size (- size 1)))
    rows))
(def bench/lookup (rows n)
  (let key (list 'graph 'response n)
    (bel/find (fn (row) (= (car row) key)) rows)))
(set bench/one 1 bench/zero 0)
(set bench/n8 8 bench/r8 (bench/build 8 nil) bench/end8 (car (reverse bench/r8))
     bench/f8 (bench/build 8 bench/one))
(set bench/n16 16 bench/r16 (bench/build 16 nil) bench/end16 (car (reverse bench/r16))
     bench/f16 (bench/build 16 bench/one))
(set bench/n32 32 bench/r32 (bench/build 32 nil) bench/end32 (car (reverse bench/r32))
     bench/f32 (bench/build 32 bench/one))
(set bench/n64 64 bench/r64 (bench/build 64 nil) bench/end64 (car (reverse bench/r64))
     bench/f64 (bench/build 64 bench/one))
(set bench/n128 128 bench/r128 (bench/build 128 nil) bench/end128 (car (reverse bench/r128))
     bench/f128 (bench/build 128 bench/one))
(set bench/n256 256 bench/r256 (bench/build 256 nil) bench/end256 (car (reverse bench/r256))
     bench/f256 (bench/build 256 bench/one))
(set bench/n512 512 bench/r512 (bench/build 512 nil) bench/end512 (car (reverse bench/r512))
     bench/f512 (bench/build 512 bench/one))
(def bench/fresh (n)
  (let rows nil
    (repeat 256
      (push (list (list 'graph 'response (- n 1)) 'done) rows))
    rows))
(set bench/fresh-small (bench/fresh 2)
     bench/fresh-large (bench/fresh 257))
(set bench/big (bench/build 256 bench/n256)
     bench/symbols (bench/build 256 'present)
     bench/global '(graph response 0))
(def bench/captured (rows key)
  (bel/find (fn (row) (= (car row) key)) rows))
(def bench/uncaptured (rows key)
  (bel/find (fn (row) (= (car row) bench/global)) rows))
```

```rbel id=echo-scale-first-8 example calls=5
(id (bench/lookup bench/r8 bench/one) (car bench/r8))
=> t
```

```rbel id=echo-scale-missing-8 example calls=1
(bench/lookup bench/r8 bench/zero)
=> nil
```

```rbel id=echo-scale-last-8 example calls=1
(id (bench/lookup bench/r8 bench/n8) bench/end8)
=> t
```

```rbel id=echo-fixed-miss-8 example calls=3
(bench/lookup bench/f8 bench/zero)
=> nil
```

```rbel id=echo-scale-first-16 example calls=5
(id (bench/lookup bench/r16 bench/one) (car bench/r16))
=> t
```

```rbel id=echo-scale-missing-16 example calls=1
(bench/lookup bench/r16 bench/zero)
=> nil
```

```rbel id=echo-scale-last-16 example calls=1
(id (bench/lookup bench/r16 bench/n16) bench/end16)
=> t
```

```rbel id=echo-fixed-miss-16 example calls=3
(bench/lookup bench/f16 bench/zero)
=> nil
```

```rbel id=echo-scale-first-32 example calls=5
(id (bench/lookup bench/r32 bench/one) (car bench/r32))
=> t
```

```rbel id=echo-scale-missing-32 example calls=1
(bench/lookup bench/r32 bench/zero)
=> nil
```

```rbel id=echo-scale-last-32 example calls=1
(id (bench/lookup bench/r32 bench/n32) bench/end32)
=> t
```

```rbel id=echo-fixed-miss-32 example calls=3
(bench/lookup bench/f32 bench/zero)
=> nil
```

```rbel id=echo-scale-first-64 example calls=5
(id (bench/lookup bench/r64 bench/one) (car bench/r64))
=> t
```

```rbel id=echo-scale-missing-64 example calls=1
(bench/lookup bench/r64 bench/zero)
=> nil
```

```rbel id=echo-scale-last-64 example calls=1
(id (bench/lookup bench/r64 bench/n64) bench/end64)
=> t
```

```rbel id=echo-fixed-miss-64 example calls=3
(bench/lookup bench/f64 bench/zero)
=> nil
```

```rbel id=echo-scale-first-128 example calls=5
(id (bench/lookup bench/r128 bench/one) (car bench/r128))
=> t
```

```rbel id=echo-scale-missing-128 example calls=1
(bench/lookup bench/r128 bench/zero)
=> nil
```

```rbel id=echo-scale-last-128 example calls=1
(id (bench/lookup bench/r128 bench/n128) bench/end128)
=> t
```

```rbel id=echo-fixed-miss-128 example calls=3
(bench/lookup bench/f128 bench/zero)
=> nil
```

```rbel id=echo-scale-first-256 example calls=5
(id (bench/lookup bench/r256 bench/one) (car bench/r256))
=> t
```

```rbel id=echo-scale-missing-256 example calls=1
(bench/lookup bench/r256 bench/zero)
=> nil
```

```rbel id=echo-scale-last-256 example calls=1
(id (bench/lookup bench/r256 bench/n256) bench/end256)
=> t
```

```rbel id=echo-fixed-miss-256 example calls=3
(bench/lookup bench/f256 bench/zero)
=> nil
```

```rbel id=echo-scale-first-512 example calls=5
(id (bench/lookup bench/r512 bench/one) (car bench/r512))
=> t
```

```rbel id=echo-scale-missing-512 example calls=1
(bench/lookup bench/r512 bench/zero)
=> nil
```

```rbel id=echo-scale-last-512 example calls=1
(id (bench/lookup bench/r512 bench/n512) bench/end512)
=> t
```

```rbel id=echo-fixed-miss-512 example calls=3
(bench/lookup bench/f512 bench/zero)
=> nil
```

```rbel id=echo-duplicate-first example calls=1
(id (bench/lookup bench/f8 bench/one) (car bench/f8))
=> t
```

```rbel id=echo-large-key-miss-256 example calls=1
(bench/lookup bench/big bench/zero)
=> nil
```

```rbel id=echo-symbol-miss-256 example calls=1
(bench/lookup bench/symbols 'absent)
=> nil
```

```rbel id=echo-false-miss-256 example calls=1
(bel/find (fn (row) nil) bench/r256)
=> nil
```

```rbel id=echo-captured-miss-256 example calls=1
(bench/captured bench/r256 bench/global)
=> nil
```

```rbel id=echo-global-miss-256 example calls=1
(bench/uncaptured bench/r256 bench/global)
=> nil
```

```rbel id=echo-integer-eq-8 example calls=20
(= bench/n8 bench/zero)
=> nil
```

```rbel id=echo-key-eq-8 example calls=20
(= (car bench/end8) bench/global)
=> nil
```

```rbel id=echo-integer-eq-32 example calls=20
(= bench/n32 bench/zero)
=> nil
```

```rbel id=echo-key-eq-32 example calls=20
(= (car bench/end32) bench/global)
=> nil
```

```rbel id=echo-integer-eq-128 example calls=20
(= bench/n128 bench/zero)
=> nil
```

```rbel id=echo-key-eq-128 example calls=20
(= (car bench/end128) bench/global)
=> nil
```

```rbel id=echo-integer-eq-256 example calls=20
(= bench/n256 bench/zero)
=> nil
```

```rbel id=echo-key-eq-256 example calls=20
(= (car bench/end256) bench/global)
=> nil
```

```rbel id=echo-integer-eq-512 example calls=20
(= bench/n512 bench/zero)
=> nil
```

```rbel id=echo-key-eq-512 example calls=20
(= (car bench/end512) bench/global)
=> nil
```

## Recompute the same integer for each row

Compare these with fixed-miss-256 and large-key-miss-256, which reuse
one value. Construction happens before timing. The evaluator may share
representations internally.

```rbel id=echo-recomputed-small-miss-256 example
(bench/lookup bench/fresh-small bench/zero)
=> nil
```

```rbel id=echo-recomputed-large-miss-256 example
(bench/lookup bench/fresh-large bench/zero)
=> nil
```

## Predicate dispatch

Use the same key and row in both closures. Prepare the closure before
timing so this comparison excludes construction and traversal.

```rbel code
(set bench/row (car bench/r256)
     bench/pred-captured (let key bench/global (fn (row) (= (car row) key)))
     bench/pred-global (fn (row) (= (car row) bench/global))
     bench/pred-false (fn (row) nil))
```

```rbel id=echo-predicate-false example calls=100
(bench/pred-false bench/row)
=> nil
```

```rbel id=echo-predicate-captured example calls=100
(bench/pred-captured bench/row)
=> nil
```

```rbel id=echo-predicate-global example calls=100
(bench/pred-global bench/row)
=> nil
```
