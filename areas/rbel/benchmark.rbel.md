# RBel benchmarks

Each example supplies the expression and expected result for a benchmark. The runner discovers active examples by their fence IDs. Use `--benchmark <file>` on an optimized RBel executable to run one sample of every example.

## Cold startup

Measure from launching an already-built RBel executable to its exit after loading the bootstrap and evaluating one expression. Use a fresh process for each sample. This captures startup and evaluation with the same generated image as the repository launcher.

```rbel id=cold-startup example timing=cold
(id 'ready 'ready)
=> t
```

## Repeated bootstrap closure calls

Create one bootstrap closure and prepare its arguments before starting the clock. Call it 100,000 times in the same evaluator. Time the batch and report elapsed time per call. This targets the explicit host-call path that the first VM can lower.

```rbel id=bootstrap-closure-calls example timing=closure calls=100000
((rbel-closure (args) (rbel-host-call car args)) (quote ((result))))
=> result
```

## Nested bootstrap arguments

Keep 384 pending calls to `id` while a bootstrap closure walks a list.
The runner prepares the closure and list, then checks the result before timing.

```rbel id=bootstrap-nested-arguments example timing=closure calls=100
((rbel-closure (self items)
   (rbel-branch items (id t (self self (cdr items))) t))
 (rbel-closure (self items)
   (rbel-branch items (id t (self self (cdr items))) t))
 (quote (
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil
        nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil)))
=> t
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

## Bel list traversal

Walk to the last element of a quoted list through the public Bel evaluator.
The lists contain 8, 16, or 32 elements. The runner parses each list and
checks the result before timing three walks over that same input.

```rbel code
(def benchmark-last (items)
  (if (cdr items)
      (benchmark-last (cdr items))
      (car items)))
```

```rbel id=bel-list-traversal-8 example calls=3
(benchmark-last '(a a a a a a a target))
=> target
```

```rbel id=bel-list-traversal-16 example calls=3
(benchmark-last '(a a a a a a a a a a a a a a a target))
=> target
```

```rbel id=bel-list-traversal-32 example calls=3
(benchmark-last '(a a a a a a a a a a a a a a a a
                    a a a a a a a a a a a a a a a target))
=> target
```

## Bel list allocation

Build a fresh list of singleton lists on each call and discard the result.

```rbel id=bel-list-allocation example calls=5
(join (join 'a nil) (join (join 'b nil) nil))
=> ((a) (b))
```

## Appending an eight-item list

Copy eight pairs onto a dotted tail through the public evaluator.

```rbel id=bel-append-eight example
(append '(a b c d e f g h) 'last)
=> (a b c d e f g h . last)
```

Time the same copy inside the bootstrap runtime with the arguments already
prepared. The evaluator uses this operation when constructing fresh lists.

```rbel id=runtime-append-eight example timing=closure calls=1000
((rbel-closure (items tail) (append items tail))
 (quote (a b c d e f g h)) (quote last))
=> (a b c d e f g h . last)
```

## Bel string concatenation

Concatenate two character lists by reversing the prefix, then prepending
its characters to the suffix in the original order. The two cases keep
the suffix fixed and vary the prefix from 5 to 25 characters.

```rbel code
(def benchmark-reverse-onto (items tail)
  (if items
      (benchmark-reverse-onto (cdr items) (join (car items) tail))
      tail))

(def benchmark-concatenate (prefix suffix)
  (benchmark-reverse-onto (benchmark-reverse-onto prefix nil) suffix))
```

```rbel id=bel-string-concatenation-5 example
(benchmark-concatenate "abcde" " tail")
=> "abcde tail"
```

```rbel id=bel-string-concatenation-25 example
(benchmark-concatenate "abcdefghijklmnopqrstuvwxy" " tail")
=> "abcdefghijklmnopqrstuvwxy tail"
```

## Bel launch examples

These cases come from the [launch examples](examples.rbel.md). Each sample
repeats the prepared expression ten times in the loaded evaluator.

Variadic `cons` prepends two values to an existing tail. The result checks
that the elements appear in order.

```rbel id=launch-cons-list example calls=10
(cons 'red 'green '(blue gold silver))
=> (red green blue gold silver)
```

The nested pattern binds two fields from the first item and collects the
remaining items in `tags`.

```rbel id=launch-destructure example calls=10
(let ((host port) . tags) '((local 80) ready)
  (list host port tags))
=> (local 80 (ready))
```

`apply` passes a prepared list of operands to `or`. The second operand
supplies the result after the first evaluates to nil.

```rbel id=launch-apply-or example calls=10
(apply or '(nil t))
=> t
```

## REPL example pastes

A large paste previously rescanned and copied the unread tail for each example.
Measure source span tracking and expectation lookahead on a batch of 2,000
examples.

```rbel id=repl-example-paste example timing=repl-reader lines=2000 calls=10
"ready => ready"
=> ready
```

The Bel reader validates examples for a full submission. Time one checked
example through that reader with the input already prepared. The expected
result checks the source span, parsed form, expectation, and unread tail.

```rbel id=bel-reader-checked-example example timing=closure calls=10
((rbel-closure (source) (rbel/repl-read 'example source)) "'ready => ready")
=> (ok ((("'ready => ready" (quote ready) (equal ready))) nil))
```

The final case measures a complete submission of 256 checked examples,
including validation, evaluation, and transcript assembly.

```rbel id=repl-checked-submission example timing=repl-submit lines=256
"'ready => ready"
=> t
```

A single checked example measures the fixed cost of the same submission path.

```rbel id=repl-checked-single example timing=repl-submit lines=1
"'ready => ready"
=> t
```

## Association-list lookup

Find a key in a prepared list of 16 entries through the public evaluator.
Compare an early hit with a late hit using identity, then repeat the late
hit using default structural equality.

```rbel id=public-get-first-id example
(get 'first '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)) id)
=> (first . first-value)
```

```rbel id=public-get-last-id example
(get 'last '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)) id)
=> (last . last-value)
```

```rbel id=public-get-last-default example
(get 'last '((first . first-value) (key1 . key1-value) (key2 . key2-value) (key3 . key3-value)
        (key4 . key4-value) (key5 . key5-value) (key6 . key6-value) (key7 . key7-value)
        (key8 . key8-value) (key9 . key9-value) (key10 . key10-value) (key11 . key11-value)
        (key12 . key12-value) (key13 . key13-value) (key14 . key14-value) (last . last-value)))
=> (last . last-value)
```

## Public Bel evaluator examples

These cases exercise the public Bel evaluator with inputs from the
[Bel reference examples](bel.rbel.md).

Multi-list `map` stops at the shortest list.

```rbel id=bel-map-two-lists example
(map cons '(a b c) '(1 2))
=> ((a . 1) (b . 2))
```

`find` calls a Bel predicate for each candidate through the first match.

```rbel id=bel-find-closure-predicate example
(find [= (car _) \a] '("pear" "apple" "grape"))
=> "apple"
```

Assignment resolves a nested list location before changing it. Each invocation
creates a fresh list so the expectation check and timed run see the same input.

```rbel id=bel-set-generalized-place example
(let x (list 'a 'b 'c)
  (set (cadr x) 'z)
  x)
=> (a z c)
```

The first nonlocal exit invokes a continuation through a dynamic binding.
The second uses the public `catch` and `throw` macros.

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

The [slow benchmark document](benchmark-slow.rbel.md) covers public arithmetic
and reading separately.

## Sampling

When comparing revisions, use the same machine, optimized build profile, inputs, and iteration counts. Take five samples and report the median and range for each ID. Build before timing. Check the expected result outside the timed region for the batched workloads. Keep the full test-suite timing as an end-to-end check alongside these examples. The suite runs the language correctness cases in [tests.rbel.md](tests.rbel.md) as well as the Rust tests.

## Benchmark runner

From the repository development shell, run `./coworkers/rbel-bootstrap/bench.sh`.
The launcher runs the shell block below from the repository root. It builds one
optimized CLI and test binary and takes five samples of each workload.
Example results are reported in seconds per operation.

```sh benchmark-runner
set -eu
build_dir=$(mktemp -d)
trap 'rm -f "$build_dir/rbel" "$build_dir/tests" "$build_dir/suite.times" "$build_dir/examples.times"; rmdir "$build_dir"' EXIT
trap 'exit 1' HUP INT TERM

./coworkers/rbel-bootstrap/build.sh "$build_dir/tests" --test
./coworkers/rbel-bootstrap/build.sh "$build_dir/rbel"

printf 'Five optimized suite runs (seconds, excluding compilation)\n'
for run in 1 2 3 4 5; do
    if ! output=$("$build_dir/tests"); then
        printf '%s\n' "$output" >&2
        exit 1
    fi
    seconds=$(printf '%s\n' "$output" | awk '/^test result: ok\./ { sub(/s$/, "", $NF); print $NF }')
    case "$seconds" in
        ''|*[!0-9.]*) printf 'Could not read test duration\n' >&2; exit 1 ;;
    esac
    printf 'Run %s: %s s\n' "$run" "$seconds"
    printf '%s\n' "$seconds" >> "$build_dir/suite.times"
done

LC_ALL=C sort -n "$build_dir/suite.times" | awk '
    NR == 1 { min = $0 }
    NR == 3 { median = $0 }
    NR == 5 { printf "Suite median %s s (range %s–%s s)\n", median, min, $0 }
'

doc=areas/rbel/benchmark.rbel.md
for run in 1 2 3 4 5; do
    "$build_dir/rbel" --benchmark "$doc" >> "$build_dir/examples.times"
done

LC_ALL=C sort -k1,1 -k2,2n "$build_dir/examples.times" | awk '
    $1 != id { id = $1; count = 0; min = $2 }
    ++count == 3 { median = $2 }
    count == 5 { printf "%s median %s s/op (range %s–%s s/op)\n", id, median, min, $2 }
'
```
