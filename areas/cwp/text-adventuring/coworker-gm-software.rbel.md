# Software game-master rule interpreter

The stock @gm can execute a rule supplied by the scenario. Custom coworkers
can reuse this interpreter with their own grants. Other moves receive a scope
explanation without rolling again.

```rbel code=software-gm-response
(namespace text-adventuring)
(define-function submit-reply (session invocation conversation text evidence grants)
  (cwr/request--invocation session conversation 'reply_to--message
    (list (list 'request_id (to-text invocation))
          (list 'fulfills_invocation_ref invocation)
          (list 'reply (list (list 'text text)))
          (list 'evidence_refs evidence))
    grants))

(define-function scenario (session grants)
  (let (actor graph) (cwr/resolve--session session)
    (cwr/read--resource session (cwr/get--graph-resource-ref graph 'scenario) grants)))

(define-function gm-software-respond (session invocation source conversation)
  (text-adventuring/rule-response session invocation source conversation
    '(gm-read-grant) '(gm-fulfill-grant) '(gm-roll-grant)))

(define-function rule-response (session invocation source conversation read-grants reply-grants roll-grants)
  (with (scenario (scenario session read-grants)
          rule (record/get scenario 'software_rule)
          message (cwr/read--resource session source read-grants))
    (if (= (record/get message 'text) (record/get rule 'move))
        (with (outcome-ref (cwr/request--roll session 'roller/coworker invocation
                             (record/get rule 'sides) (record/get rule 'seed) roll-grants)
                outcome (cwr/read--resource session outcome-ref read-grants)
                value (record/get (record/get outcome 'result) 'value))
          (submit-reply session invocation conversation
            (record/get rule (if (<= (record/get rule 'threshold) value) 'success 'failure))
            (list outcome-ref) reply-grants))
        (submit-reply session invocation conversation
          (append "My software rule handles this move: " (record/get rule 'move)
                  " Ask @gm to continue other actions.")
          nil reply-grants))))
(export submit-reply)
(export scenario)
(export gm-software-respond)
(export rule-response)
```
