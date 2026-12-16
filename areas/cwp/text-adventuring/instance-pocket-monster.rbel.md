# Pocket Monsters graph

This setup supplies the scenario, owner, and initial
grants for one adventure. The [pack](./pack.rbel.md) supplies the reusable
coworkers, actions, integrations, and resources. The [local bindings](./runtime-bindings.rbel.md)
supply adapter implementations. Loading this document explicitly assembles
one in-memory graph and runs no game turns or provider requests.

```rbel code=pocket-monster-graph-refs
(namespace nil)
(require "runtime-demo.rbel.md")
(require "pack.rbel.md")
(require "runtime-bindings.rbel.md")
(require "graph-setup.rbel.md")
(require "pocket-monsters-coworkers.rbel.md")
(require "instances/pocket-monsters-scenario.rbel.md")

(set pocket-monster/runtime 'pocket-monsters-runtime)
(set pocket-monster/@you/ref 'you)
(set pocket-monster/@gm/ref 'gm)
(set pocket-monster/@you/rbel-integration-ref 'you-rbel-session)
(set pocket-monster/@gm/person-integration-ref 'gm-person-integration)
(set pocket-monster/software-gm-ref 'monsterGM)
(set pocket-monster/software-gm-integration-ref 'software-gm-integration)
(set pocket-monster/@gm/codex-integration-ref 'gm-codex-integration)
(set pocket-monster/roller-ref 'roller/coworker)
(set pocket-monster/conversations-ref 'pocket-monsters-conversations)
(set pocket-monster/@gm/inbox-ref 'gm-inbox)
(set pocket-monster/scenario-ref 'pocket-monsters-scenario)
(set pocket-monster/game-state-ref 'pocket-monsters-game-state)
```

The walkthrough passes grant refs with requests. Each grant below is assigned
to a coworker and names the operations that coworker may request. @you’s
invocation grant covers creating the conversation, sending a message, and
reading the stored result. @gm’s read grant lets them follow the inbox item
to the opening message.

```rbel code=pocket-monster-grant-refs
(set pocket-monster/@you/invocation-grant-ref 'you-invocation-grant)
(set pocket-monster/@you/read-grant-ref 'you-read-grant)
(set pocket-monster/@you/request-response-grant-ref 'you-request-response-grant)
(set pocket-monster/@gm/read-grant-ref 'gm-read-grant)
(set pocket-monster/@gm/read-receipt-grant-ref 'gm-read-receipt-grant)
(set pocket-monster/@gm/react-grant-ref 'gm-react-grant)
(set pocket-monster/@gm/respond-grant-ref 'gm-respond-grant)
(set pocket-monster/@gm/acknowledge-grant-ref 'gm-acknowledge-grant)
(set pocket-monster/@gm/publish-progress-grant-ref 'gm-publish-progress-grant)
(set pocket-monster/@gm/fulfill-grant-ref 'gm-fulfill-grant)
(set pocket-monster/@gm/roll-grant-ref 'gm-roll-grant)
```

## Assemble the graph

The stock graph is instantiated first. Pocket Monsters then adds @monsterGM
through an owner session. Explicit resource names retain the earlier
walkthrough's references; the runtime otherwise generates them.

```rbel code=pocket-monster-setup
(set pocket-monster/setup
  (put 'resource_refs
    (list (list (list 'conversations pocket-monster/conversations-ref)
                (list 'gm-inbox pocket-monster/@gm/inbox-ref)
                (list 'scenario pocket-monster/scenario-ref)
                (list 'game-state pocket-monster/game-state-ref)))
    (text-adventuring/setup 'pocket-monsters pocket-monster/runtime
      text-adventuring/pocket-monsters/scenario)))
(set pocket-monster/graph
  (cwr/create--graph text-adventuring/pack (record/get pocket-monster/setup 'owner_ref) pocket-monster/setup text-adventuring/local-adapters))
(set pocket-monster/stock-coworkers
  (map (record/get (first pocket-monster/graph) 'bindings) first))
(set pocket-monster/setup-owner
  (cwr/open--session pocket-monster/graph 'you 'you-rbel-session))
(pocket-monster/add-coworkers pocket-monster/setup-owner)
(set pocket-monster/instance pocket-monster/graph)
```
