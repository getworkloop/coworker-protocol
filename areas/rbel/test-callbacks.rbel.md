# Traversal and callbacks

A recursive call checks the new argument against the live predicate.
The traversal also checks arity and reports an improper input tail.

```rbel example=typed-traversal-rechecks-predicates-operators-and-recursion
(do (def region-hop (n|whole xs) (if xs (region-hop (- n 2) (bel/cdr xs)) nil))
    (eif msg (region-hop 1 '(a)) msg nil))
=> mistype

(eif msg (bel/first -1 nil) msg nil)
=> mistype

(eif msg (bel/first 1) msg nil)
=> underargs

(eif msg (bel/first 1 nil nil) msg nil)
=> overargs

(dyn whole (fn (x) nil) (eif msg (bel/first 1 '(a)) msg nil))
=> mistype

(dyn - (fn (a b) 0) (bel/first 2 '(a b)))
=> (a)

(let original bel/cons
  (dyn bel/cons (fn args (if (id (bel/car args) 'region-row) 'changed (apply original args)))
    (bel/first 1 '(region-row))))
=> changed

(onerr 'caught (bel/first 2 '(a . tail)))
=> caught

(do (set saved-prefix bel/first)
    (set bel/first (fn (n xs) 'replacement))
    (saved-prefix 2 '(a b)))
=> (a . replacement)
```

Membership returns the original suffix. The comparison visits only the
first two rows, recording each visit at the front of the list.

```rbel example=captured-binary-callback-preserves-suffix-and-dynamic-effect-order
(let rows '((a) (b) (c)) (id (mem 'b rows caris) (bel/cdr rows)))
=> t

(do (set region-mem-events (join nil nil))
    (dyn caris (fn (row key)
                 (do (xdr region-mem-events (join (bel/car row) (bel/cdr region-mem-events)))
                     (id (bel/car row) key)))
      (mem 'b '((a) (b) (c)) caris)))
=> ((b) (c))

(bel/cdr region-mem-events)
=> (b a)
```

A callback that raises an error invokes the dynamically bound handler once.

```rbel example=captured-callback-error-replays-public-handler-once
(do (set region-error-events (join nil nil))
    (let f (fn (x) (err 'failure))
      (dyn lock t
        (dyn err (fn (message)
                   (do (xdr region-error-events (join message (bel/cdr region-error-events)))
                       nil))
          (bel/keep (fn (x) (f x)) '(a)))))
    region-error-events)
=> (nil failure)
```

After the first calls, dynamic bindings still reach nested functions,
default parameters and captured variables. Defaults see earlier parameters.

```rbel example=general-regions-preserve-dynamic-bindings-and-optional-scope
(do (def region-read-err () err)
    (def region-child () err)
    (def region-parent () (region-child))
    (def region-default ((o x err)) x)
    (def region-default-self ((o get get)) get)
    (def region-earlier (get (o x get)) x)
    (def region-later ((o x get) (o get 'later)) x)
    (def region-read-lock () lock)
    (def region-local-err (err) err)
    (region-read-err)
    (region-parent)
    (region-default)
    (dyn err 'changed (region-read-err)))
=> changed

(dyn err 'changed (region-parent))
=> changed

(dyn err 'changed (region-default))
=> changed

(dyn lock 'changed (region-read-lock))
=> changed

(dyn err 'changed (region-local-err 'argument))
=> changed

(let err 'captured (let callback (fn () err) (dyn err 'changed (callback))))
=> changed

(id (region-default-self) get)
=> t

(region-earlier 'earlier)
=> earlier

(id (region-later) get)
=> t
```

A binding for fn controls the function that let constructs implicitly.

```rbel example=implicit-macro-constructor-shadow-is-not-bypassed
(do (def region-replacement (unused) 'override)
    (mac region-constructor (params body) 'region-replacement)
    (def region-implicit-fn (fn) (let x 'value x))
    (region-implicit-fn region-constructor))
=> override
```
