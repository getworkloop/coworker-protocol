# Hello Assistant graph

This is a "hello world" for a [[CWP Graph]]: a person and a basic assistant using stock [[Codex]] can talk back and forth.

Start the REPL from the repository root with a signed-in Codex CLI on PATH or bundled with ChatGPT for macOS:

```sh
./coworkers/bin/rbel
```

Load this file with `(require "areas/cwr/scenarios/hello-assistant.rbel.md")`,
then call `(hello/say "Hello!")`. Loading creates an in-memory graph and
conversation; it does not start Codex. The first message starts a Codex app
server, which stays running for later messages. Each conversation keeps a private
Codex thread until the server stops. CWR supplies the current message and up
to four preceding messages in a synthetic tool result. Call `(hello/stop)` when
finished. Graph state lasts for the life of the REPL.

## Imports

Like all [[CWP definitions]], we'll kick off with importing CWP. The runtime
and adapters supply the operations used to run the graph.

```rbel code=imports
(namespace nil)
(require "~cwp")
(require "~cwr")
(require "~@/areas/cwr/adapters/codex-app-server.rbel.md")
(require "~@/areas/cwr/adapters/codex-model.rbel.md")
(require "~@/areas/cwr/assistant-defaults.rbel.md")
(require "~@/areas/cwr/adapters/software.rbel.md")
```

## Coworker declarations

The conversation has two participants. Hosts that supply a clock and a time-zone formatter let the assistant look up local times. The native REPL omits the time grant. You interact through the REPL, and the assistant uses the system's default Codex installation to respond.

The assistant uses the shared response action: it receives a source message
reference and returns a reply message reference.

```rbel code=coworkers
(set hello/coworker
  (cwp/define--coworker
    '((ref you)
      (integrations ((you/repl rbel-session session)))
      (default_integration you/repl))))
(set hello/assistant
  (cwp/define--coworker
    (list '(ref assistant)
          (list 'actions (list (list 'respond_to--message cwp/respond-to-message-action)))
          '(integrations ((assistant/codex codex-response provider)))
          '(native_tools
            ((assistant/codex ((name "clock--get--time") (target clock)
                               (action get--time) (integration clock/software)))))
          '(default_integration assistant/codex))))
```

```rbel example=coworker-identities
(list (record/get hello/coworker 'ref) (record/get hello/assistant 'ref))
=> (you assistant)
```

## Clock

The action reads the host clock once and asks the formatter to display that
instant in an IANA time zone. Both capabilities must be present before the
assistant can discover the action.

The model supplies a text field named `"timezone"`. The adapter passes
`((timezone "Asia/Tokyo"))` to the action and returns the formatted time
under the text key `"time"`. If the formatter returns empty text for an
invalid zone, the action fails.

```rbel code=clock
(define-function hello/time-input (input)
  (and (record? input) (= 1 (length input))
       (let value (record/get input 'timezone) (and value (string? value)))))
(define-function hello/time-output (input result)
  (and (record? result) (= 1 (length result))
       (let value (record/get result 'time) (and value (string? value)))))
(define-function hello/get-time (session invocation input)
  (let value (rbel/capability "format-time"
               (list (rbel/integer/to-text (rbel/now)) (record/get input 'timezone)))
    (if (not value) (error 'invalid-timezone))
    (record/create 'time value)))
(set hello/time-contract
  (list '(capability get--time)
        '(description "Current local date and time for an IANA timezone such as Asia/Tokyo.")
        '(input ((timezone (string) (required))))
        '(output ((time (string) (required))))
        '(progress nil)
        (list 'input_valid hello/time-input)
        (list 'output_valid hello/time-output)))
(set hello/clock
  (cwp/define--coworker
    (list '(ref clock)
          (list 'actions (list (list 'get--time hello/time-contract)))
          '(integrations ((clock/software cwr/adapters/software action)))
          '(default_integration clock/software)
          (list 'action_bindings (list (list 'clock/software 'get--time hello/get-time))))))
```

## Conversation resource

The collection creates conversations with both coworkers and an inbox for the
assistant. The conversation itself is created after the graph is assembled.

```rbel code=resources
(set hello/resources
  '((conversations
      ((data ((action create--conversation)
              (participants ((cwp/ref you) (cwp/ref assistant)))
              (inboxes (((cwp/ref assistant) (cwr/resource assistant-inbox))))))
       (readers (you))))
    (assistant-inbox ((data ((items nil))) (readers (assistant))))))
```

```rbel example=resource-names
(map hello/resources first)
=> (conversations assistant-inbox)
```

## Adapter bindings

The host uses CWR's inspectable local assistant bindings. The model function
initializes the server once and reuses it for sequential calls. If a turn
fails, it stops the server; the next call starts a fresh one.

```rbel code=adapters
(define-function hello/stop () (codex-app-server/stop-model))
(set hello/model-turn (codex-app-server/operation-runner))
(set hello/instructions
  (append "You are the assistant. Respond helpfully to the current cwr_deliver tool output. "
          "Use the source_message_ref to identify the request. Earlier messages are context only. "
          "For current information, discover actions with cwr_list_actions and use cwr_invoke_action. "
          "Base your answer on the returned result. "
          "You may call cwr_progress to signal work. Always publish your answer via cwr_reply "
          "exactly once, then stop. Plain text is private."))
(set hello/adapters
  (list '(rbel-session session nil)
    (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)
    (list 'codex-response 'provider
      (cwr/local-response-provider
        (function (conversation context instructions perform)
          (hello/model-turn conversation context instructions perform))
        hello/instructions))))
```

```rbel example=adapter-names
(map hello/adapters first)
=> (rbel-session cwr/adapters/software codex-response)
```

## Pack

The pack brings together the declarations and capabilities. It does not grant
permission or start an assistant.

```rbel code=pack
(set hello/pack
  (cwp/define--pack
    (list '(ref hello-pack)
          (list 'coworkers (list hello/coworker hello/assistant hello/clock))
          '(parameters nil)
          (list 'resources hello/resources)
          '(capabilities (get--time create--conversation send-message read-resource
                          respond_to--message reply_to--message publish-progress
                          execute--invocation complete--invocation)))))
```

```rbel example=pack-name
(record/get hello/pack 'ref)
=> hello-pack
```

## [[CWR]] example

The following setup runs the pack with the in-memory CWR. A signed-in Codex
installation is needed when a message is sent, not when the graph is created.

## Instance setup

The graph owner selects the local assistant defaults. They give the person
access to create and use a conversation and the assistant access to read,
reply, and execute its work. Hello Assistant also grants the assistant
permission to publish progress. Inspect or replace grants before graph creation.

```rbel code=setup
(set hello/setup
  (let setup (cwr/create--local-assistant-setup 'hello-graph 'hello-runtime 'you 'assistant 'assistant/codex)
    (put 'execution_grants
      (list (bel/cons '((clock clock/software) (clock-execute)) (record/get setup 'execution_grants)))
      (put 'grants
        (list (append '((assistant-progress assistant (publish-progress))
                        (clock-execute clock (execute--invocation complete--invocation)))
                      (if (and (= "available" (safe (rbel/capability "has-capability" "now")))
                               (= "available" (safe (rbel/capability "has-capability" "format-time"))))
                          '((assistant-time assistant (get--time))))
                      (record/get setup 'grants))) setup))))
```

```rbel example=graph-owner
(record/get hello/setup 'owner_ref)
=> you
```

## Graph and conversation setup

Create the graph, open the person's session, and create a shared conversation.

```rbel code=graph
(set hello/graph (cwr/create--graph hello/pack (record/get hello/setup 'owner_ref) hello/setup hello/adapters))
(set hello/session (cwr/open--session hello/graph 'you 'you/repl))
(set hello/conversation
  (cwr/create--conversation hello/session
    (cwr/get--graph-resource-ref hello/graph 'conversations)))
```

Let's make sure we have a conversation to use.

```rbel example=conversation-created
(~= hello/conversation nil)
=> t
```

## REPL function

Each call stores your message, requests a response, and returns the reply text.
The assistant receives the conversation through the current message.

```rbel code=say
(define-function hello/say (text)
  (cwr/send--prompt hello/session hello/conversation text))
```

Try `(hello/say "Hello!")`, then `(hello/say "What did I just say?")`.
The replies come from Codex and will vary. When you're done, call `(hello/stop)`
to stop the app server; another message will start it again.
