# Register from an included pack

Integration settings use the same qualified references as the included
pack's routes. Configuration values and public tool names stay unchanged.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/projects/runtime-coworkers/cwr.rbel.md")
(set assistant
  (cwp/define--coworker
    '((ref assistant)
      (integrations ((model (adapter offline) (config (style concise)) (instructions "Check dates"))))
      (default_integration model)
      (native_tools ((model ((name "time") (target clock) (action now) (integration clock/software))))))))
(set team (cwp/define--pack
  (record/create 'ref 'tools 'parameters nil
    'coworkers (list assistant (project/member 'clock 'clock/software 'local 'session nil)))))
(set pack (cwp/define--pack
  (record/create 'ref 'outer 'parameters nil 'includes (record/create 'team team)
    'coworkers (list (project/member 'person 'person 'local 'session nil))
    'capabilities '(read-resource))))
(set graph (cwr/create--graph pack 'person
  '((ref demo) (runtime_ref local) (parameters nil) (grants ((reader person (read-resource)))))
  (list '(local session nil) (list 'offline 'provider (function args (error 'unexpected-call))))))
(set person (cwr/open--session graph 'person))
(cwr/duplicate--coworker person 'reviewer 'team/assistant)
(each pair '((team/assistant team/model) (reviewer reviewer/team/model))
  (with (worker (cwr/read--resource person (first pair))
         route (second pair))
    (unless (and (= route (record/get worker 'default_integration))
                 (= "Check dates" (record/get (record/get worker 'integration_instructions) route))
                 (= '((style concise)) (record/get (record/get worker 'integration_preferences) route))
                 (= '((name "time") (target team/clock) (action now) (integration team/clock/software))
                    (record/get (record/get worker 'native_tools) route)))
      (error 'lost-integration-settings))))
(rbel/write-text (append "included" (list \lf)) rbel/stdout)
```
