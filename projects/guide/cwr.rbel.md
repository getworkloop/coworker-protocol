# Ask Guide

Only Guide can delegate. The model selects between a direct answer and
one read of Echo's instructions. Its output is always data.

```rbel code=guide
(namespace nil)
(set project/names '(guide docs))
(def guide/answer (result)
  (unless (and (= (cadr result) "answer") (string (caddr result)) (caddr result))
    (err 'invalid-model-answer))
  (caddr result))

(def guide/respond (question)
  (let result (rbel/capability "model" (list 'array question))
    (if (= result '(array "docs"))
        (list 'delegate 'docs
          (fn (manual)
            (guide/answer (rbel/capability "model" (list 'array question manual)))))
        (guide/answer result))))

(def project/open ((o role nil))
  (runner/open (runner/pack 'guide-pack project/names)
    (runner/setup 'guide-graph project/names '(guide)) "guide-v1"
    (record/create 'guide guide/respond
                   'docs (fn (question) (std/io/read-text "../echo/README.md"))) role))
```
