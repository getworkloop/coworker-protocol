# Keep entity data out of the response lifecycle

Lee can write arbitrary notes and answer real requests. Giving a note
the same fields as a pending response must not authorize a reply or a
progress update. A note cannot configure a new conversation or tell the
runtime that work has completed.

```rbel example=entity-control-isolation
(do
  (require "entity-index.rbel.md")
  (set graph (cwr/initialize--graph
        '((ref local) (runtime_ref here) (bindings ((lee app)))
          (grants ((work lee (write-entities read-resource reply_to--message
                              publish-progress create--conversation)))))
        '((types ((note ((publisher local)
                         (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913)
                               (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0)))
                         (fields ((title text)))))))
          (relationships nil)))
       lee (cwr/open--session graph 'lee)
       note '(local note 1)
       other '(local note 2))
  (cwr/write--entities lee
    '(((local note 1) ((title "Work") (state pending) (conversation_ref (local note 2))
                       (executor_ref lee) (execution_integration_ref app)) (lee))
      ((local note 2) ((title "Room") (action create--conversation) (members (lee))
                       (final_outcome_ref (local outcome 3))) (lee))) '(work)))
=> 1

(do
  (set before (cwr/get--graph-state graph))
  (list (try reason (cwr/request--invocation lee other 'reply_to--message
          '((request_id "reply") (fulfills_invocation_ref (local note 1))
            (reply ((text "Hi")))) '(work)) reason 'unexpected)
        (try reason (cwr/publish--progress lee note
          '((submission_id "progress") (audience_ref (local note 2))
            (activity responding)) '(work)) reason 'unexpected)
        (try reason (cwr/create--conversation lee other) reason 'unexpected)
        (try reason (cwr/await--outcome lee other) reason 'unexpected)
        (try reason (cwr/request--invocation lee 'lee 'action
          '((request_id "child") (parent_invocation_ref (local note 1))) '(work))
          reason 'unexpected)
        (identical? before (cwr/get--graph-state graph))))
=> (response-unavailable invalid-progress permission-denied outcome-unavailable inactive-or-unowned-parent t)
```
