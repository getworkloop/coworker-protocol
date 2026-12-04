# RBel benchmarks by latency target

Use the median of five samples on the same machine. The runner reports the median and range in milliseconds per operation. The 1 ms and 20 ms tiers flag medians above target and allow buffers of 1 ms and 5 ms, respectively. Timing labels are informational. Each workload keeps its assigned tier across runs.

| Expected time | Workloads | Run from the repository root |
| --- | --- | --- |
| 1 ms target (+1 ms buffer) | Warm evaluator, reader, printer and [prepared graph lookup](benchmark-graph.rbel.md) | `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 1ms` |
| 20 ms target (+5 ms buffer) | [Fresh native CLI invocations and two complete Dungeon moves](benchmark-slow.rbel.md) | `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 20ms` |
| Over 20 ms | [Real REPL startup and adventure load](benchmark-workflows.md) | `direnv exec . ./coworkers/rbel-bootstrap/bench.sh over-20ms` |

Run all three with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh all`. Running the script without arguments also builds and times the optimized correctness suite. For a single document sample, use `./coworkers/bin/rbel --benchmark <file>`; its output is in seconds per operation.

## Under 1 ms

The following benchmarks run in an initialized evaluator.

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

## Prepared bootstrap list calls

Prepare each callback and its input once. The timed calls use the private VM
entry point observed in the Dungeon moves. `some` searches a one-item list
with `no`, `reduce` folds two items with `join`, and `map` applies `car` to
both elements of a list of pairs.

```rbel id=bootstrap-some-no-one example timing=closure calls=2000
((rbel-closure (f xs) (some f xs)) no (quote ((a))))
=> nil
```

```rbel id=bootstrap-reduce-join-two example timing=closure calls=2000
((rbel-closure (f xs) (reduce f xs)) join (quote (a b)))
=> (a . b)
```

```rbel id=bootstrap-map-car-two example timing=closure calls=2000
((rbel-closure (f xs) (map f xs)) car (quote ((a) (b))))
=> (a b)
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

## Appending a 512-cell prefix

Prepare a 512-cell prefix and a one-cell tail. Time one private Bel
append through the bootstrap evaluator. The expected list checks the
full copy, and the focused runtime tests check final-tail identity.
This case independently targets 1 ms.

```rbel id=append-prefix-512 example timing=closure calls=3
(append '(
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  ) '(tail))
=> (
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  item item item item item item item item item item item item item item item item
  tail)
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

## Public numeric comparison

Read the operands during setup so the two cases time comparison. These
benchmarks pair the [Bel reference ratio example](bel.rbel.md)
with a whole-number comparison.

```rbel code
(set bench-integer-left (read '("3")))
(set bench-integer-right (read '("2")))
(set bench-ratio-left (read '("3/4")))
(set bench-ratio-right (read '("2/3")))
```

```rbel id=bel-compare-integers example
(> bench-integer-left bench-integer-right)
=> t
```

```rbel id=bel-compare-ratios example
(> bench-ratio-left bench-ratio-right)
=> t
```

## Dungeon checkpoint comparisons

Prepare the stored record version 5 and the live checkpoint 18 captured
after the two Dungeon moves. The range case shares the checkpoint value
with latest, matching the live call. Both public comparisons run under
the Dungeon lock and error bindings and independently target 1 ms.

```rbel code
(set bench/record-version (lit num (+ (t t t t t) (t)) (+ nil (t)))
     bench/checkpoint (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
     bench/latest-checkpoint bench/checkpoint
     bench/checkpoint-zero (lit num (+ nil (t)) (+ nil (t))))
```

```rbel id=dungeon-record-version-lte-checkpoint example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (<= bench/record-version bench/checkpoint)))
=> t
```

```rbel id=dungeon-checkpoint-range example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (<= bench/checkpoint-zero bench/checkpoint bench/latest-checkpoint)))
=> t
```

## Public addition and division

Prepare the operands before timing. The result expectations use the
underlying Bel number representation because the benchmark reader does
not parse numeric shorthand.

```rbel code
(set bench-add-eight (read '("8"))
     bench-add-five (read '("5"))
     bench-add-decimal (read '(".05"))
     bench-divide-nineteen (read '("19"))
     bench-divide-twenty (read '("20")))
```

```rbel id=bel-add-integers example
(+ bench-add-eight bench-add-five)
=> (lit num (+ (t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=bel-add-fractions example
(+ bench-add-decimal (/ bench-divide-nineteen bench-divide-twenty))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

## Public sorting

Compare sorting five whole numbers with sorting four lists by descending
length. The length sort checks that ties retain their original order.

```rbel code
(set bench-sort-integers (read '("(5 1 3 2 4)")))
```

```rbel id=bel-sort-integers example
(sort < bench-sort-integers)
=> ((lit num (+ (t) (t)) (+ nil (t)))
    (lit num (+ (t t) (t)) (+ nil (t)))
    (lit num (+ (t t t) (t)) (+ nil (t)))
    (lit num (+ (t t t t) (t)) (+ nil (t)))
    (lit num (+ (t t t t t) (t)) (+ nil (t))))
```

```rbel id=bel-sort-by-length example
(sort (of > len) '((a b) (c) (d e) (f)))
=> ((a b) (d e) (c) (f))
```

## Public text operations

Remove later instances of each character and split text at whitespace.

```rbel id=bel-dedup-characters example
(dedup "abracadabra")
=> "abrcd"
```

```rbel id=bel-tokenize-words example
(tokens "the age of the essay")
=> ("the" "age" "of" "the" "essay")
```

## Public Bel reader

Read one bracket shorthand expression from a fresh in-memory queue.
Bel consumes the queue during each invocation. The expected result checks
the anonymous function and quoted argument.

```rbel id=bel-read-bracket-shorthand example
(read (list "[cons _ 'b]"))
=> (fn (_) (cons _ (quote b)))
```

## Public random sampling

Evaluate `(nof 10 (rand 10))` using the numeric value prepared in setup.
The result varies, so the fence checks that evaluation reaches the final
expression.

```rbel code
(set bench-random-ten (read '("10")))
```

```rbel id=bel-nof-rand-ten example
(do (nof bench-random-ten (rand bench-random-ten))
    t)
=> t
```

## Numeric dispatch, formatting, and decimal input

The dispatch case uses a prepared integer and checks the same four
predicates as the simple printer. The formatting cases send prepared Bel
numbers through the normal CLI formatter, with no stream write in the
timed region. The decimal reader case parses one short source string in a
loaded evaluator. The runner checks each expected result before timing.

```rbel id=bel-pcase-number example timing=eval calls=3
(pcase (lit num (+ (t) (t)) (+ nil (t)))
  symbol 'symbol
  char 'character
  stream 'stream
  number 'number
  'unknown)
=> number
```

```rbel id=bel-format-integer example timing=format
(lit num (+ (t) (t)) (+ nil (t)))
=> "1"
```

```rbel id=bel-format-fraction example timing=format
(lit num (+ (t t t) (t t)) (+ nil (t)))
=> "3/2"
```

```rbel id=bel-read-decimal example timing=read-one
"1.5"
=> (lit num (+ (t t t) (t t)) (+ nil (t)))
```

## Dungeon Crawler printing

Format the prepared door narration through the same printer used by the
REPL. The expected text includes the surrounding quotes, the line break,
and the newline before the closing quote.

```rbel id=dungeon-format-multiline-narration example timing=format
"The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
"
=> "\"The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
\""
```

Serialize the prepared door turn's Roller request ID using public `prs`.
The argument includes the parent response at checkpoint 6, Roller, the
number of sides, and the seed. Prepare that list in a code block so the
ordinary Bel reader constructs the numeric literals before timing.

```rbel code
(set bench-dungeon-roller-input '((dungeon-crawler response 6) roller 20 7))
```

```rbel id=dungeon-prs-roller-request-id example
(prs bench-dungeon-roller-input)
=> "((dungeon-crawler response 6) roller 20 7)"
```

## Updating an association list

Replace one existing entry in an eight-row list. Run the same update under
the dynamic lock and error handler found on the Dungeon move path. Each
case must meet the 1 ms target independently.

```rbel code
(set bench-put-rows '((a . z) (b . z) (c . z) (d . z) (e . z) (f . z) (g . z) (h . z)))
```

```rbel id=bel-put-eight example calls=10
(put 'd 'v bench-put-rows)
=> ((d . v) (a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

```rbel id=bel-put-eight-dynamic example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (put 'd 'v bench-put-rows)))
=> ((d . v) (a . z) (b . z) (c . z) (e . z) (f . z) (g . z) (h . z))
```

Prepare the exact PG `put` comparator once, capturing `=` as `f` before
starting the clock. Time one matching comparison under the same dynamic
lock and error handler; each call includes `car`, the captured equality
call, and the dynamic bindings, but excludes comparator construction.
This case independently targets 1 ms.

```rbel code
(set bench-put-comparator (let f = (fn (x y) (f (car x) y))))
```

```rbel id=bel-put-comparator-dynamic example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (bench-put-comparator '(d . z) 'd)))
=> t
```

Prepare `rem`'s `[no (f _ x)]` predicate once with lexical `f` bound to
`bench-put-comparator` and `x` bound to `'d`, along with a singleton row,
before starting the clock. The row is accepted because its key is `'a`.
Each call includes `keep`, one predicate call, construction of the result,
and the dynamic lock and error handler scopes. This case independently
targets 1 ms.

```rbel code
(set bench-rem-predicate (let f bench-put-comparator (let x 'd [no (f _ x)])))
(set bench-keep-row '((a . z)))
```

```rbel id=bel-keep-rem-predicate-dynamic example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (keep bench-rem-predicate bench-keep-row)))
=> ((a . z))
```

## Length under dynamic bindings

Prepare an eight-item spine before timing and call the public `len` under the
same lock and error bindings as the conversation-length check. `len` traverses
the spine without inspecting its elements. The symbols are prepared inputs;
this case does not claim to reproduce the graph's exact values. It independently
targets 1 ms. The expectation uses the public numeric representation because
the benchmark reader does not parse numeric shorthand.

```rbel code
(set bench/refs '(message-a message-b message-c message-d message-e message-f message-g message-h))
```

```rbel id=len-eight-symbols-dynamic example calls=10
(dyn lock t (dyn err (fn (message) 'caught) (len bench/refs)))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

## Increment under dynamic bindings

Isolate the public arithmetic step used while computing length. The input seven becomes
eight for the live conversation check; thirty-one becomes thirty-two
for the longer-list control. Prepare both numeric inputs before timing. Each
call includes the same dynamic lock and returning error handler as the length
case and independently targets 1 ms. Canonical numeric forms avoid numeric
shorthand in the benchmark reader.

```rbel code
(set bench/inc-seven (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
     bench/inc-thirty-one (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
```

```rbel id=increment-seven-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (inc bench/inc-seven)))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=increment-thirty-one-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (inc bench/inc-thirty-one)))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

## Three sequential bindings through a loaded function

Each later binding reads the preceding binding. Time the ordinary loaded
function and dynamic wrapper, checking all three values. This case independently
targets 1 ms.

```rbel code
(def bench/pure-withs (value)
  (withs (first value observed first second observed)
    (list first observed second)))
```

```rbel id=pure-loaded-withs-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/pure-withs 'gm)))
=> (gm gm gm)
```

## Two writes through loaded functions

Time both writes and the intervening read as one operation. Each call writes the owner before reading it, then replaces it with the status.

```rbel code
(set bench/fields '((status ready) (owner gm))
     bench/destination (list 'unset))

(def bench/read-field (record key)
  (let entry (get key record)
    (if entry (cadr entry) (err 'missing))))

(def bench/store-field (destination record key)
  (xar destination (bench/read-field record key)))

(def bench/store-twice (destination record)
  (let first (bench/store-field destination record 'owner)
    (let observed (car destination)
      (let second (bench/store-field destination record 'status)
        (list observed (car destination))))))
```

```rbel id=loaded-sequential-writes example calls=10
(bench/store-twice bench/destination bench/fields)
=> (gm ready)
```

## Loaded mutation and sequencing

Prepare the destination and writer before timing. The single-call case isolates an ordinary loaded function boundary around one mutation. The sequence adds a second writer call and an intervening read with the same dynamic lock and error handler, using literal values to isolate sequencing from field lookup.

```rbel code
(def bench/store-value (destination value)
  (xar destination value))
```

```rbel id=loaded-writer-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught)
  (bench/store-value bench/destination 'gm)))
=> gm
```

```rbel id=loaded-two-writes-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught)
  (let first (bench/store-value bench/destination 'gm)
    (let observed (car bench/destination)
      (let second (bench/store-value bench/destination 'ready)
        (list observed (car bench/destination)))))))
=> (gm ready)
```

The following loaded function uses three sequential `withs` bindings for the
same two writes and intervening read. Each call replaces the destination before
reading it and checks both observed values. It independently targets 1 ms.

```rbel code
(def bench/writes-withs (destination)
  (withs (first (bench/store-value destination 'gm)
          observed (car destination)
          second (bench/store-value destination 'ready))
    (list observed (car destination))))
```

```rbel id=loaded-two-writes-withs-dynamic example calls=100
(dyn lock t (dyn err (fn (message) 'caught) (bench/writes-withs bench/destination)))
=> (gm ready)
```

## Sampling

When comparing revisions, use the same machine, optimized build profile, inputs, and iteration counts. Take five samples and report the median and range for each ID. Build before timing. Check the expected result outside the timed region for the batched workloads. Keep the full test-suite timing as an end-to-end check alongside these examples. The suite runs the language correctness cases in [tests.rbel.md](tests.rbel.md) as well as the Rust tests.

## Benchmark runner

The shell entry point executes this block from the repository root.

```sh benchmark-runner
set -eu
case "$#:${1-}" in
    0:) tier=all; run_tests=yes ;;
    1:all|1:1ms|1:20ms|1:over-20ms) tier=$1; run_tests=no ;;
    *) echo 'usage: bench.sh [all|1ms|20ms|over-20ms]' >&2; exit 2 ;;
esac
build_dir=$(mktemp -d)
trap 'rm -rf -- "$build_dir"' EXIT
trap 'exit 1' HUP INT TERM

binary=./coworkers/bin/rbel
if [ "$run_tests" = yes ]; then
    ./coworkers/rbel-bootstrap/build.sh "$build_dir/tests" --test
    ./coworkers/rbel-bootstrap/build.sh "$build_dir/rbel"
    binary="$build_dir/rbel"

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
fi

driver=projects/cwp-launch/repro-dungeon-repl.py
if [ "$tier" != 1ms ]; then
    python3 "$driver" "$build_dir/prime.json" >/dev/null
fi

for run in 1 2 3 4 5; do
    if [ "$tier" = all ] || [ "$tier" = 1ms ]; then
        "$binary" --benchmark areas/rbel/benchmark.rbel.md >> "$build_dir/1ms"
        "$binary" --benchmark areas/rbel/benchmark-graph.rbel.md >> "$build_dir/1ms"
    fi
    if [ "$tier" = all ] || [ "$tier" = 20ms ]; then
        "$binary" --benchmark areas/rbel/benchmark-slow.rbel.md >> "$build_dir/20ms"
    fi
    if [ "$tier" != 1ms ]; then
        python3 "$driver" "$build_dir/run.json" >/dev/null
        python3 - "$build_dir" "$tier" <<'PYTHON'
import json
import sys
from pathlib import Path

directory = Path(sys.argv[1])
result = json.loads((directory / "run.json").read_text())
if not result["completed"] or result["provider_calls"]:
    sys.exit("Dungeon REPL run failed")
tiers = {"startup": "over-20ms", "load_prepared_adventure": "over-20ms",
         "examine_bell": "20ms", "leave_crypt": "20ms"}
for record in result["phases"]:
    name = record["phase"]
    target = tiers[name]
    if sys.argv[2] in ("all", target):
        with (directory / target).open("a") as output:
            print(name, record["elapsed_seconds"], file=output)
PYTHON
    fi
done

for target in 1ms 20ms over-20ms; do
    [ -f "$build_dir/$target" ] || continue
    printf '\nTarget tier %s (median and range, ms/op)\n' "$target"
    LC_ALL=C sort -k1,1 -k2,2n "$build_dir/$target" | awk -v target="$target" '
        function classify(seconds, limit, buffer) {
            return seconds <= limit ? "meets target" : (seconds <= limit + buffer ? "uses buffer" : "exceeds buffer")
        }
        $1 != id { id = $1; count = 0; min = $2 }
        ++count == 3 { median = $2 }
        count == 5 {
            label = ""
            if (target == "1ms") {
                label = " [" classify(median, 0.001, 0.001) "]"
            } else if (target == "20ms") {
                label = " [" classify(median, 0.020, 0.005) "]"
            }
            printf "%s %.6f (%.6f–%.6f)%s\n", id, median*1000, min*1000, $2*1000, label
        }
    '
done
```
