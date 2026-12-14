# Hello Assistant graph

This is a "hello world" for a [[CWP Graph]]: a person and a basic assistant using stock [[Codex]] can talk back and forth.

Start the REPL from the repository root with a signed-in Codex CLI on PATH or bundled with ChatGPT for macOS:

```sh
./coworkers/bin/rbel
```

Load this file with `(load "areas/cwr/scenarios/hello-assistant.rbel.md")`,
then call `(hello/say "Hello!")`. Loading creates an in-memory graph and
conversation; it does not start Codex. The first message starts a Codex app
server, which stays running for later messages. Each message starts a fresh
Codex thread and supplies the conversation so far. Call `(hello/stop)` when
finished. Graph state lasts for the life of the REPL.

## Imports

Like all [[CWP definitions]], we'll kick off with importing CWP. The runtime
and adapters supply the operations used to run the graph.

```rbel code=imports
(namespace nil)
(unless (get 'cwp/define--pack globe id) (load "~cwp"))
(unless (get 'cwr/create--graph globe id) (load "~cwr"))
(load "~@/areas/cwr/adapters/codex-app-server.rbel.md")
(load "~@/areas/cwr/adapters/codex-model.rbel.md")
(load "~@/areas/cwr/assistant-defaults.rbel.md")
```

## Coworker declarations

The graph has two participants. You interact through the REPL, and the assistant uses the system's default Codex installation to respond.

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
          '(default_integration assistant/codex))))
```

```rbel example=coworker-identities
(list (record/get hello/coworker 'ref) (record/get hello/assistant 'ref))
=> (you assistant)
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
(def hello/stop () (codex-app-server/stop-model))
(set hello/model-turn codex-app-server/reusing-model-turn)
(set hello/instructions "You are the assistant. Respond helpfully to the conversation.")
(set hello/adapters
  (cwr/create--local-assistant-adapters 'codex-response
    (fn (key prompt instructions) (hello/model-turn key prompt instructions))
    'hello hello/instructions))
```

```rbel example=adapter-names
(map hello/adapters first)
=> (rbel-session codex-response)
```

## Pack

The pack brings together the declarations and capabilities. It does not grant
permission or start an assistant.

```rbel code=pack
(set hello/pack
  (cwp/define--pack
    (list '(ref hello-pack)
          (list 'coworkers (list hello/coworker hello/assistant))
          '(parameters nil)
          (list 'resources hello/resources)
          '(capabilities (create--conversation send-message read-resource
                          respond_to--message reply_to--message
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
reply, and execute its work. The resulting grant records can be inspected or
replaced before graph creation.

```rbel code=setup
(set hello/setup
  (cwr/create--local-assistant-setup 'hello-graph 'hello-runtime 'you 'assistant 'assistant/codex))
```

```rbel example=graph-owner
(record/get hello/setup 'owner_ref)
=> you
```

## Graph and conversation setup

Create the graph, open the person's session, and create a shared conversation.

```rbel code=graph
(when (get 'project/local-commands globe id)
  (set hello/setup (record/with hello/setup 'grants
    (cons '(local-post assistant (send-message)) (record/get hello/setup 'grants)))))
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
(def hello/say (text)
  (cwr/send--prompt hello/session hello/conversation text))
```

Try `(hello/say "Hello!")`, then `(hello/say "What did I just say?")`.
The replies come from Codex and will vary. When you're done, call `(hello/stop)`
to stop the app server; another message will start it again.
