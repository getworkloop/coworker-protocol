# RBel microsecond benchmarks

These cases cover short walks, small allocations and computations, and loaded Bel calls with bounded work. The current target is below 1 ms. The runner reports in microseconds. See also the [prepared graph microbenchmarks](benchmark-graph-micro.rbel.md).

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 0-micro` from the repository root.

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

## Ordinary macro expansion

Build the expansion for a prepared two-operand call to the live bootstrap
`and` transformer. Resolving the descriptor and reading the operands happen
before timing.

```rbel id=private-and-transformer-two example timing=closure calls=10000
((car (cdr (cdr and))) 'first 'second)
=> (if first (and second))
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

## Prepared bootstrap map

Apply `car` to two prepared pairs, assembling the result list through the private VM.

```rbel id=bootstrap-map-car-two example timing=closure calls=2000
((rbel-closure (f xs) (map f xs)) car (quote ((a) (b))))
=> (a b)
```

## Public append of eight items

Copy eight pairs onto a dotted tail through public evaluation.

```rbel id=bel-append-eight example
(append '(a b c d e f g h) 'last)
=> (a b c d e f g h . last)
```

## Appending a 512-cell prefix

Prepare a 512-cell prefix and a one-cell tail. Time one private Bel
append through the bootstrap evaluator. The expected list checks the
full copy, and the focused runtime tests check final-tail identity.
This case targets below 1 ms.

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

```rbel id=append-prefix-512-long example timing=closure calls=1000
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

The variadic `cons` case prepends two values. The nested pattern binds the host and port and collects the rest.

```rbel id=launch-cons-list example calls=10
(cons 'red 'green '(blue gold silver))
=> (red green blue gold silver)
```

```rbel id=launch-destructure example calls=10
(let ((host port) . tags) '((local 80) ready)
  (list host port tags))
=> (local 80 (ready))
```

## Read one checked example

The prepared input exercises the Bel reader and checks the source span, parsed form, expectation, and unread tail.

```rbel id=bel-reader-checked-example example timing=closure calls=10
((rbel-closure (source) (rbel/repl-read 'example source)) "'ready => ready")
=> (ok ((("'ready => ready" (quote ready) (equal ready))) nil))
```

## Late association-list hits

Search to the last row of a 16-entry list with identity and with the default structural comparator.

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

These [Bel reference examples](bel.rbel.md) exercise a two-list map, a captured search predicate, and a nested assignment into a fresh list.

```rbel id=bel-map-two-lists example
(map cons '(a b c) '(1 2))
=> ((a . 1) (b . 2))
```

```rbel id=bel-find-closure-predicate example
(find [= (car _) \a] '("pear" "apple" "grape"))
=> "apple"
```

```rbel id=bel-set-generalized-place example
(let x (list 'a 'b 'c)
  (set (cadr x) 'z)
  x)
=> (a z c)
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
the Dungeon lock and error bindings and target below 1 ms.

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

```rbel id=bel-add-fractions-long example calls=1000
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
case must complete in less than 1 ms.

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
This case targets below 1 ms.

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
and the dynamic lock and error handler scopes.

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
the graph uses its own stored values. The expectation uses the public numeric representation because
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
case and targets below 1 ms. Canonical numeric forms avoid numeric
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
function and dynamic wrapper, checking all three values.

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
reading it and checks both observed values.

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
