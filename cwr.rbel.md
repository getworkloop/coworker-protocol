# Local coworkers

From this trusted checkout run `cwr config check --target ci` or
`cwr calendar find-time --minutes 30`. The calendar is an offline example.
The checker uses the same RBel program as CI and never regenerates files.

```rbel code=actions
(namespace nil)
(def project/check (session invocation input)
  (let process (car (subprocess/start 'inherit 'inherit 'inherit
                      rbel/executable "config/ci.rbel.md" "--check"))
    (subprocess/wait process)
    (record/create 'target (record/get input 'target)
                   'exit_code (subprocess/status process))))

(def project/calendar (session invocation input)
  (record/create 'start "Tuesday 10 am" 'minutes (record/get input 'minutes)))

(def project/software (actor action route description fields accepts answers handler)
  (let contract (record/with (cwp/define--action-contract action accepts answers)
                   'description description 'input fields)
    (cwp/define--coworker
      (record/create 'ref actor 'actions (list (list action contract))
        'integrations (list (list route 'cwr/adapters/software 'action))
        'default_integration route
        'action_bindings (list (list route action handler))))))

(set project/config
  (project/software 'config 'check 'checker
    "Check generated CI files without changing them."
    '((target (string) (required) (example "ci")))
    (fn (input) (= input '((target "ci"))))
    (fn (input result)
      (and (= (record/get result 'target) "ci") (int (record/get result 'exit_code))))
    project/check))

(set project/schedule
  (project/software 'calendar 'find-time 'scheduler
    "Find a fictional meeting slot for 30 or 60 minutes."
    '((minutes (integer) (required) (example "30")))
    (fn (input) (or (= input '((minutes 30))) (= input '((minutes 60)))))
    (fn (input result)
      (and (string (record/get result 'start))
           (= (record/get input 'minutes) (record/get result 'minutes))))
    project/calendar))
```

The local graph uses fixture grants. The caller may check CI and request a
time. Each executor has a separate grant for its own session.

```rbel code=project
(def project/open ()
  (let person (cwp/define--coworker
                '((ref person) (integrations ((terminal local session)))
                  (default_integration terminal)))
    (cwr/create--graph
      (cwp/define--pack
        (list '(ref local-project)
              (list 'coworkers (list person project/config project/schedule))
              '(parameters nil) '(resources nil)
              '(capabilities (read-resource check find-time execute--invocation complete--invocation))))
      'person
      '((ref demo) (runtime_ref local) (parameters nil)
        (grants ((inspect person (read-resource))
                 (ask person (check find-time))
                 (run-config config (execute--invocation complete--invocation))
                 (run-calendar calendar (execute--invocation complete--invocation))))
        (execution_grants (((config checker) (run-config))
                           ((calendar scheduler) (run-calendar)))))
      (list '(local session nil)
            (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))))
```

## Local conversation commands

This checkout includes Hello Assistant. Two trusted clients can select
different participants with `--as you` and `--as assistant`. The CLI adds
the assistant's permission to post without requesting a model response.

```rbel code=local-commands
(def project/local-commands (actor)
  (append
    (when (= actor "you")
      '(((assistant chat) ((description "Chat with Codex in the current conversation.")))
        ((assistant say)
         ((description "Ask Codex using the current conversation.")
          (input ((text (string) (required) (example "Hello")) (request-id (string))))))))
    '(((conversation send)
     ((description "Post as the selected participant without starting Codex.")
      (input ((text (string) (required) (example "Hello")) (request-id (string))))))
    ((conversation history) ((description "Read the shared conversation.")))
    ((graph status) ((description "Print the bound graph ID.")))
    ((graph bind) ((description "Connect this checkout to a local graph.")
                   (input ((id (string) (required)))))))))
```
