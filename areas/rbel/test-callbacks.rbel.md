# Traversal and callbacks

A recursive call checks the new argument against the live predicate.
The traversal also checks arity and reports an improper input tail.

```rbel example=typed-traversal-rechecks-predicates-operators-and-recursion
(do (def region-hop (n|bel/whole xs) (if xs (region-hop (- n 2) (bel/cdr xs)) nil))
    (bel/eif msg (region-hop 1 '(a)) msg nil))
=> mistype

(bel/eif msg (bel/first -1 nil) msg nil)
=> mistype

(bel/eif msg (bel/first 1) msg nil)
=> underargs

(bel/eif msg (bel/first 1 nil nil) msg nil)
=> overargs

(dyn bel/whole (fn (x) nil) (bel/eif msg (bel/first 1 '(a)) msg nil))
=> mistype

(dyn - (fn (a b) 0) (bel/first 2 '(a b)))
=> (a)

(let original bel/cons
  (dyn bel/cons (fn args (if (bel/id (bel/car args) 'region-row) 'changed (apply original args)))
    (bel/first 1 '(region-row))))
=> changed

(bel/onerr 'caught (bel/first 2 '(a . tail)))
=> caught

(do (set saved-prefix bel/first)
    (set bel/first (fn (n xs) 'replacement))
    (saved-prefix 2 '(a b)))
=> (a . replacement)
```

Membership returns the original suffix. The comparison visits only the
first two rows, recording each visit at the front of the list.

```rbel example=captured-binary-callback-preserves-suffix-and-dynamic-effect-order
(let rows '((a) (b) (c)) (bel/id (bel/mem 'b rows bel/caris) (bel/cdr rows)))
=> t

(do (set region-mem-events (bel/join nil nil))
    (dyn bel/caris (fn (row key)
                 (do (bel/xdr region-mem-events (bel/join (bel/car row) (bel/cdr region-mem-events)))
                     (bel/id (bel/car row) key)))
      (bel/mem 'b '((a) (b) (c)) bel/caris)))
=> ((b) (c))

(bel/cdr region-mem-events)
=> (b a)
```

A callback that raises an error invokes the dynamically bound handler once.

```rbel example=captured-callback-error-replays-public-handler-once
(do (set region-error-events (bel/join nil nil))
    (let f (fn (x) (bel/err 'failure))
      (dyn lock t
        (dyn err (fn (message)
                   (do (bel/xdr region-error-events (bel/join message (bel/cdr region-error-events)))
                       nil))
          (bel/keep (fn (x) (f x)) '(a)))))
    region-error-events)
=> (nil failure)
```

After the first calls, dynamic bindings still reach nested functions,
default parameters and captured variables. Defaults see earlier parameters.

```rbel example=general-regions-preserve-dynamic-bindings-and-optional-scope
(do (def region-read-err () bel/err)
    (def region-child () bel/err)
    (def region-parent () (region-child))
    (def region-default ((o x bel/err)) x)
    (def region-default-self ((o get get)) get)
    (def region-earlier (get (o x get)) x)
    (def region-later ((o x get) (o get 'later)) x)
    (def region-read-lock () lock)
    (def region-local-err (bel/err) bel/err)
    (region-read-err)
    (region-parent)
    (region-default)
    (dyn bel/err 'changed (region-read-err)))
=> changed

(dyn bel/err 'changed (region-parent))
=> changed

(dyn bel/err 'changed (region-default))
=> changed

(dyn lock 'changed (region-read-lock))
=> changed

(dyn bel/err 'changed (region-local-err 'argument))
=> changed

(let bel/err 'captured (let callback (fn () bel/err) (dyn bel/err 'changed (callback))))
=> changed

(bel/id (region-default-self) get)
=> t

(region-earlier 'earlier)
=> earlier

(bel/id (region-later) get)
=> t
```

A binding for fn controls the function that let constructs implicitly.

```rbel example=implicit-macro-constructor-shadow-is-not-bypassed
(do (def region-replacement (unused) 'override)
    (mac region-constructor (params body) 'region-replacement)
    (def region-implicit-fn (bel/fn) (let x 'value x))
    (region-implicit-fn region-constructor))
=> override
```

A mapped callback reads a captured cell again after a write. The second
call adds a compact integer exactly. A dynamic replacement still wins.

```rbel example=map-rechecks-captured-compact-operands
(let k (list 1)
  (let f (fn (x) (+ (bel/car k) x))
    (list (map '(1 2) f)
          (do (bel/xar k (rbel/integer/from-text "9007199254740993"))
              (= (bel/car (map '(1 2) f)) (rbel/integer/from-text "9007199254740994")))
          (dyn + (fn (a b) 'shadow) (map '(1 2) f)))))
=> ((2 3) t (shadow shadow))
```
