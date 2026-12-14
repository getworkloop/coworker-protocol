# Software game-master rule interpreter

The stock @gm can execute a rule supplied by the scenario. Custom coworkers
can reuse this interpreter with their own grants. Other moves receive a scope
explanation without rolling again.

```rbel code=software-gm-response
(namespace nil)
(def text-adventuring/submit-reply (session invocation conversation text evidence grants)
  (cwr/request--invocation session conversation 'reply_to--message
    (list (list 'request_id (prs invocation))
          (list 'fulfills_invocation_ref invocation)
          (list 'reply (list (list 'text text)))
          (list 'evidence_refs evidence))
    grants))

(def text-adventuring/scenario (session grants)
  (let (actor graph) (cwr/resolve--session session)
    (record/get (cwr/read--resource session (cwr/get--graph-resource-ref graph 'scenario)
                                'latest grants) 'data)))

(def text-adventuring/gm-software-respond (session invocation source conversation)
  (text-adventuring/rule-response session invocation source conversation
    '(gm-read-grant) '(gm-fulfill-grant) '(gm-roll-grant)))

(def text-adventuring/rule-response (session invocation source conversation read-grants reply-grants roll-grants)
  (withs (scenario (text-adventuring/scenario session read-grants)
          rule (record/get scenario 'software_rule)
          message (record/get (cwr/read--resource session source 'latest read-grants) 'data))
    (if (= (record/get message 'text) (record/get rule 'move))
        (withs (outcome-ref (cwr/request--roll session 'roller/coworker invocation
                             (record/get rule 'sides) (record/get rule 'seed) roll-grants)
                outcome (record/get (cwr/read--resource session outcome-ref 'latest read-grants) 'data)
                value (record/get (record/get outcome 'result) 'value))
          (text-adventuring/submit-reply session invocation conversation
            (record/get rule (if (<= (record/get rule 'threshold) value) 'success 'failure))
            (list outcome-ref) reply-grants))
        (text-adventuring/submit-reply session invocation conversation
          (append "My software rule handles this move: " (record/get rule 'move)
                  " Ask @gm to continue other actions.")
          nil reply-grants))))
```
