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
