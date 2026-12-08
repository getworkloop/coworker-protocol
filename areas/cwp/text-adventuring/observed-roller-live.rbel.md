# Continue a coworker's work in one graph

This walkthrough sends two requests to a Codex coworker through one CWR graph.
The coworker calls Roller on the first request and uses the private tool result
on the second. Run it with a signed-in Codex CLI.

## Set up the adventure

The game master uses Codex. The pack also includes Roller, a software
coworker that can roll a die when the game master requests it.

```rbel code=dependencies
(load "../../cwr/adapters/codex-observation.rbel.md")
(load "../../cwr/runtime.rbel.md")
(load "pack.rbel.md")
(load "runtime-bindings.rbel.md")
(load "graph-setup.rbel.md")
(load "instances/pocket-monsters-scenario.rbel.md")
```

```rbel code=pack
(set cwr-codex-continuation/coworkers/gm (put 'default_integration '(gm-codex-integration) text-adventuring/gm-definition))
(set cwr-codex-continuation/pack
  (cwp/define-pack
    (list '(ref cwr-codex-continuation-adventure)
          (list 'includes (list (list 'roller roller/pack)))
          (list 'coworkers (list text-adventuring/you-definition cwr-codex-continuation/coworkers/gm))
          '(parameters ((scenario record)))
          (list 'resources text-adventuring/resources)
          '(capabilities (create--conversation send-message read-resource respond_to--message
                         publish-read-receipt add-reaction start-response acknowledge-inbox-item
                         publish-progress reply_to--message roll--die))
          (list 'required_grants text-adventuring/required-grants))))
```

## Connect the coworker's tools

The history wrapper counts reads so the walkthrough can check that Codex
actually browsed the conversation. The Roller callback submits the action
through CWR and records the returned value for comparison with the next reply.

```rbel code=tool-callbacks
(set cwr-codex-continuation/tool-calls 0)
(set cwr-codex-continuation/browse-calls 0)
(set cwr-codex-continuation/original-browse cwr/browse-shared-messages)
(def cwr-codex-continuation/browse (session conversation before grants)
  (set cwr-codex-continuation/browse-calls (+ cwr-codex-continuation/browse-calls 1))
  (cwr-codex-continuation/original-browse session conversation before grants))
(set cwr/browse-shared-messages cwr-codex-continuation/browse)
(set cwr-codex-continuation/value nil)
(set cwr-codex-continuation/parent nil)
(set cwr-codex-continuation/tool-invocation nil)
(def cwr-codex-continuation/trace (event)
  (if (id 'resolved (car event))
      (set cwr-codex-continuation/tool-invocation (last event))))
(def cwr-codex-continuation/roll (session invocation name call-id arguments)
  (set cwr-codex-continuation/tool-calls (+ cwr-codex-continuation/tool-calls 1))
  (set cwr-codex-continuation/parent invocation)
  (let outcome (safe (cwr/run-model-tool session invocation name call-id arguments
                        '(gm-roll-grant) '(roller-execute-grant) '(gm-read-grant) cwr-codex-continuation/trace))
    (if (and outcome (= 200 (std/field outcome 'status_code)))
        (do (set cwr-codex-continuation/value (std/field (std/field outcome 'result) 'value))
            (list t (prs cwr-codex-continuation/value)))
        (list nil "CWR rejected the roll."))))
```

The Roller declaration tells Codex which arguments the action accepts. The
provider supplies that declaration, the callback, and the game master's grants.

```rbel code=codex-provider
(set cwr-codex-continuation/roller-tools
  '(array (object ("type" "namespace") ("name" "cwp")
    ("description" "Coworker actions")
    ("tools" (array (object ("type" "function") ("name" "roller--roll--die")
      ("description" "Roll a die with an optional seed.")
      ("inputSchema" (object ("type" "object") ("additionalProperties" false)
        ("required" (array "sides"))
        ("properties" (object ("sides" (object ("type" "integer")))
                              ("seed" (object ("type" "integer")))))))))))))
(def cwr-codex-continuation/quiet (text) nil)
(set cwr-codex-continuation/provider
  (cwr/codex-observed-provider 'cwr-codex-continuation-session
    "You are the game master. Carry out the current CWR action and follow the player's request."
    '(gm-read-grant) '(gm-fulfill-grant) cwr-codex-continuation/roller-tools cwr-codex-continuation/roll cwr-codex-continuation/quiet))
```

## Create one graph and conversation

CWR selects the game master's Codex integration from the pack. Both requests
and the Roller action use this graph.

```rbel code=graph
(set cwr-codex-continuation/adapters
  (list '(rbel-session session nil)
        (list 'gm-software 'response text-adventuring/gm-software-respond)
        (list 'gm-codex 'response
          (fn (session invocation source conversation)
            (cwr-codex-continuation/provider session invocation 'respond_to--message
              (list (list 'source_message_ref source) (list 'conversation_ref conversation)) nil)))
        (list 'cwr/adapters/software 'action cwr/adapters/software)))
(set cwr-codex-continuation/graph
  (cwr/create-graph cwr-codex-continuation/pack
    (text-adventuring/setup 'cwr-codex-continuation-adventure 'cwr-codex-continuation-runtime
      text-adventuring/pocket-monsters/scenario)
    cwr-codex-continuation/adapters))
(set cwr-codex-continuation/session (cwr/open-session 'cwr-codex-continuation-runtime cwr-codex-continuation/graph 'you 'you-rbel-session))
(set cwr-codex-continuation/create (cwr/invoke cwr-codex-continuation/session (cwr/graph-resource-ref cwr-codex-continuation/graph 'conversations)
                       'create--conversation nil '(you-invocation-grant)))
(set cwr-codex-continuation/created (std/field (cwr/read-resource cwr-codex-continuation/session
  (cwr/await-outcome cwr-codex-continuation/session cwr-codex-continuation/create) 'latest '(you-read-grant)) 'data))
(set cwr-codex-continuation/conversation (std/field (std/field cwr-codex-continuation/created 'result) 'conversation_ref))
```

## Send two requests

`cwr-codex-continuation/send` posts a message, asks the game master to respond, and reads
the reply. It returns the reply text after CWR completes the invocation.

```rbel code=send
(def cwr-codex-continuation/send (id text)
  (withs (post (cwr/send-message cwr-codex-continuation/session cwr-codex-continuation/conversation
                 (list (list 'send_id id) (list 'text text)) '(you-invocation-grant))
          invocation (cwr/request-invocation cwr-codex-continuation/session 'gm 'respond_to--message
                       (list (list 'request_id id)
                             (list 'source_message_ref (std/field post 'message_ref)))
                       '(you-request-response-grant))
          outcome (std/field (cwr/read-resource cwr-codex-continuation/session
                     (cwr/await-outcome cwr-codex-continuation/session invocation) 'latest '(you-read-grant)) 'data))
    (if (no (= 200 (std/field outcome 'status_code))) (err 'observed-response-failed))
    (std/field (std/field (cwr/read-resource cwr-codex-continuation/session
      (std/field (std/field outcome 'result) 'reply_message_ref) 'latest '(you-read-grant)) 'data) 'text)))
```

The first request asks the game master to browse the conversation and call
Roller. Its shared reply contains only `READY`; the roll remains in its own
working conversation. The second request asks for that roll without another
tool call.

```rbel code=two-requests
(cwr/send-message cwr-codex-continuation/session cwr-codex-continuation/conversation
  '((send_id "earlier") (text "The path begins beside a river.")) '(you-invocation-grant))
(set cwr-codex-continuation/first (cwr-codex-continuation/send "first" "First use cwr_browse_conversation to read the shared conversation. Then use Roller to roll a d20 with seed 7. Remember the returned value for a later turn. For this reply say exactly READY."))
(set cwr-codex-continuation/first-child (car codex/server))
(set cwr-codex-continuation/first-thread (cadr (car codex/threads)))
(set cwr-codex-continuation/second (cwr-codex-continuation/send "second" "What number did Roller return when you rolled the die in your previous response? Reply with only that number. Do not call any tools."))
```

## Check the result

The requests must use the same Codex thread, and the second reply must match
the first tool result. The graph also records the Roller invocation and its
parent. History reads require a grant.

```rbel code=verify
(if (no (and (id cwr-codex-continuation/first-child (car codex/server))
             (= cwr-codex-continuation/first-thread (cadr (car codex/threads)))
             (= 1 (len codex/threads))))
    (err 'observed-thread-not-reused))
(codex/shutdown)
(if (no (= cwr-codex-continuation/first "READY")) (err 'observed-first-reply))
(if (no (= cwr-codex-continuation/tool-calls 1)) (err 'observed-tool-count))
(if (no (> cwr-codex-continuation/browse-calls 0)) (err 'observed-browse-not-called))
(if (no (= cwr-codex-continuation/second (prs cwr-codex-continuation/value))) (err 'observed-private-context-lost))
(let gm-session (cwr/open-session 'cwr-codex-continuation-runtime cwr-codex-continuation/graph 'gm 'gm-codex-integration)
  (withs (record (std/field (cwr/read-resource gm-session cwr-codex-continuation/tool-invocation
                              'latest '(gm-read-grant)) 'data)
          history (cwr/browse-shared-messages gm-session cwr-codex-continuation/conversation nil '(gm-read-grant))
          earlier (cwr/browse-shared-messages gm-session cwr-codex-continuation/conversation 2 '(gm-read-grant)))
    (if (no (and (= cwr-codex-continuation/parent (std/field record 'parent_invocation_ref))
                 (id 'gm (std/field record 'caller_ref))))
        (err 'observed-provenance-mismatch))
    (if (no (and (= 4 (len (std/field history 'messages)))
                 (= 1 (std/field history 'start))
                 (= 2 (len (std/field earlier 'messages)))
                 (no (safe (cwr/browse-shared-messages gm-session cwr-codex-continuation/conversation nil nil)))))
        (err 'observed-history-check-failed))))
(set cwr/browse-shared-messages cwr-codex-continuation/original-browse)
(pr "One CWR graph retained the coworker's private tool result across two requests." (list \lf))
```
