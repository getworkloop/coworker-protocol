# Resolve a citation for a coworker

The caller supplies the authenticated session and the full audience of the
answer. Check both current conversation access and the original snapshot.
A grant can cite the result without changing the operations it authorizes.

```rbel code
(namespace intent)
(require "~cwr")
(define-function read--snapshot (session audience target revision)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         checkpoint (first (cwr/get--graph-state graph))
         shared (function (ref)
           (let row (safe (cwr/read--record graph actor ref checkpoint))
             (when (and row (all? audience (function (reader) (contains? (third row) reader))))
               (third (rest row)))))
         snapshot (and (> revision 0) (shared target)
                       (shared (cwr/create--ref graph 'intent revision))))
    (when (and snapshot (= target (record/get snapshot 'conversation_ref))
               (= revision (record/get snapshot 'revision)))
      snapshot)))
(export read--snapshot)
```
