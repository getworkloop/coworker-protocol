# Model tool calls

A model adapter calls `cwr/run--model-tool` with the active response and the
model's tool request. CWR checks the action contract, runs admitted work under
the executor's grant, and returns the recorded outcome.

## Convert the arguments

CWR turns JSON object keys into Bel symbols and reads decimal integer text
as Bel integers so the action validator can check it.

```rbel code=model-tools
(namespace nil)
(def cwr/decode--model-tool-number (value)
  (if (and (pair value) (id 'number (car value)))
      (let text (cadr value)
        (let digits (if (id \- (car text)) (cdr text) text)
          (if (and digits (all digit digits)) (read (list text)) value)))
      value))

(def cwr/decode--model-tool-input (arguments)
  (if (no (and (pair arguments) (id 'object (car arguments))))
      (err 'expected-tool-argument-object))
  (map (cdr arguments) (fn ((name value)) (list (sym name) (cwr/decode--model-tool-number value)))))

```

```rbel example=model-tool-input
(cwr/decode--model-tool-input '(object ("sides" 6)))
=> ((sides 6))
```

## Connect the action to its response

Pass the response session and the grants for requesting, executing, and reading
the action. CWR checks the recorded caller and parent before execution.
An optional trace reports the admission and outcome with both invocation IDs.

```rbel code=run-model-tool
(def cwr/run--model-tool (session parent name call-id arguments
                         request-grants execution-grants read-grants (o trace))
  (withs (tool (cwr/resolve--tool session)
          input (cwr/decode--model-tool-input arguments)
          invocation (cwr/request--tool session parent name call-id input request-grants)
          record (record/get (cwr/read--resource session invocation 'latest read-grants) 'data)
          actor (car (cwr/resolve--session session)))
    (if (no (and (= parent (record/get record 'parent_invocation_ref))
                 (id actor (record/get record 'caller_ref))))
        (err 'tool-invocation-context-mismatch))
    (if trace
        (trace (list 'resolved name 'input input
                     'admission (record/get record 'state)
                     'response parent 'invocation invocation)))
    (if (id 'pending (record/get record 'state))
        (let (actor graph integration) (cwr/get--session-binding session)
          (let executor (cwr/open--session (record/get (car graph) 'runtime_ref) graph
                          (record/get tool 'target) (record/get tool 'integration))
            (cwr/run--invocation executor invocation execution-grants))))
    (let outcome
         (record/get (cwr/read--resource session (cwr/await--outcome session invocation)
                       'latest read-grants) 'data)
      (if trace (trace (list 'outcome (record/get outcome 'status_code)
                              'result (record/get outcome 'result)
                              'response parent 'invocation invocation)))
      outcome)))
```

The [live Roller walkthrough](../../cwp/text-adventuring/live-roller-tool.rbel.md)
uses this function for an unseeded and a seeded roll.
