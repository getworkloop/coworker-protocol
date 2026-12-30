# Bel expressions

## Namespace symbols and inequality

Quoted references retain their spelling, including within a predicate.
The example marker still compares the result.

```rbel example=namespace-reference-data
(map '(~task ~planning/task ~@/types/task ~tracks) symbol-to-text)
=> ("~task" "~planning/task" "~@/types/task" "~tracks")

(identical? (second '(ref ~coworker)) (text-to-symbol "~coworker"))
=> t

(identical? (first '(!= status (constant done))) (text-to-symbol "!="))
=> t

'~task ~=> "~task"
```

Inequality negates the comparison of all arguments, including nested lists.

```rbel example=inequality-function
(!= '(ref ~task) (list 'ref '~task))
=> nil

(!= '(ref ~task) '(ref ~coworker))
=> t

(let different? != (different? 1 1 2))
=> t

(apply != '(done done))
=> nil
```

## Branches and bindings

`try` evaluates its input once in the outer scope. The result binding
is local to the selected branch.

```rbel example=try-binds-result-once
(let result 'outer
  (let visits nil
    (list (try result (do (set visits (bel/join result visits)) nil)
               (bel/err 'wrong-branch) (list 'ok result))
          visits result)))
=> ((ok nil) (outer) outer)
```

An error payload can itself be `nil`. An error in the handler reaches
the outer `try`.

```rbel example=try-handles-errors
(try result (bel/err nil) (list 'error result) (bel/err 'wrong-branch))
=> (error nil)

(try outer (try inner (bel/err 'missing) (bel/err (list 'wrapped inner)) 'unexpected)
     outer 'unexpected)
=> (wrapped missing)

(try result (bel/err 'failed) result)
=> failed

(try result 42 'unexpected)
=> nil
```

An empty `if` returns `nil`. A false test skips its branch and takes the fallback.

```rbel example=if-skips-false-branch
(if)
=> nil

(if nil (bel/err 'unexpected) 'fallback)
=> fallback
```

The selected branch calls a closure that captures `x` and collects the
remaining arguments in order. The fallback would raise an error.

```rbel example=if-calls-closure-with-rest-arguments
(let x 'captured
  (if t ((fn (y . rest) (bel/join x rest)) 'ignored 'first 'second)
      (bel/err 'unexpected)))
=> (captured first second)
```

A nested parameter pattern binds the element inside the argument list.

```rbel example=destructure-nested-parameter
((fn ((x)) x) '(value))
=> value
```

Quoting a dotted pair preserves both symbols even when `cdr` is shadowed.

```rbel example=quote-preserves-dotted-pair
(let cdr 'shadowed (quote (unbound . tail)))
=> (unbound . tail)
```

## Assignment

Each assignment sees the preceding write. The last value becomes the result.

```rbel example=set-writes-in-order
(set order-first 'value order-second order-first)
=> value

(list order-first order-second)
=> (value value)
```

Public Bel assigns `t` to a final target without a value.

```rbel example=set-defaults-last-value-to-true
(set explicit 'value implicit)
=> t

(list explicit implicit)
=> (value t)
```

A literal `nil` has no writable location.

```rbel example=set-rejects-nil-target
(bel/eif msg (set nil 'wrong) msg 'unexpected)
=> unfindable
```

## Call and syntax errors

Each `eif` returns the error payload or `unexpected` if the call succeeds.

An unbound function reports its name.

```rbel example=call-reports-unbound-function
(bel/eif msg (unknown nil) msg 'unexpected)
=> (unboundb unknown)
```

A unary function distinguishes missing arguments from extra ones.

```rbel example=call-checks-argument-count
(bel/eif msg (bel/no) msg 'unexpected)
=> underargs

(bel/eif msg (bel/no nil nil) msg 'unexpected)
=> overargs
```

A literal cannot serve as a parameter pattern, even after a valid parameter.

```rbel example=fn-rejects-literal-parameters
(bel/eif msg ((fn (lit x) x) 'a 'b) msg 'unexpected)
=> literal-parm

(bel/eif msg ((fn (x lit y) y) 'a 'b 'c) msg 'unexpected)
=> literal-parm
```

A function definition needs a parameter list.

```rbel example=fn-requires-parameters
(bel/eif msg (fn) msg 'unexpected)
=> underargs
```

A comma needs an enclosing backquote.

```rbel example=comma-requires-backquote
(bel/eif msg (comma (quote a)) msg 'unexpected)
=> comma-outside-backquote
```

A quotation takes exactly one operand.

```rbel example=quote-requires-one-operand
(bel/eif msg (quote) msg 'unexpected)
=> bad-form

(bel/eif msg (quote a b) msg 'unexpected)
=> bad-form
```
