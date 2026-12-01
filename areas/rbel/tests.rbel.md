# Bel language tests

The Rust test harness evaluates these examples with both a plain and a library-backed evaluator. Each run starts fresh.

## Values and calls

Literal values evaluate to themselves.

```rbel example=literals
t
=> t

nil
=> nil

\a
=> \a
```

Function calls evaluate their arguments before calling the function. The nested call passes the result of `no` to `atom`.

```rbel example=function-calls
(no nil)
=> t

(no 'a)
=> nil

(atom '(a))
=> nil

(atom (no nil))
=> t
```

`apply` passes the elements of its final list as arguments. It can also be bound to a local name and called through that binding.

```rbel example=apply
(apply (fn args args) '(a b))
=> (a b)

(apply (fn args args) 'a 'b '(c d))
=> (a b c d)

(apply (fn args args) nil)
=> nil

(let call apply (call join 'a '(b)))
=> (a . b)
```

An omitted optional parameter uses its default. An explicit `nil` supplies a value and skips the default expression.

```rbel example=parameter-binding
((fn ((x . y) (o z x)) (list x y z)) '(a . b))
=> (a b a)

((fn ((x . y) (o z (err 'unexpected))) (list x y z)) '(a . b) nil)
=> (a b nil)
```

## Branching and scope

`if` evaluates the selected branch. The skipped branches here would raise errors.

```rbel example=lazy-branches
(if nil (err 'unexpected) t 'selected (err 'unexpected))
=> selected

(if nil (err 'unexpected) 'fallback)
=> fallback
```

A function can refer to a binding in its enclosing scope.

```rbel example=lexical-capture
(let scope 'captured ((fn () scope)))
=> captured
```

`aif` binds `it` to the successful test value in its branch. A fallback can still see an enclosing binding of `it`.

```rbel example=anaphoric-if
(aif)
=> nil

(aif 'fallback)
=> fallback

(aif nil (err 'wrong) '(answer) (car it) (err 'wrong))
=> answer

((fn (it) (aif nil (err 'wrong) it)) 'outer)
=> outer
```

## Quotation and macros

`quote` returns a form as data. Quasiquote lets selected parts of a template evaluate in the surrounding scope.

```rbel example=quote
(quote (err unexpected))
=> (err unexpected)
```

```rbel example=quasiquote
(let (x . y) '(a . b) `(,x . ,y))
=> (a . b)

(let join 'shadowed `(a ,join))
=> (a shadowed)
```

The `quote-form` macro expands to a quoted form, so its argument can contain an error expression without raising it.

```rbel code
(mac quote-form (form) (join 'quote (join form nil)))
```

```rbel example=macro-expansion
(quote-form (err 'unexpected))
=> (err (quote unexpected))
```

## Recursive lookup

`lookup-field` walks an association list and returns the value of the first entry whose key matches.

```rbel code
(def lookup-field (key fields)
  (if fields
      (if (id key (car (car fields)))
          (cdr (car fields))
          (lookup-field key (cdr fields)))))
```

Both calls look up `status` in a six-entry record. The first finds it immediately. The second must recurse through the other five entries.

```rbel example=recursive-field-lookup
(lookup-field 'status
  '((status . succeeded) (output (face . 4)) (invocation . roll)
    (type . outcome) (ref . result) (id . roll-result)))
=> succeeded

(lookup-field 'status
  '((output (face . 4)) (invocation . roll) (type . outcome)
    (ref . result) (id . roll-result) (status . succeeded)))
=> succeeded
```

## Scheduling

The scheduler runs a lone continuation directly. With another runnable thread
it yields unless the current stack dynamically binds lock to a true value.

```rbel code runtime
(let current (fu (stack results machine) 'current)
  (let queued (list (list (list (fu (stack results machine) 'queued)) nil))
    (let lock-frame (fn (value) (list (list smark 'bind (join 'lock value)) nil))
      (if (and (id (mev (list current) nil (list nil globe)) 'current)
               (id (mev (list current) nil (list queued globe)) 'queued)
               (id (mev (list current (lock-frame t)) nil (list queued globe)) 'current)
               (id (mev (list current (lock-frame nil)) nil (list queued globe)) 'queued)
               (id (mev nil nil (list queued globe)) 'queued))
          t (err 'scheduler-order)))))
```

## Bootstrap syntax templates

The control macros return fresh nested syntax. A mutation in a prior expansion
cannot change a later expansion.

```rbel code runtime
(let expand-or (car (cdr (cdr or)))
  (let old (expand-or 'first 'second)
    (let changed (xdr (car old) nil)
      (if (= (car (expand-or 'first 'second))
             '(fn (value next) (if value value (next))))
          t (err 'shared-or-expansion)))))
```

Control forms preserve lexical shadowing and laziness.

```rbel code runtime
(let value 'outer
  (if (and (id (or nil value (err 'or-eager)) 'outer)
           (id (case 'pick miss (err 'case-eager) pick value (err 'case-eager)) 'outer))
      t (err 'control-templates)))
```
