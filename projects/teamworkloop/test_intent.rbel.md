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

## Check the limits after an individual edit

Check count with short rows. Then use 128 rows of 128 characters to
reach the text limit exactly and try to add one character.

```rbel code=limits
(set rows nil short-rows nil chunk "a")
(repeat 7 (set chunk (append chunk chunk)))
(repeat 128
  (let id (+ 1 (length rows))
    (set rows (prepend rows (list id "Context" chunk))
         short-rows (prepend short-rows (list id "Context" "a")))))
(define-function edit-first (value)
  (intent/bullet-request rows "edit--intent_bullet" (record/create "bullet" 1 "text" value)))
(unless (and (= "intent-too-large" (intent/bullet-request short-rows "add--intent_bullet"
                                      '(("section" "Context") ("text" "c"))))
             (= "intent-too-large" (edit-first (append chunk "b")))
             (= "save" (first (edit-first chunk))))
  (error 'unexpected-intent-limit))
```
