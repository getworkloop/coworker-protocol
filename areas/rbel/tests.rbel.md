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
(bel/no nil)
=> t

(bel/no 'a)
=> nil

(bel/atom '(a))
=> nil

(bel/atom (bel/no nil))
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

(let call apply (call bel/join 'a '(b)))
=> (a . b)
```

A public `apply` shares the supplied rest list with the called function.
Mutating that tail changes the caller's list.

```rbel example=apply-rest-identity
(let args (list 'head 'middle 'last)
  (let tail (apply (fn (head . rest) rest) args)
    (let changed (bel/xdr tail nil)
      (list (bel/id tail (bel/cdr args)) args))))
=> (t (head middle))
```

A bootstrap call allocates a fresh rest list. Its elements keep their identity.

```rbel code runtime
(let item (join 'shared nil)
  (let args (list 'head item 'last)
    (let rest (apply (fn (head . tail) tail) args)
      (let changed (xdr rest nil)
        (if (and (no (id rest (cdr args)))
                 (id (car rest) item)
                 (id (car (cdr (cdr args))) 'last))
            t (err 'bootstrap-rest-identity))))))
```

An omitted optional parameter uses its default. An explicit `nil` supplies a value and skips the default expression.

```rbel example=parameter-binding
((fn ((x . y) (o z x)) (list x y z)) '(a . b))
=> (a b a)

((fn ((x . y) (o z (bel/err 'unexpected))) (list x y z)) '(a . b) nil)
=> (a b nil)
```

When a parameter name appears twice, the later argument's binding wins.

```rbel example=flat-closure-binding
((fn (x x) x) 'first 'second)
=> second
```

A closure keeps its captured bindings while binding a fixed parameter and
collecting the remaining arguments in a dotted rest list.

```rbel example=closure-capture-and-rest
(let saved 'outer ((fn (head . remain) (list saved head remain)) 'a 'b 'c))
=> (outer a (b c))
```

An optional parameter's default can read an earlier parameter.

```rbel example=earlier-parameter-binding
((fn (x (o y x)) y) 'first)
=> first
```

An empty parameter list accepts a call with no arguments.

```rbel example=empty-parameter-list
((fn () 'empty))
=> empty
```

A symbol-only parameter pattern binds the entire argument list to that
symbol. Here `fn lit` binds both arguments to `lit`.

```rbel example=symbol-only-parameter
((fn lit lit) 'a 'b)
=> (a b)
```

A dotted pattern binds its fixed parameters first. In `(x . lit)`, `x`
gets the first argument and `lit` gets the rest.

```rbel example=dotted-rest-parameter
((fn (x . lit) lit) 'a 'b 'c)
=> (b c)
```

A runtime document can replace the parameter validator and binding handlers.
A closure call must consult those bindings. Each check restores the original
handler before evaluating another form.

```rbel code runtime
(let check (fn (name saved replacement expected)
             (let installed (rbel-bind name replacement)
               (let result (rbel/repl-host 'evaluate 'code '((lit clo nil (x) x) 'argument))
                 (let restored (rbel-bind name saved)
                   (if (= result (list 'error expected)) t (err name))))))
  (list (check 'okparms okparms (fn (parms) nil) "bad-clo")
        (check 'applyclo applyclo (fn args (err 'custom-applyclo)) "custom-applyclo")
        (check 'pass pass (fn args (err 'custom-pass)) "custom-pass")
        (check 'destructure destructure (fn args (err 'custom-destructure)) "custom-destructure")))
```

Another runnable thread can mutate the argument list before the evaluator
binds it. The queued continuation changes the second argument before binding.

```rbel code runtime
(let args (list 'x 'before)
  (let worker (fu (s r m) (let changed (xdr args (list 'after)) (mev s r m)))
    (let other (list (list (list worker) nil))
      (if (id (applylit (list 'lit 'clo nil '(x y) 'y)
                        args nil nil nil (list other globe))
              'after)
          t (err 'thread-bound-argument-too-early)))))
```

Destructuring yields before its first call to the parameter handler when
another thread is queued. That handler observes the queued thread's mutation.

```rbel code runtime
(let state (join 'state nil)
  (let worker (fu (s r m) (let changed (xdr state 'worker-ran) (mev s r m)))
    (let original pass
      (let installed (rbel-bind 'pass
                       (fn (pattern value env s r m)
                         (if (id (cdr state) 'worker-ran)
                             (original pattern value env s r m)
                             (err 'destructure-skipped-yield))))
        (let bound (destructure '(x) '(value) nil nil nil (list (list (list (list worker) nil)) globe))
          (let restored (rbel-bind 'pass original)
            (if (= bound '((x . value))) t (err 'incorrect-bound-environment))))))))
```

## Branching and scope

`if` evaluates the selected branch. The skipped branches here would raise errors.

```rbel example=lazy-branches
(if nil (bel/err 'unexpected) t 'selected (bel/err 'unexpected))
=> selected

(if nil (bel/err 'unexpected) 'fallback)
=> fallback
```

A function can refer to a binding in its enclosing scope.

```rbel example=lexical-capture
(let scope 'captured ((fn () scope)))
=> captured
```

`aif` binds `it` to the successful test value in its branch. A fallback can still see an enclosing binding of `it`.

```rbel example=anaphoric-if
(bel/aif)
=> nil

(bel/aif 'fallback)
=> fallback

(bel/aif nil (bel/err 'wrong) '(answer) (bel/car it) (bel/err 'wrong))
=> answer

((fn (it) (bel/aif nil (bel/err 'wrong) it)) 'outer)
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
(mac quote-form (form) (bel/join 'quote (bel/join form nil)))
```

```rbel example=macro-expansion
(quote-form (err 'unexpected))
=> (err (quote unexpected))
```

## Append and list identity

Appending copies each pair in the first list and links the last copy to the
original tail. An element that is itself a pair keeps its identity. Check the
same operation in the bootstrap runtime and the public evaluator.

```rbel code runtime
(let element (join 'shared nil)
  (let left (list element 'second)
    (let right (list 'last)
      (let copied (append left right)
        (let changed (xdr (cdr left) (list 'changed))
          (if (and (no (id left copied))
                   (no (id (cdr left) (cdr copied)))
                   (id (car copied) element)
                   (id (cdr (cdr copied)) right)
                   (id (append nil right) right)
                   (= (append nil '(a) nil '(b) 'tail) '(a b . tail)))
              t (err 'append-spine)))))))
```

```rbel code
(let element (bel/join 'shared nil)
  (let left (list element 'second)
    (let right (list 'last)
      (let copied (append left right)
        (let changed (bel/xdr (rest left) (list 'changed))
          (if (and (bel/no (bel/id left copied))
                   (bel/no (bel/id (rest left) (rest copied)))
                   (bel/id (first copied) element)
                   (bel/id (rest (rest copied)) right)
                   (bel/id (append nil right) right)
                   (= (append nil '(a) nil '(b) 'tail) '(a b . tail)))
              t (bel/err 'append-spine)))))))
```

The public definition of `append` observes a replacement for `bel/cons`. Create
the checking closure first, since macros can themselves use `bel/cons`.

```rbel code
(let saved bel/cons
  ((fn (observed)
     (bel/cdr (bel/join (set bel/cons saved)
                (if (bel/id observed 'custom-cons) t (bel/err 'append-cons-redefinition)))))
   (bel/cdr (bel/join (set bel/cons (fn args 'custom-cons))
              (append '(a) 'tail)))))
```

The bootstrap implementation also observes runtime replacements for `cons` and `apply`.

```rbel code runtime
(let saved cons
  (let installed (rbel-bind 'cons (fn (first rest) 'custom-cons))
    (let observed (append '(a) 'tail)
      (let restored (rbel-bind 'cons saved)
        (if (id observed 'custom-cons) t (err 'runtime-cons-redefinition))))))

(let saved apply
  (let installed (rbel-bind 'apply (fn args 'custom-apply))
    (let observed (append '(a) 'tail)
      (let restored (rbel-bind 'apply saved)
        (if (= observed '(a . custom-apply)) t (err 'runtime-apply-redefinition))))))
```

## Proper-list checks

The runtime `proper` predicate returns the first truthy value from `no`,
including its identity when the value is a pair.

```rbel code runtime
(let saved no
  (let marker (join 'finished nil)
    (let installed (rbel-bind 'no (fn (x) marker))
      (let observed (proper 'atom)
        (let restored (rbel-bind 'no saved)
          (if (id observed marker) t (err 'proper-lost-truthy-value)))))))
```

A replacement for `no` can install a new `or` before returning nil. The
remaining operand sees that replacement during the same call.

```rbel code runtime
(let saved-no no
  (let saved-or or
    (let replacement (list 'lit 'mac (fn operands ''changed))
      (let installed (rbel-bind 'no
                       (fn (x) (let changed (rbel-bind 'or replacement) nil)))
        (let observed (proper '(one))
          (let restored-or (rbel-bind 'or saved-or)
            (let restored-no (rbel-bind 'no saved-no)
              (if (id observed 'changed) t (err 'proper-missed-or-replacement)))))))))
```

## Primitive registry mutation

A bootstrap primitive call uses the first matching registry entry.
An argument can change that entry before the primitive is resolved.
Splicing the registry or replacing its root changes the next call.

```rbel code runtime
(let saved bootstrap-primitives
  (let old (join 'registry-probe (fn (ignored) 'old))
    (let newer (join 'registry-probe (fn (ignored) 'new))
      (let original-tail (join old saved)
        (let newer-tail (join newer original-tail)
          (let head (join (join 'registry-marker nil) newer-tail)
            (let installed (rbel-bind 'bootstrap-primitives head)
              (let call (fn (argument) ((lit prim registry-probe) argument))
                (let first (call nil)
                  (let hit (call nil)
                    (let later (call (xdr newer (fn (ignored) 'edited)))
                      (let spliced (xdr head original-tail)
                        (let before-rebind (call nil)
                          (let rebound (rbel-bind 'bootstrap-primitives newer-tail)
                            (let after-rebind (call nil)
                              (let restored (rbel-bind 'bootstrap-primitives saved)
                                (if (= (list first hit later before-rebind after-rebind)
                                       '(new new edited old edited))
                                    t (err 'primitive-registry-mutation))))))))))))))))))
```

## Bootstrap expressions

The bootstrap evaluator runs these forms directly. An unused branch would
raise an error. The closure must retain its lexical binding and collect
the rest argument, and the nested parameter must bind the inner value.

```rbel code runtime
(if (no (if)) t (err 'empty-if))
(if (id (if nil (err 'unexpected) 'fallback) 'fallback) t (err 'if-fallback))
(let x 'captured
  (if (= (if t ((fn (y . rest) (join x rest)) 'ignored 'tail)
             (err 'unexpected))
         '(captured tail))
      t (err 'closure-rest)))
(if (id ((fn ((x)) x) '(value)) 'value) t (err 'nested-parameter))
```

A local binding of `cdr` must leave the quoted dotted pair intact.

```rbel code runtime
(if (= (let cdr 'shadowed (quote (unbound . tail))) '(unbound . tail))
    t (err 'dotted-quote))
```

## Bootstrap argument order

A call evaluates arguments in order. After one argument changes a global
binding, a later symbol argument reads the new value. A literal argument
still passes through as the same value.

```rbel code runtime
(let initial (rbel-bind 'argument-probe 'before)
  (let collect (fn (before write after literal)
                  (list before write after literal))
    (let observed (collect argument-probe
                           (rbel-bind 'argument-probe 'after)
                           argument-probe
                           (lit . boxed))
      (if (= observed '(before after after (lit . boxed)))
          t
          (err 'bootstrap-argument-order)))))
```

## Recursive lookup

`lookup-field` walks an association list and returns the value of the first entry whose key matches.

```rbel code
(def lookup-field (key fields)
  (if fields
      (if (bel/id key (bel/car (bel/car fields)))
          (bel/cdr (bel/car fields))
          (lookup-field key (bel/cdr fields)))))
```

Both calls look up `status` in a six-entry record. The first finds it immediately. The second must recurse through the other five entries.

```rbel example=recursive-field-lookup
(lookup-field 'status
  '((status . succeeded) (output (face . 4)) (invocation . roll)
    (type . outcome) (ref . result) (bel/id . roll-result)))
=> succeeded

(lookup-field 'status
  '((output (face . 4)) (invocation . roll) (type . outcome)
    (ref . result) (bel/id . roll-result) (status . succeeded)))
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

## Association lists

`get` returns the first matching entry, including an entry whose value is `nil`. Its default comparison matches equal trees; callers can supply a different comparison.

```rbel example=association-list-get
(get 'state '((state . completed) (state . pending)))
=> (state . completed)

(get 'missing '((state . completed)))
=> nil

(get 'state nil)
=> nil

(get 'state '((state . nil)))
=> (state)

(get '(state) '(((state) . completed)))
=> ((state) . completed)

(get '(state) '(((state) . completed)) bel/id)
=> nil

(get 'state '((state . completed)) bel/id)
=> (state . completed)
```
