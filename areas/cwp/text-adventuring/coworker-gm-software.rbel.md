# Software game-master rule interpreter

The stock @gm can execute a rule supplied by the scenario. Custom coworkers
can reuse this interpreter with their own grants. Other moves receive a scope
explanation without rolling again.

```rbel code=software-gm-response
(def text-adventuring/submit-reply (session invocation conversation text evidence grants)
  (cwr/request-invocation session conversation 'reply_to--message
    (list (list 'request_id (prs invocation))
          (list 'fulfills_invocation_ref invocation)
          (list 'reply (list (list 'text text)))
          (list 'evidence_refs evidence))
    grants))

(def text-adventuring/scenario (session grants)
  (let (actor graph) (cwr/demo-session session)
    (std/field (cwr/read-resource session (cwr/graph-resource-ref graph 'scenario)
                                'latest grants) 'data)))

(def text-adventuring/gm-software-respond (session invocation source conversation)
  (text-adventuring/rule-response session invocation source conversation
    '(gm-read-grant) '(gm-fulfill-grant) '(gm-roll-grant)))

(def text-adventuring/rule-response (session invocation source conversation read-grants reply-grants roll-grants)
  (withs (scenario (text-adventuring/scenario session read-grants)
          rule (std/field scenario 'software_rule)
          message (std/field (cwr/read-resource session source 'latest read-grants) 'data))
    (if (= (std/field message 'text) (std/field rule 'move))
        (withs (outcome-ref (cwr/demo-request-roll session 'roller/coworker invocation
                             (std/field rule 'sides) (std/field rule 'seed) roll-grants)
                outcome (std/field (cwr/read-resource session outcome-ref 'latest read-grants) 'data)
                value (std/field (std/field outcome 'result) 'value))
          (text-adventuring/submit-reply session invocation conversation
            (std/field rule (if (<= (std/field rule 'threshold) value) 'success 'failure))
            (list outcome-ref) reply-grants))
        (text-adventuring/submit-reply session invocation conversation
          (append "My software rule handles this move: " (std/field rule 'move)
                  " Ask @gm to continue other actions.")
          nil reply-grants))))
```
