# Abracadabra coworker graph

[[Abracadabra]] listens to a conversation and proposes concrete work for people
to review. This graph brings together the user, placeholders for local and
system audio coworkers, the Abracadabra proposer, a shared conversation, and
the proposer's inbox. A person decides whether to act on a proposal.

This graph is executable with the local CWR runtime. The local host provides model adapters and grants; the mic coworkers are placeholders.

```rbel code=load-runtime
(namespace nil)
(load "../../areas/cwp/cwp.rbel.md")
```

## Coworker behavior

The Abracadabra coworker looks for a concrete request in the conversation.
It returns a JSON array of proposals. An empty array means there is no new
request.

```rbel string bind=abracadabra/instructions
Find concrete requests for work in the conversation. Propose an action only
when someone asks for it now. Return [] for discussion, acknowledgements,
vague future ideas, or work already proposed. Do not invent requests or use
tools.

Return only a JSON array. Each proposal needs title, category, timestamp,
speaker, quote, detail, and confidence. Use the speaker's exact words for
quote. Use investigation, interface, code, or operations for category. Include
only proposals with confidence of at least 0.7.
```

## Respond to a message

An authorized coworker can request a response to a conversation message. A response
adapter supplies the `respond_to--message` action, using a shared CWP contract;
the integration connects that adapter to the coworker and its instructions.
CWR checks authorization before dispatch. The runtime supplies the shared response contract. Custom actions are declared
on the coworker.

## Declare the coworker

The coworker supplies its instructions and can express preferences for how
individual integrations execute its response action. An integration can replace those instructions when a provider needs different
guidance. The host determines what is available and permitted, and may override
execution preferences.

```rbel code=coworker
(set abracadabra/proposer
  (cwp/define--coworker
  (list '(ref proposer)
        (list 'instructions abracadabra/instructions)
        (list 'integrations
          (list '(proposer-codex
                   (adapter codex-response)
                   (config (model "gpt-6.1-terra") (reasoning-effort low)))
                (list 'proposer-apple '(adapter apple-response) '(config)
                  (list 'instructions
                    (append abracadabra/instructions
                      (list \lf)
                      "Evaluate the newest message for new requests, including follow-ups that refer to earlier messages. Do not repeat earlier proposals. Copy the timestamp and speaker from the transcript; never invent them. Return only valid JSON: close each proposal object once, then close the array.")))))
        '(default_integration proposer-codex))))
```

An integration binds the coworker to an adapter. Named integrations are compiled
to the runtime provider route; mic integrations remain unspecified.

An integration may declare `(instructions "...")` to replace the coworker
instructions for that provider. Without it, the coworker instructions apply.
The override applies to both responses and custom actions.

The default integration and its configuration express coworker preferences.
The default Codex adapter uses its configured model and reasoning-effort
preferences. A supplied host model function can override them; the host chooses
the provider when opening a graph.

## Declare the user and audio sources

The user starts and controls the session. The local and system mic coworkers
are placeholders for microphone and system-audio transcript sources. Their
integrations and capture configuration remain to be designed. A turn's source identifies the submitting coworker; its speaker label
is separate and need not identify a known person.

```rbel code=participants
(set abracadabra/user
  (cwp/define--coworker '((ref user) (integrations ((user-session rbel-session session))) (default_integration user-session))))
(set abracadabra/local-mic
  (cwp/define--coworker '((ref local-mic))))
(set abracadabra/system-mic
  (cwp/define--coworker '((ref system-mic))))
```

## Assemble and use the graph

The pack declares the user, audio coworkers, and proposer, along with their
conversation, proposer inbox, and capabilities. The host supplies graph identity, grants, and available integrations. `members` names the conversation relationship; the runtime also accepts
the older `participants` field.

```rbel code=pack
(set abracadabra/pack
  (cwp/define--pack
    (list '(ref abracadabra)
      (list 'coworkers (list abracadabra/user abracadabra/local-mic abracadabra/system-mic abracadabra/proposer))
      '(parameters nil)
      '(resources
        ((conversations ((data ((action create--conversation)
                                (members ((cwp/ref user) (cwp/ref local-mic) (cwp/ref system-mic) (cwp/ref proposer)))
                                (inboxes (((cwp/ref proposer) (cwr/resource proposer-inbox))))))
                         (readers (user))))
         (proposer-inbox ((data ((items nil))) (readers (proposer))))))
      '(capabilities (create--conversation send-message read-resource respond_to--message reply_to--message execute--invocation complete--invocation)))))
```

The host supplies the adapters, grants, and graph instance. The local [host](host.rbel.md) and [worker](worker.rbel.md) show one way to run this graph.
