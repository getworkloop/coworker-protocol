# Reopen a saved graph

Save a resource and a request receipt together. A second save at the same
checkpoint should leave the store alone. A new graph should recover both rows
using only the adapter’s public operations.

```rbel code=round-trip
(load "~cwr")
(load "persistence.rbel.md")

(set stored '(array) saves 0)
(def store (operation payload)
  (if (= operation "cwr.load") stored
      (= operation "cwr.save")
        (do (set saves (+ 1 saves))
            (let (tag checkpoint . rows) payload
              (set stored
                (cons 'array (cons checkpoint
                  (map rows (fn ((kind type ref conversation reply encoded version)) encoded))))))
            t)
      (err 'unexpected-storage-operation)))

(set graph (cwr/initialize--graph nil))
(set expected '(1 ((note 1 (owner) ((text "hello")))) ((request 1))))
(dyn rbel/capability store
  (do (persistent/restore graph)
      (xar (cadr graph) expected)
      (persistent/save graph)
      (persistent/save graph)
      (if (no (= 1 saves)) (err 'duplicate-save))
      (let fresh (cwr/initialize--graph nil)
        (persistent/restore fresh)
        (if (no (= expected (cwr/get--graph-state fresh))) (err 'restore-failed)))))
```
