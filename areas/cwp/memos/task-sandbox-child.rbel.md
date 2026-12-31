# A task proposal from a fresh evaluator

Load the published planning pack and i2 views unchanged. Compile the
assigned list locally. The host binds the actor. The only returned row
must be the assigned task, and only its completion can be proposed.

```rbel code
(namespace applicant)
(require "task-views.rbel.md")
(define-function ask (name value)
  (rbel/capability name (rbel/capability 'write-datum value)))
(define-function run (input)
  (with (view (task-views/compile '~assigned-work)
         answer (ask 'query view))
    (if (= answer "denied") "denied"
        (let (rows proposal) (rbel/capability 'read-datum answer)
          (unless (and (= rows '(((summary "Build the release") (status assigned) (assignee sam))))
                       (= (first proposal) 'complete) (= (second proposal) planning/item))
            (error 'wrong-task))
          (each name '("storage" "write-entities" "parent-only" "sandbox/run" "sandbox/eval")
            (unless (= "missing" (rbel/capability 'has-capability name)) (error 'inherited)))
          (each other (list (task-views/compile '~project-page)
                            (list view 'reviewer) (list view 'pat) (list view 'all))
            (unless (= "denied" (ask 'query other)) (error 'overread)))
          (each fake (list (list 'complete planning/project (third proposal) 3)
                           (list 'complete planning/item 'old 3)
                           (append proposal '(sam)) (list 'write planning/item))
            (unless (= "denied" (ask 'propose fake)) (error 'forged)))
          (ask 'propose proposal)))))
(export run)
```
