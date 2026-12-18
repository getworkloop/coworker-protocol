# Scoped mocks

Load this document to replace functions while evaluating an expression. Keep
mock implementations in their own RBel documents; loading them does not enable
them. `mocks/with` takes pairs of a name and its replacement expression, followed
by a body. Each replacement is evaluated as its binding is established, in
order. The body returns its normal result.

```rbel code
(namespace mocks)
(mac with (bindings . body)
  (if bindings
      `(dyn ,(bel/car (bel/car bindings)) ,(bel/car (bel/cdr (bel/car bindings)))
         (mocks/with ,(bel/cdr bindings) ,@body))
      `(do ,@body)))
(export with)
```

The names are dynamically bound for the body and calls made by it. They revert
when evaluation leaves the scope, including through an error or continuation.
Nested scopes restore the enclosing replacements. This is a scoped switch: no
separate disable call is needed. It does not install a process-wide replacement
for unrelated work. As with any dynamic binding, code that stores a function
value before entering the scope will keep that value.

For example, a caller can load a separate document defining `mocks/service/get`,
then use `(mocks/with ((service/get mocks/service/get)) (service/run))`.
Multiple pairs allow one scope to replace an entire boundary.

```rbel example=mock-calls
(do (def mock-example/read () 'real)
    (def mock-example/write (value) (list 'real value))
    (def mock-example/run () (mock-example/write (mock-example/read)))
    (list (mock-example/run)
          (mocks/with ((mock-example/read (fn () 'fake))
                       (mock-example/write (fn (value) (list 'mock value))))
            (mock-example/run))
          (mock-example/run)))
=> ((real real) (mock fake) (real real))
```

```rbel example=mock-nesting
(list (mocks/with ((mock-example/read (fn () 'outer)))
        (list (mock-example/read)
              (mocks/with ((mock-example/read (fn () 'inner)))
                (mock-example/read))
              (mock-example/read)))
      (mock-example/read))
=> ((outer inner outer) real)
```

```rbel example=mock-error-restoration
(list (bel/onerr 'caught
        (mocks/with ((mock-example/read (fn () 'fake)))
          (bel/err 'failure)))
      (mock-example/read))
=> (caught real)
```

```rbel example=mock-empty
(mocks/with () 'first 'last)
=> last
```
