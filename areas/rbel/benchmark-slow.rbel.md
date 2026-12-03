# Slow RBel benchmarks

From the repository root, run these cases separately from the regular suite.

```sh
direnv exec . ./coworkers/bin/rbel --benchmark areas/rbel/benchmark-slow.rbel.md
```

The runner reports seconds per operation. For a comparison, use five samples
and report the median and range.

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

## Piped standard input

These native cases run one `rbel --eval` expression in a fresh process.
Each child receives the same input, `a` followed by a newline, on a pipe.
The reported wall-clock time includes process startup, stream reading and
printing. The runner checks the printed result after timing.

```rbel id=bel-stdin-rdc example timing=stdin input=a
(rdc)
=> \a
```

```rbel id=bel-stdin-peek example timing=stdin input=a
(peek)
=> \a
```

```rbel id=bel-stdin-read example timing=stdin input=a
(read)
=> a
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

## Numeric CLI output

Measure fresh CLI invocations from process launch through reading,
evaluation, and printing. The runner compares the exact output bytes
after timing.

```rbel id=cold-print-integer example timing=cold-text
1
=> "1"
```

```rbel id=cold-add-and-print example timing=cold-text
(+ 1 1)
=> "2"
```

```rbel id=cold-read-and-print-decimal example timing=cold-text
1.5
=> "3/2"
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
