# Model tool calls

CWR projects the action's input declaration for the model and admits the call
under the response's session. The executor runs the action under its own grant.
The response session reads the recorded outcome.

```rbel code=model-tools
(def cwr/model-tool-number (value)
  (if (and (pair value) (id 'number (car value)))
      (let text (cadr value)
        (let digits (if (id \- (car text)) (cdr text) text)
          (if (and digits (all digit digits)) (read (list text)) value)))
      value))

(def cwr/model-tool-input (arguments)
  (if (no (and (pair arguments) (id 'object (car arguments))))
      (err 'expected-tool-argument-object))
  (map (fn ((name value)) (list (sym name) (cwr/model-tool-number value)))
       (cdr arguments)))

(def cwr/run-model-tool (session parent name call-id arguments
                         request-grants execution-grants read-grants (o trace))
  (withs (tool (cwr/resolve-tool session)
          input (cwr/model-tool-input arguments)
          invocation (cwr/request-tool session parent name call-id input request-grants)
          record (std/field (cwr/read-resource session invocation 'latest read-grants) 'data)
          actor (car (cwr/demo-session session)))
    (if (no (and (= parent (std/field record 'parent_invocation_ref))
                 (id actor (std/field record 'caller_ref))))
        (err 'tool-invocation-context-mismatch))
    (if trace
        (trace (list 'resolved name 'input input
                     'admission (std/field record 'state)
                     'response parent 'invocation invocation)))
    (if (id 'pending (std/field record 'state))
        (let (actor graph integration) (cwr/demo-session-binding session)
          (let executor (cwr/open-session (std/field (car graph) 'runtime_ref) graph
                          (std/field tool 'target) (std/field tool 'integration))
            (cwr/run-invocation executor invocation execution-grants))))
    (let outcome
         (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                       'latest read-grants) 'data)
      (if trace (trace (list 'outcome (std/field outcome 'status_code)
                              'result (std/field outcome 'result)
                              'response parent 'invocation invocation)))
      outcome)))
```
