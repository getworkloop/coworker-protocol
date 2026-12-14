# Abracadabra proposal graph

This document defines a small coworker graph for turning a conversation into
actions people can review. The graph brings together a caller, a proposal
coworker, their shared conversation, and the proposer's inbox. The caller
sends transcript messages; the proposer reads the conversation and replies
with proposals in a structured proposal format.

The pack declares the coworkers, their integrations, resources, and
capabilities. An instance supplies grants and adapter bindings.
`abracadabra/open` assembles the in-memory graph and opens a conversation;
`abracadabra/propose` sends it a transcript message. The host selects the Codex or Apple integration to generate a reply. A person reviews proposals before a host carries out approved work.

A host keeps one graph alive for each recording and uses
the recording path as its thread identity. Recovering a graph after a restart
is deferred. The local integration and a two-batch transcript test work;
live audio, viewer approval, and bridge dispatch still need verification.

## Intended integration design

The proposer defines what a response requires and may express a preference.
The host offers adapters and applies its policy. CWR resolves an authorized,
compatible integration for each invocation and records the requested and
selected integration. A caller may prefer or require an integration; an
unsatisfied requirement fails. A compatible explicit host selection takes
precedence over the coworker's hint. A preference may fall back only when
host policy permits and all requirements remain satisfied.

The following is an illustrative declaration, not executable RBel syntax.
The capability vocabulary and exact fields remain to be designed with CWP
and CWR; the current runtime does not perform this matching:

~~~text
coworker: proposer
  action: respond_to--message
  execution:
    requires: response generation with conversation context
    prefers: on-device inference
~~~

A host may offer an on-device Apple adapter and a Codex adapter. If policy
allows both, the host can explicitly select either compatible integration.
Without an explicit selection, CWR can use the coworker's hint among choices
allowed by host policy. If a caller requires an integration that cannot be
honored, CWR rejects the request. The precedence of a caller preference
versus a host preference remains open.

The caller sends a conversation message and requests a response from the
proposer. It does not call a provider. If a later invocation uses a different
integration, CWR supplies the conversation context that integration is
authorized to see, within access and context limits. Selection is recorded
before execution; an active invocation does not silently switch executors.

This older sketch is retained as historical context; the current design is in
abracadabra-graph.rbel.md. The runnable prototype below declares Codex and Apple
integrations and lets the host select a default at graph assembly. It does not
implement general preference matching, policy-based fallback, or automatic
context transfer.

## Load the runtime

CWR supplies conversation, action, and session operations. Loading it
defines those operations without contacting a model.

```rbel code=load-runtime
(namespace nil)
(load "../../areas/cwr/runtime.rbel.md")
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
including earlier proposals, and invokes the configured model function. It submits that reply
to the same conversation, fulfilling the invocation. A missing reply fails
the turn.

```rbel code=codex-turn pending
(def abracadabra/codex-turn (key prompt instructions)
  (codex/turn key prompt nil nil nil codex/progress instructions))
```

```rbel code=respond-to-transcript
(load "../../areas/cwr/adapters/model-response.rbel.md")
(def abracadabra/respond (model-turn session-id session invocation source conversation)
  (cwr/generate--model-response model-turn session-id session invocation source conversation
    abracadabra/prompt '(proposal-read) '(proposal-reply) abracadabra/trace-stage))
```

## Declare the response action

The caller requests `respond_to--message` with a source message reference.
A successful response identifies the reply message. CWR checks these fields
at the action boundary.

```rbel code=response-action
(set abracadabra/response-action cwp/respond-to-message-action)
(set abracadabra/propose-action
  (list '(capability propose--work)
        (list 'input_valid (fn (input) (string (record/get input 'text))))
        (list 'output_valid (fn (input output) (string (record/get output 'text))))))
(def abracadabra/run-custom (model-turn session-id session invocation input)
  (let context (record/get (cwr/read--resource session invocation 'latest '(proposal-read)) 'data)
    (list (list 'text
      (model-turn (prs (list 'abracadabra session-id invocation))
        (append "Action: " (prs (record/get context 'action)) " Input: " (prs input))
        abracadabra/prompt)))))
```

For example, the declared capability is the action the caller requests.

```rbel example=response-capability
(record/get abracadabra/response-action 'capability)
=> respond_to--message
```

## Proposed coworker definition

This is a proposed CWP declaration for discussion. The requirements and
preference fields and their vocabulary are not supported by the current
runtime. The host offers compatible integrations and CWR selects one for each
invocation according to policy, caller choice, and this coworker's hint.

```rbel pending=proposer-definition
(cwp/define--coworker
  (list '(ref proposer)
        (list 'actions (list (list 'respond_to--message abracadabra/response-action)))
        '(integrations
          ((proposer-response
            (mode response)
            (requires (response-generation conversation-context))
            (prefers (on-device)))))
        '(default_integration proposer-response)))
```

The on-device preference illustrates a possible hint; it is not an agreed
requirement for this coworker. This declaration does not name a provider or
select a specific host adapter. Exact syntax and capability vocabulary remain
open.

## Prototype graph pack

The prototype graph and its conversation flow are pending while this setup is
revisited.

The prototype below is retained as a reference. It has
not yet adopted the proposed declaration above.

The current pack contains a caller that sends messages and a proposer with
Codex and Apple response integrations. They share a conversation; the proposer
also has an inbox. The pack declares capabilities, while the setup below
provides grants for this instance.

```rbel pending=proposal-pack
(set abracadabra/pack
  (cwp/define--pack
    (list '(ref abracadabra)
          (list 'coworkers
            (list (cwp/define--coworker '((ref local-mic)))
                  (cwp/define--coworker '((ref system-mic)))
                  (cwp/define--coworker
                    '((ref caller) (integrations ((caller-session rbel-session session)))
                      (default_integration caller-session)))
                  (cwp/define--coworker
                    (list '(ref proposer)
                          (list 'actions (list (list 'respond_to--message abracadabra/response-action)
                                              (list 'propose--work abracadabra/propose-action)))
                          '(integrations ((proposer-codex codex-response provider)
                                          (proposer-apple apple-response provider)))
                          '(default_integration proposer-codex)))))
          '(parameters nil)
          '(resources
            ((conversations
              ((data ((action create--conversation)
                      (members ((cwp/ref caller) (cwp/ref local-mic) (cwp/ref system-mic) (cwp/ref proposer)))
                      (inboxes (((cwp/ref proposer) (cwr/resource proposer-inbox))))))
               (readers (caller))))
             (proposer-inbox ((data ((items nil))) (readers (proposer))))))
          '(capabilities (create--conversation send-message read-resource respond_to--message reply_to--message propose--work execute--invocation complete--invocation)))))
```

## Configure the graph instance

The setup lets the caller create and read a conversation, send messages, and
request responses. The proposer can read the conversation and reply. The host
binds each response integration to `abracadabra/respond` with its provider.

```rbel pending=proposal-setup
(set abracadabra/setup
  '((ref abracadabra-instance) (runtime_ref abracadabra-runtime) (owner_ref caller) (parameters nil)
    (grants ((caller-invoke caller (create--conversation send-message read-resource respond_to--message propose--work))
             (proposal-read proposer (read-resource))
             (proposal-reply proposer (reply_to--message))
             (proposal-execute proposer (execute--invocation complete--invocation))))
    (execution_grants (((proposer proposer-codex) (proposal-execute))
                       ((proposer proposer-apple) (proposal-execute))))))
(set abracadabra/session-id 'local)

```

## Create the graph and open a conversation

`abracadabra/open` assembles the graph, opens the caller's session, and
creates a conversation. It returns the session, conversation reference, and
a counter for request IDs. A host keeps that value for later messages. The
host selects the default integration when opening the graph; CWR uses it when
the caller does not require a specific integration.

```rbel pending=open-conversation
(def abracadabra/open ((o model-turn abracadabra/codex-turn) (o session-id abracadabra/session-id)
                       (o selected-integration 'proposer-codex) (o apple-turn apple/turn))
  (withs (adapters (list '(rbel-session session nil)
                    (list 'codex-response 'provider
                      (fn (session invocation action input contract)
                        (if (id action 'respond_to--message)
                            (abracadabra/respond model-turn session-id session invocation
                              (record/get input 'source_message_ref) (record/get input 'conversation_ref))
                            (abracadabra/run-custom model-turn session-id session invocation input))))
                    (list 'apple-response 'provider
                      (fn (session invocation action input contract)
                        (if (id action 'respond_to--message)
                            (abracadabra/respond apple-turn session-id session invocation
                              (record/get input 'source_message_ref) (record/get input 'conversation_ref))
                            (abracadabra/run-custom apple-turn session-id session invocation input)))))
          pack (put 'coworkers
                 (list (map (record/get abracadabra/pack 'coworkers) (fn (coworker)
                   (if (id (record/get coworker 'ref) 'proposer)
                       (put 'default_integration (list selected-integration) coworker)
                       coworker))))
                 abracadabra/pack)
          graph (cwr/create--graph pack abracadabra/setup adapters)
          session (cwr/open--session 'abracadabra-runtime graph 'caller 'caller-session)
          creation (cwr/invoke--action session (cwr/get--graph-resource-ref graph 'conversations)
                               'create--conversation nil '(caller-invoke))
          outcome (record/get (cwr/read--resource session (cwr/await--outcome session creation)
                                               'latest '(caller-invoke)) 'data))
    (list session (record/get (record/get outcome 'result) 'conversation_ref) (list 0))))
```

## Ask for a proposal

`abracadabra/propose` posts one transcript message, requests a response, and
returns the proposer's reply text. Successive calls with the same conversation
include earlier messages and replies. A host can validate and display the JSON reply.

```rbel pending=propose
(def abracadabra/propose (conversation text)
  (abracadabra/trace-stage "propose_start")
  (let (session ref counter) conversation
    (let number (xar counter (+ 1 (car counter)))
      (withs (post (cwr/send--message session ref
                     (list (list 'send_id (append "transcript-" (prs (car counter))))
                           (list 'text text)) '(caller-invoke))
              sent (abracadabra/trace-stage "transcript_saved")
              invocation (cwr/request--invocation session 'proposer 'respond_to--message
                           (list (list 'request_id (append "proposal-" (prs (car counter))))
                                 (list 'source_message_ref (record/get post 'message_ref)))
                           '(caller-invoke))
              dispatched (abracadabra/trace-stage "invocation_returned")
              outcome (record/get (cwr/read--resource session (cwr/await--outcome session invocation)
                                                  'latest '(caller-invoke)) 'data))
        (if (no (= 200 (record/get outcome 'status_code))) (err 'proposal-turn-failed))
        (record/get
          (record/get (cwr/read--resource session
            (record/get (record/get outcome 'result) 'reply_message_ref)
            'latest '(caller-invoke)) 'data) 'text)))))
```

For example, a caller can open a conversation and submit a request. Running
this example requires the Codex adapter and a signed-in Codex CLI. The reply's contents depend on the model.

```rbel pending=propose-a-heading-change
(let conversation (abracadabra/open)
  (abracadabra/propose conversation
    "00:00:03 me: Please change the demo heading to Abracadabra Live."))
```
