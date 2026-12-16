# Local coworkers

From this trusted checkout, run `cwr config check` to compare all
generated files without writing. Use `cwr config check --target ci` to
limit the check to workflows, CODEOWNERS and GitHub Terraform outputs. Run `cwr config generate`
to update the generated files from their [RBel sources](config/README.md).

The calendar is an offline example. Try `cwr calendar find-time --minutes 30`.

```rbel code=actions
(namespace nil)
(define-function project/config-result (target args)
  (let process (first (apply subprocess/start
                      (append (list 'inherit 'inherit 'inherit rbel/executable) args)))
    (subprocess/wait process)
    (record/create 'target target 'exit_code (subprocess/status process))))

(define-function project/check (session invocation input)
  (if input
      (project/config-result "ci" '("config/ci.rbel.md" "--check"))
      (project/config-result "all" '("config/all.rbel.md" "--check"))))

(define-function project/generate (session invocation input)
  (project/config-result "all" '("config/all.rbel.md")))

(define-function project/config-answer (input result)
  (and (= (record/get result 'target) (record/get input 'target "all"))
       (integer? (record/get result 'exit_code))))

(define-function project/calendar (session invocation input)
  (record/create 'start "Tuesday 10 am" 'minutes (record/get input 'minutes)))

(define-function project/action (name description fields accepts answers handler)
  (list name (record/with (cwp/define--action-contract name accepts answers)
               'description description 'input fields)
        handler))

(define-function project/software (actor route . actions)
  (cwp/define--coworker
    (record/create 'ref actor
      'actions (map actions (function ((name contract handler)) (list name contract)))
      'integrations (list (list route 'cwr/adapters/software 'action))
      'default_integration route
      'action_bindings (map actions (function ((name contract handler)) (list route name handler))))))

(set project/config
  (project/software 'config 'checker
    (project/action 'check
      "Check all generated files without writing. Use --target ci for workflows, CODEOWNERS and GitHub Terraform outputs."
      '((target (string) (example "ci")))
      (function (input) (or (not input) (= input '((target "ci")))))
      project/config-answer project/check)
    (project/action 'generate
      "Update the generated files from their RBel sources."
      nil (function (input) (not input))
      project/config-answer project/generate)))

(set project/schedule
  (project/software 'calendar 'scheduler
    (project/action 'find-time
      "Find a fictional meeting slot for 30 or 60 minutes."
      '((minutes (integer) (required) (example "30")))
      (function (input) (or (= input '((minutes 30))) (= input '((minutes 60)))))
      (function (input result)
        (and (string? (record/get result 'start))
             (= (record/get input 'minutes) (record/get result 'minutes))))
      project/calendar)))
```

The local caller can check files and request a time with `ask`.
Only the separate `write-config` grant lets the caller request generation.

```rbel code=project
(define-function project/open ()
  (let person (cwp/define--coworker
                '((ref person) (integrations ((terminal local session)))
                  (default_integration terminal)))
    (cwr/create--graph
      (cwp/define--pack
        (list '(ref local-project)
              (list 'coworkers (list person project/config project/schedule))
              '(parameters nil) '(resources nil)
              '(capabilities (read-resource check generate find-time execute--invocation complete--invocation))))
      'person
      '((ref demo) (runtime_ref local) (parameters nil)
        (grants ((inspect person (read-resource))
                 (ask person (check find-time))
                 (write-config person (generate))
                 (run-config config (execute--invocation complete--invocation))
                 (run-calendar calendar (execute--invocation complete--invocation))))
        (execution_grants (((config checker) (run-config))
                           ((calendar scheduler) (run-calendar)))))
      (list '(local session nil)
            (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))))
```
