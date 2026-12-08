# Check Codex conversation continuation

This check runs the [two-request walkthrough](cwr-codex-continuation.rbel.md)
with a signed-in Codex CLI. It records the tool and history calls to check
the coworker's private context and CWR's action trail.

```sh
nix develop -c ./coworkers/bin/rbel --check areas/cwp/text-adventuring/codex-continuation-check.rbel.md
```

Load the same game master and Roller setup used by the walkthrough.

```rbel example=setup
(load "cwr-codex-continuation-setup.rbel.md")
```

The trace records the Roller invocation so the check can inspect its parent.

```rbel example=trace
(set continuation-check/tool-calls 0)
(set continuation-check/browse-calls 0)
(set continuation-check/value nil)
(set continuation-check/parent nil)
(set continuation-check/tool-invocation nil)
(set continuation-check/original-tool cwr/run-model-tool)
(set continuation-check/original-browse cwr/browse-shared-messages)

(def continuation-check/trace (event)
  (if (id 'resolved (car event))
      (set continuation-check/tool-invocation (last event))))

```

Count Roller calls and retain the returned value for comparison with the reply.

```rbel example=record-roll
(def continuation-check/run-tool (session parent name call-id arguments request-grants execution-grants read-grants (o trace))
  (set continuation-check/tool-calls (+ continuation-check/tool-calls 1))
  (set continuation-check/parent parent)
  (let outcome (continuation-check/original-tool session parent name call-id arguments
                  request-grants execution-grants read-grants continuation-check/trace)
    (set continuation-check/value (std/field (std/field outcome 'result) 'value))
    outcome))

```

Count history reads while passing them to CWR.

```rbel example=record-history
(def continuation-check/browse (session conversation before grants)
  (set continuation-check/browse-calls (+ continuation-check/browse-calls 1))
  (continuation-check/original-browse session conversation before grants))

(set cwr/run-model-tool continuation-check/run-tool)
(set cwr/browse-shared-messages continuation-check/browse)
```

The first reply keeps the result out of the shared conversation. The second
request asks the same coworker for the result without another tool call.

```rbel example=first-request
(cwr/send-message cwr-codex-continuation/session cwr-codex-continuation/conversation
  '((send_id "earlier") (text "The path begins beside a river.")) '(you-invocation-grant))
(set continuation-check/first
  (cwr-codex-continuation/send "first" "First use cwr_browse_conversation to read the shared conversation. Then use Roller to roll a d20 with seed 7. Remember the returned value for a later turn. For this reply say exactly READY."))
(set continuation-check/first-child (car codex/server))
(set continuation-check/first-thread (cadr (car codex/threads)))
```

The next request asks for the same roll from the coworker’s working thread.

```rbel example=second-request
(set continuation-check/second
  (cwr-codex-continuation/send "second" "What number did Roller return when you rolled the die in your previous response? Reply with only that number. Do not call any tools."))
```

The replies use one Codex thread and one Roller call. The recorded action
links back to the coworker's response, and history requires a read grant.

```rbel example=verify-thread
(if (no (and (id continuation-check/first-child (car codex/server))
             (= continuation-check/first-thread (cadr (car codex/threads)))
             (= 1 (len codex/threads))))
    (err 'continuation-thread-not-reused))
(codex/shutdown)
(if (no (= continuation-check/first "READY")) (err 'continuation-first-reply))
(if (no (= continuation-check/tool-calls 1)) (err 'continuation-tool-count))
(if (no (> continuation-check/browse-calls 0)) (err 'continuation-browse-not-called))
(if (no (= continuation-check/second (prs continuation-check/value))) (err 'continuation-context-lost))
```

Read the Roller invocation and shared history through the game master’s session.

```rbel example=verify-records
(let gm-session (cwr/open-session 'cwr-codex-continuation-runtime cwr-codex-continuation/graph 'gm 'gm-codex-integration)
  (withs (record (std/field (cwr/read-resource gm-session continuation-check/tool-invocation
                              'latest '(gm-read-grant)) 'data)
          history (cwr/browse-shared-messages gm-session cwr-codex-continuation/conversation nil '(gm-read-grant))
          earlier (cwr/browse-shared-messages gm-session cwr-codex-continuation/conversation 2 '(gm-read-grant)))
    (if (no (and (= continuation-check/parent (std/field record 'parent_invocation_ref))
                 (id 'gm (std/field record 'caller_ref))))
        (err 'continuation-provenance-mismatch))
    (if (no (and (= 4 (len (std/field history 'messages)))
                 (= 1 (std/field history 'start))
                 (= 2 (len (std/field earlier 'messages)))
                 (no (safe (cwr/browse-shared-messages gm-session cwr-codex-continuation/conversation nil nil)))))
        (err 'continuation-history-check-failed))))
```

Restore the CWR functions used by the check.

```rbel example=restore
(set cwr/run-model-tool continuation-check/original-tool)
(set cwr/browse-shared-messages continuation-check/original-browse)
(pr "One CWR graph retained the coworker's private tool result across two requests." (list \lf))
```
