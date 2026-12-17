# Model tool calls

A model adapter calls `cwr/run--model-tool` with the active response and the
model's tool request. CWR checks the action contract, runs admitted work under
the executor's grant, and returns the recorded outcome.

## Convert the arguments

CWR turns JSON object keys into Bel symbols and reads decimal integer text
as Bel integers so the action validator can check it.

```rbel code=model-tools
(namespace cwr)
(define-function decode--model-tool-number (value)
  (if (and (pair? value) (identical? 'number (first value)))
      (let text (second value)
        (let digits (if (identical? \- (first text)) (rest text) text)
          (if (and digits (all? digits bel/digit)) (bel/read (list text)) value)))
      value))

(define-function decode--model-tool-input (arguments)
  (if (not (and (pair? arguments) (identical? 'object (first arguments))))
      (error 'expected-tool-argument-object))
  (map (rest arguments) (function ((name value)) (list (text-to-symbol name) (decode--model-tool-number value)))))

(export decode--model-tool-input)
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
(define-function run--model-tool (session parent name call-id arguments
                         request-grants execution-grants read-grants (optional trace))
  (with (tool (cwr/resolve--tool session)
          input (decode--model-tool-input arguments)
          invocation (cwr/request--tool session parent name call-id input request-grants)
          record (cwr/read--resource session invocation read-grants)
          actor (first (cwr/resolve--session session)))
    (if (not (and (= parent (record/get record 'parent_invocation_ref))
                 (identical? actor (record/get record 'caller_ref))))
        (error 'tool-invocation-context-mismatch))
    (if trace
        (trace (list 'resolved name 'input input
                     'admission (record/get record 'state)
                     'response parent 'invocation invocation)))
    (if (identical? 'pending (record/get record 'state))
        (let (actor graph integration) (cwr/get--session-binding session)
          (let executor (cwr/open--session graph
                          (record/get tool 'target) (record/get tool 'integration))
            (cwr/run--invocation executor invocation execution-grants))))
    (let outcome
         (cwr/read--resource session (cwr/await--outcome session invocation) read-grants)
      (if trace (trace (list 'outcome (record/get outcome 'status_code)
                              'result (record/get outcome 'result)
                              'response parent 'invocation invocation)))
      outcome)))
(export run--model-tool)
```

The [live Roller walkthrough](../../cwp/text-adventuring/live-roller-tool.rbel.md)
uses this function for an unseeded and a seeded roll.
