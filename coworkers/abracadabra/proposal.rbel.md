# Abracadabra proposal graph

This document defines a small coworker graph for turning a conversation into
actions people can review. The graph brings together a caller, a proposal
coworker, their shared conversation, and the proposer's inbox. The caller
sends transcript messages; the proposer reads the conversation and replies
with proposals in a structured proposal format.

The pack declares the coworkers, their integrations, resources, and
capabilities. An instance supplies grants and adapter bindings.
`abracadabra/open` assembles the in-memory graph and opens a conversation;
`abracadabra/propose` sends it a transcript message. The proposer uses the
Codex adapter to generate a reply. A person reviews proposals before a host carries out approved work.

A host keeps one graph alive for each recording and uses
the recording path as its thread identity. Recovering a graph after a restart
is deferred. The local integration and a two-batch transcript test work;
live audio, viewer approval, and bridge dispatch still need verification.

## Load the runtime

CWR supplies conversation, action, and session operations. Loading it
defines those operations without contacting a model.

```rbel code=load-runtime
(load "../../areas/cwr/runtime.rbel.md")
(load "../../areas/cwr/adapters/codex.rbel.md")
(load "../../experiments/apple-model-host/apple.rbel.md")
```

## What the coworker proposes

The coworker looks for a concrete request in the conversation. Its reply is
a JSON array of proposals for a person to review. Each proposal names
the action, category, time, speaker, spoken words, detail, and confidence.
An empty array means there is no new request. A person decides whether to
run each proposal.

Each proposal describes its kind of work, its source, and confidence.
The conversation and earlier replies are supplied on each turn.

```rbel string bind=abracadabra/prompt
Find concrete requests for work in the conversation. Propose an action only
when someone asks for it now. Return [] for discussion, acknowledgements,
vague future ideas, or work already proposed. Do not invent requests or use
tools.

Return only a JSON array. Each proposal needs title, category, timestamp,
speaker, quote, detail, and confidence. Use the speaker's exact words for
quote. Use investigation, interface, code, or operations for category. Include
only proposals with confidence of at least 0.7.
```

## Trace a proposal

When tracing is enabled, the coworker writes stage markers to standard error.
The host timestamps them without including transcript contents.

```rbel code=trace-stage
(set abracadabra/trace nil)
(def abracadabra/trace-stage (name)
  (if abracadabra/trace
      (rbel/write-text (append "CWR_TRACE " name (list \lf)) rbel/stderr)))
```

## Respond to a transcript

CWR calls the responder with the proposer's session, the response invocation,
the source message, and its conversation. The coworker reads the conversation,
including earlier proposals, and asks Codex for a reply. It submits that reply
to the same conversation, fulfilling the invocation. A missing reply fails
the turn.

```rbel code=respond-to-transcript
(def abracadabra/codex-turn (key prompt instructions)
  (codex/turn key prompt nil nil nil codex/progress instructions))

(def abracadabra/respond (model-turn session-id session invocation source conversation)
  (abracadabra/trace-stage "response_start")
  (withs (thread (std/field (cwr/read-resource session conversation 'latest '(proposal-read)) 'data)
          history (map (fn (ref)
            (std/field (cwr/read-resource session ref 'latest '(proposal-read)) 'data))
            (std/field thread 'message_refs))
          traced (abracadabra/trace-stage "history_ready")
          history-text (prs history)
          history-serialized (abracadabra/trace-stage "history_serialized")
          key (prs (list 'abracadabra session-id conversation))
          key-ready (abracadabra/trace-stage "key_ready")
          prompt (append abracadabra/prompt (list \lf) "Conversation: " history-text)
          prompt-ready (abracadabra/trace-stage "prompt_ready")
          text (model-turn key prompt abracadabra/prompt))
    (abracadabra/trace-stage "model_returned")
    (if (no (and text (string text))) (err 'missing-proposal-response))
    (cwr/request-invocation session conversation 'reply_to--message
      (list (list 'request_id (prs invocation))
            (list 'fulfills_invocation_ref invocation)
            (list 'reply (list (list 'text text))))
      '(proposal-reply))))
```

## Declare the response action

The caller requests `respond_to--message` with a source message reference.
A successful response identifies the reply message. CWR checks these fields
at the action boundary.

```rbel code=response-action
(set abracadabra/response-action
  (list '(capability respond_to--message)
        (list 'input_valid (fn (input) (std/field input 'source_message_ref)))
        (list 'output_valid (fn (input output) (std/field output 'reply_message_ref)))))
```

For example, the declared capability is the action the caller requests.

```rbel example=response-capability
(std/field abracadabra/response-action 'capability)
=> respond_to--message
```

## Declare the graph's pack

The pack contains a caller that sends transcript messages and a proposer that
responds through the Codex adapter. They share a conversation; the proposer
also has an inbox. The pack declares capabilities, while the setup below
provides grants for this instance.

```rbel code=proposal-pack
(set abracadabra/pack
  (cwp/define-pack
    (list '(ref abracadabra)
          (list 'coworkers
            (list (cwp/define-coworker
                    '((ref caller) (integrations ((caller-session rbel-session session)))
                      (default_integration caller-session)))
                  (cwp/define-coworker
                    (list '(ref proposer)
                          (list 'actions (list (list 'respond_to--message abracadabra/response-action)))
                          '(integrations ((proposer-codex codex-response response)))
                          '(default_integration proposer-codex)))))
          '(parameters nil)
          '(resources
            ((conversations
              ((data ((action create--conversation)
                      (participants ((cwp/ref caller) (cwp/ref proposer)))
                      (inboxes (((cwp/ref proposer) (cwr/resource proposer-inbox))))))
               (readers (caller))))
             (proposer-inbox ((data ((items nil))) (readers (proposer))))))
          '(capabilities (create--conversation send-message read-resource respond_to--message reply_to--message)))))
```

## Configure the graph instance

The setup lets the caller create and read a conversation, send messages, and
request responses. The proposer can read the conversation and reply. The host
binds its response integration to `abracadabra/respond`.

```rbel code=proposal-setup
(set abracadabra/setup
  '((ref abracadabra-instance) (runtime_ref abracadabra-runtime) (owner_ref caller) (parameters nil)
    (grants ((caller-invoke caller (create--conversation send-message read-resource respond_to--message))
             (proposal-read proposer (read-resource))
             (proposal-reply proposer (reply_to--message))))))
(set abracadabra/session-id 'local)

```

## Create the graph and open a conversation

`abracadabra/open` assembles the graph, opens the caller's session, and
creates a conversation. It returns the session, conversation reference, and
a counter for request IDs. A host keeps that value for later messages.

```rbel code=open-conversation
(def abracadabra/open ((o model-turn abracadabra/codex-turn) (o session-id abracadabra/session-id))
  (withs (adapters (list '(rbel-session session nil)
                    (list 'codex-response 'response
                      (fn (session invocation source conversation)
                        (abracadabra/respond model-turn session-id session invocation source conversation))))
          graph (cwr/create-graph abracadabra/pack abracadabra/setup adapters)
          session (cwr/open-session 'abracadabra-runtime graph 'caller 'caller-session)
          creation (cwr/invoke session (cwr/graph-resource-ref graph 'conversations)
                               'create--conversation nil '(caller-invoke))
          outcome (std/field (cwr/read-resource session (cwr/await-outcome session creation)
                                               'latest '(caller-invoke)) 'data))
    (list session (std/field (std/field outcome 'result) 'conversation_ref) (list 0))))
```

## Ask for a proposal

`abracadabra/propose` posts one transcript message, requests a response, and
returns the proposer's reply text. Successive calls with the same conversation
include earlier messages and replies. A host can validate and display the JSON reply.

```rbel code=propose
(def abracadabra/propose (conversation text)
  (abracadabra/trace-stage "propose_start")
  (let (session ref counter) conversation
    (let number (xar counter (+ 1 (car counter)))
      (withs (post (cwr/send-message session ref
                     (list (list 'send_id (append "transcript-" (prs (car counter))))
                           (list 'text text)) '(caller-invoke))
              sent (abracadabra/trace-stage "transcript_saved")
              invocation (cwr/request-invocation session 'proposer 'respond_to--message
                           (list (list 'request_id (append "proposal-" (prs (car counter))))
                                 (list 'source_message_ref (std/field post 'message_ref))
                                 '(required_execution_integration_ref proposer-codex))
                           '(caller-invoke))
              dispatched (abracadabra/trace-stage "invocation_returned")
              outcome (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                                  'latest '(caller-invoke)) 'data))
        (if (no (= 200 (std/field outcome 'status_code))) (err 'proposal-turn-failed))
        (std/field
          (std/field (cwr/read-resource session
            (std/field (std/field outcome 'result) 'reply_message_ref)
            'latest '(caller-invoke)) 'data) 'text)))))
```

For example, a caller can open a conversation and submit a request. Running
this example requires the Codex adapter and a signed-in Codex CLI. The reply's contents depend on the model.

```rbel example=propose-a-heading-change
(let conversation (abracadabra/open)
  (abracadabra/propose conversation
    "00:00:03 me: Please change the demo heading to Abracadabra Live."))
```
