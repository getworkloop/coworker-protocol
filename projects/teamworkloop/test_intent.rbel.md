# Check a grant citation from a branch

Reviewer already has the inspect grant. A decision in branch 42
links that decision to a parent outcome. The late invitee can read both
conversations today but could not read the outcome at revision 12.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/intent.rbel.md")
(set graph (cwr/initialize--graph
  '((ref demo) (runtime_ref local) (bindings ((reviewer worker)))
    (grants ((inspect reviewer (read-resource))))
    (resources
      (((demo conversation 7) ((title "Parent")) (reviewer late))
       ((demo conversation 42) ((parent 7)) (reviewer late))
       ((demo intent 12) ((conversation_ref (demo conversation 7)) (revision 12)
                          (bullets ((1 "Desired outcome" "Find the source.")))) (reviewer)))))))
(set reviewer (cwr/open--session graph 'reviewer))
(set decision '((conversation 42) (grant inspect) (intent (7 12 1))))
(define-function resolve (audience)
  (let (room revision bullet) (record/get decision 'intent)
    (let snapshot (intent/read--snapshot reviewer audience
                    (cwr/create--ref graph 'conversation room) revision)
      (get bullet (record/get snapshot 'bullets)))))
(set branch (cwr/read--resource reviewer
              (cwr/create--ref graph 'conversation (record/get decision 'conversation))))
(unless (and (= (record/get branch 'parent) (first (record/get decision 'intent)))
             (contains? (cwr/get--session-grants reviewer) (record/get decision 'grant))
             (= (resolve '(reviewer)) '(1 "Desired outcome" "Find the source."))
             (not (resolve '(reviewer late))))
  (error 'citation-failed))
```
