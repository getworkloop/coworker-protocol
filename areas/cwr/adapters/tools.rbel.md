# Model tool calls

A model adapter calls `cwr/model/tool/run` with the active response and the
model's tool request. CWR checks the action contract, runs admitted work under
the executor's grant, and returns the recorded outcome.

## Convert the arguments

CWR turns JSON object keys into Bel symbols and reads decimal integer text
as Bel integers so the action validator can check it.

```rbel code=model-tools
(def cwr/model/tool/number/convert (value)
  (if (and (pair value) (id 'number (car value)))
      (let text (cadr value)
        (let digits (if (id \- (car text)) (cdr text) text)
          (if (and digits (all digit digits)) (read (list text)) value)))
      value))

(def cwr/model/tool/input/convert (arguments)
  (if (no (and (pair arguments) (id 'object (car arguments))))
      (err 'expected-tool-argument-object))
  (map (fn ((name value)) (list (sym name) (cwr/model/tool/number/convert value)))
       (cdr arguments)))

```

```rbel example=model-tool-input
(cwr/model/tool/input/convert '(object ("sides" 6)))
=> ((sides 6))
```

## Connect the action to its response

Pass the response session and the grants for requesting, executing, and reading
the action. CWR checks the recorded caller and parent before execution.
An optional trace reports the admission and outcome with both invocation IDs.

```rbel code=run-model-tool
(def cwr/model/tool/resolve (session request-grants)
  (let (actor graph integration) (cwr/demo-session-binding session)
    (let tool (safe (cwr/resolve-tool session))
      (if (and tool
               (cwr/action-permitted graph actor
                 (std/field (cwr/action-contract graph (std/field tool 'target)
                              (std/field tool 'action)) 'capability) request-grants))
          (let execution (std/field (std/field (car graph) 'execution_grants)
                            (list (std/field tool 'target) (std/field tool 'integration)))
            (if execution (list tool execution)))))))

(def cwr/model/tool/run (session parent name call-id arguments
                         request-grants execution-grants read-grants (o trace))
  (withs (tool (cwr/resolve-tool session)
          input (cwr/model/tool/input/convert arguments)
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
    (if (id 'running (std/field record 'state))
        (err 'delegated-action-outcome-unknown))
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

The [live Roller walkthrough](../../cwp/text-adventuring/live-roller-tool.rbel.md)
uses this function for an unseeded and a seeded roll.
