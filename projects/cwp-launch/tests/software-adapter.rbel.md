# Shared software adapter checks

Two coworkers use the same installed software adapter with distinct handlers.
Assembly leaves both handlers uncalled. Each invocation selects the handler
bound to its coworker, integration, and action.

```rbel code=shared-software-setup
(namespace text-adventuring)
(require "~@/areas/cwr/runtime.rbel.md")
(require "~@/areas/cwr/adapters/software.rbel.md")
(require "~@/areas/cwp/roller/pack.rbel.md")
(set software-check/first-calls 0)
(set software-check/second-calls 0)
(define-function software-check/first (session invocation input)
  (set software-check/first-calls (+ 1 software-check/first-calls))
  (roller/roll-action session invocation input))
(define-function software-check/second (session invocation input)
  (set software-check/second-calls (+ 1 software-check/second-calls))
  (roller/roll-action session invocation input))
(define-function software-check/coworker (ref integration handler)
  (cwp/define--coworker
    (list (list 'ref ref)
          (list 'actions (list (list 'roll--die roller/roll-contract)))
          (list 'integrations (list (list integration 'cwr/adapters/software 'action)))
          (list 'default_integration integration)
          (list 'action_bindings (list (list integration 'roll--die handler))))))
(set software-check/pack
  (cwp/define--pack
    (list '(ref shared-software-check)
          (list 'coworkers
            (list (software-check/coworker 'one 'one/software software-check/first)
                  (software-check/coworker 'two 'two/software software-check/second)))
          '(parameters nil) '(resources nil)
          '(capabilities (read-resource roll--die execute--invocation complete--invocation)))))
(set software-check/setup
  '((ref shared-software-check) (runtime_ref software-check-runtime) (owner_ref one)
    (parameters nil)
    (grants ((read one (read-resource)) (roll one (roll--die))
             (first-work one (execute--invocation complete--invocation))
             (second-work two (execute--invocation complete--invocation))))
    (execution_grants (((one one/software) (first-work))
                       ((two two/software) (second-work))))))
(set software-check/adapters
  (list (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
(set software-check/graph
  (cwr/create--graph software-check/pack (record/get software-check/setup 'owner_ref) software-check/setup software-check/adapters))
(if (not (= '(0 0) (list software-check/first-calls software-check/second-calls)))
    (error 'assembly-called-software))
(set software-check/caller
  (cwr/open--session software-check/graph 'one 'one/software))
(define-function software-check/roll (actor integration grant seed expected)
  (with (invocation (cwr/request--invocation software-check/caller actor 'roll--die
                       (list (list 'request_id (to-text actor))
                             (list 'required_execution_integration_ref integration)
                             (list 'input (list '(sides 20) (list 'seed seed)))) '(roll))
          executor (cwr/open--session software-check/graph actor integration)
          outcome (cwr/run--invocation executor invocation (list grant))
          data (cwr/read--resource software-check/caller outcome '(read)))
    (if (not (and (= 200 (record/get data 'status_code))
                 (= expected (record/get (record/get data 'result) 'value))))
        (error 'wrong-software-result))
    (if (not (= outcome (cwr/run--invocation executor invocation (list grant))))
        (error 'completed-software-repeated))))
(software-check/roll 'one 'one/software 'first-work 7 8)
(software-check/roll 'two 'two/software 'second-work 11 12)
(if (not (= '(1 1) (list software-check/first-calls software-check/second-calls)))
    (error 'wrong-software-handler-selected))
```

A malformed handler is rejected before graph creation can execute any work.

```rbel code=reject-software-handler
(set software-check/invalid
  (put 'coworkers
    (list (list (put 'action_bindings '(((one/software roll--die invalid)))
                    (first (record/get software-check/pack 'coworkers))))) software-check/pack))
(if (safe (list (cwp/define--pack software-check/invalid)))
    (error 'invalid-software-handler-defined))
(if (safe (list (cwr/create--graph software-check/invalid (record/get software-check/setup 'owner_ref) software-check/setup software-check/adapters)))
    (error 'invalid-software-handler-assembled))
(if (not (= '(1 1) (list software-check/first-calls software-check/second-calls)))
    (error 'rejected-assembly-called-software))
```

## Declared Roller tool calls

This check substitutes a scripted turn for the model. Inside a real
Pocket Monsters response invocation, it delivers the same declared Roller
call twice and checks that CWR returns the original invocation and outcome.

```rbel code=scripted-roller-setup
(require "~@/areas/cwp/text-adventuring/instance-pocket-monster.rbel.md")
(require "~@/areas/cwp/text-adventuring/play-session.rbel.md")
(require "~@/areas/cwr/adapters/tools.rbel.md")
(require "~@/areas/cwr/adapters/codex-app-server.rbel.md")

(set scripted-roller/parent nil)

(define-function scripted-roller/input (fields json)
  (let line (append "{\"method\":\"item/tool/call\",\"params\":{\"arguments\":" json "}}")
    (codex-app-server/use-transport nil (function (deadline) line))
    (let event (codex-app-server/with-tool-schema (json-schema/integer-record-schema fields t)
                  (function () (codex-app-server/receive nil)))
      (json-schema/integer-record-input fields (record/get (record/get event "params") "arguments")))))

(define-function scripted-roller/call (session parent name call-id (optional json))
  (let fields (record/get (cwr/resolve--tool session) 'input)
    (cwr/run--model-tool session parent name call-id
      (scripted-roller/input fields (or json "{\"sides\":6}"))
      '(gm-roll-grant) '(roller-execute-grant) '(gm-read-grant))))
```

The host rejects missing and non-integer arguments. Unknown fields cannot
silently disappear when provider names become action keys. CWR records a
400 for a die with no sides and a 403 for a caller without the roll grant.

```rbel code=scripted-roller-errors
(define-function scripted-roller/check-errors (session parent name fields)
  (let original codex-app-server/response-schema
    (unless (= '((sides 6) (seed 0)) (scripted-roller/input fields "{\"seed\":0,\"sides\":6}"))
      (error 'wrong-tool-input))
    (unless (= original codex-app-server/response-schema) (error 'leaked-tool-schema))
    (each invalid '("[]" "{}" "{\"sides\":\"6\"}" "{\"sides\":1.5}"
                    "{\"sides\":6,\"seed\":null}" "{\"sides\":6,\"extra\":1}")
      (when (safe (list (scripted-roller/input fields invalid))) (error 'invalid-tool-arguments))
      (unless (= original codex-app-server/response-schema) (error 'leaked-tool-schema))))
  (let invalid (scripted-roller/call session parent name "invalid" "{\"sides\":0}")
    (unless (= 400 (record/get invalid 'status_code)) (error 'invalid-roll-accepted)))
  (let denied (cwr/run--model-tool session parent name "denied" '((sides 6))
                 nil '(roller-execute-grant) '(gm-read-grant))
    (unless (= 403 (record/get denied 'status_code)) (error 'unauthorized-roll))))
```

An undeclared name must fail before admission. A seeded d20 must return
8 even when the provider retries with the fields in a different order.
Repeating an unseeded roll must leave the runtime checkpoint unchanged.

```rbel code=scripted-roller-turn
(define-function codex-tool-turn (session parent source conversation)
  (set scripted-roller/parent parent)
  (with (tool (cwr/resolve--tool session)
          name (append "cwp." (record/get tool 'name))
          before (first (cwr/get--graph-state pocket-monster/graph)))
    (if (or (safe (scripted-roller/call session parent "cwp.undeclared--roll--die" "unknown"))
            (not (= before (first (cwr/get--graph-state pocket-monster/graph)))))
        (error 'undeclared-tool-admitted))
    (scripted-roller/check-errors session parent name (record/get tool 'input))
    (let seeded (scripted-roller/call session parent name "seeded" "{\"seed\":7,\"sides\":20}")
      (unless (and (= 8 (record/get (record/get seeded 'result) 'value))
                   (= seeded (scripted-roller/call session parent name "seeded" "{\"sides\":20,\"seed\":7}")))
        (error 'seeded-tool-retry-failed)))
    (with (initial (scripted-roller/call session parent name "1")
            checkpoint (first (cwr/get--graph-state pocket-monster/graph))
            repeated (scripted-roller/call session parent name "1")
            invocation (cwr/read--resource session
                         (record/get initial 'invocation_ref) '(gm-read-grant)))
      (if (and (= initial repeated)
               (= checkpoint (first (cwr/get--graph-state pocket-monster/graph)))
               (identical? 'gm (record/get invocation 'caller_ref))
               (= parent (record/get invocation 'parent_invocation_ref))
               (= 200 (record/get initial 'status_code))
               (<= 1 (record/get (record/get initial 'result) 'value) 6))
          "Verified one @gm Roller invocation and one recorded unseeded result"
          (error 'unexpected-scripted-tool-outcome)))))
(export codex-tool-turn)
```

Drive the scripted turn through the same response entry point as the live
walkthrough.

```rbel code=check-scripted-roller
(if (= (text-adventuring/move (text-adventuring/open-play pocket-monster/graph) "Roll a d6.")
       "Verified one @gm Roller invocation and one recorded unseeded result")
    "Verified duplicate tool delivery"
    (error 'scripted-roll-reply-mismatch))
```

After the response completes, the same session cannot use it to start another
roll.

```rbel code=reject-closed-tool-parent
(let session (cwr/open--session pocket-monster/graph
                'gm 'gm-codex-integration)
  (let before (first (cwr/get--graph-state pocket-monster/graph))
    (if (or (safe (scripted-roller/call session scripted-roller/parent "cwp.roller--roll--die" "late"))
            (not (= before (first (cwr/get--graph-state pocket-monster/graph)))))
        (error 'closed-tool-parent-admitted)
        "Verified completed responses cannot start tool calls")))
(codex-app-server/use-transport nil nil)
'shared-software-adapter-checks-passed
```
