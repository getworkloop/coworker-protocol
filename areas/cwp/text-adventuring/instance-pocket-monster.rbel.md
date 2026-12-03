# Pocket Monsters graph

This setup supplies the starting scenario, game state, owner, and initial
grants for one adventure. The [pack](./pack.rbel.md) supplies the reusable
coworkers, actions, integrations, and resources. The [local bindings](./runtime-bindings.rbel.md)
supply adapter implementations. Loading this document explicitly assembles
one in-memory graph and runs no game turns or provider requests.

```rbel code=pocket-monster-graph-refs
(load "rbel.rbel.md")
(load "runtime-demo.rbel.md")
(load "pack.rbel.md")
(load "runtime-bindings.rbel.md")

(set pocket-monster/runtime 'pocket-monsters-runtime)
(set pocket-monster/@you/ref 'you)
(set pocket-monster/@gm/ref 'gm)
(set pocket-monster/@you/rbel-integration-ref 'you-rbel-session)
(set pocket-monster/@gm/person-integration-ref 'gm-person-integration)
(set pocket-monster/@gm/software-integration-ref 'gm-software-integration)
(set pocket-monster/@gm/codex-integration-ref 'gm-codex-integration)
(set pocket-monster/roller-ref 'roller)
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

## Starting data and initial authority

The owner supplies these initial values and grants when creating the graph.
Resource-ref bindings preserve the walkthrough's familiar names inside this
graph; another graph can use the same names with separate records and state.

```rbel code=pocket-monster-setup
(set pocket-monster/setup
  (list '(ref pocket-monsters)
        (list 'runtime_ref pocket-monster/runtime)
        (list 'owner_ref pocket-monster/@you/ref)
        (list 'parameters
          '((scenario "For this game, we want to play Pocket Monsters, a pokemon inspired game where you can live out pokemon but as a real person.")
            (game_state ((scene "The player is at the edge of a sunny meadow, with no monster companions yet. Something small rustles in the tall grass. A narrow trail leads toward a ruined watchtower. The adventure is waiting for the player's first move.")))))
        (list 'resource_refs
          (list (list 'conversations pocket-monster/conversations-ref)
                (list 'gm-inbox pocket-monster/@gm/inbox-ref)
                (list 'scenario pocket-monster/scenario-ref)
                (list 'game-state pocket-monster/game-state-ref)))
        '(execution_grants (((roller roller-software-integration) (roller-execute-grant))))
        (list 'grants
      (list
        (list 'roller-execute-grant pocket-monster/roller-ref
          '(execute--invocation complete--invocation))
        (list pocket-monster/@you/invocation-grant-ref pocket-monster/@you/ref
          '(create--conversation send-message read-resource))
        (list pocket-monster/@you/read-grant-ref pocket-monster/@you/ref
          '(read-resource))
        (list pocket-monster/@you/request-response-grant-ref pocket-monster/@you/ref
          '(respond_to--message))
        (list pocket-monster/@gm/read-grant-ref pocket-monster/@gm/ref
          '(read-resource))
        (list pocket-monster/@gm/read-receipt-grant-ref pocket-monster/@gm/ref
          '(publish-read-receipt))
        (list pocket-monster/@gm/react-grant-ref pocket-monster/@gm/ref
          '(add-reaction))
        (list pocket-monster/@gm/respond-grant-ref pocket-monster/@gm/ref
          '(start-response))
        (list pocket-monster/@gm/acknowledge-grant-ref pocket-monster/@gm/ref
          '(acknowledge-inbox-item))
        (list pocket-monster/@gm/publish-progress-grant-ref pocket-monster/@gm/ref
          '(publish-progress))
        (list pocket-monster/@gm/fulfill-grant-ref pocket-monster/@gm/ref
          '(reply_to--message))
        (list pocket-monster/@gm/roll-grant-ref pocket-monster/@gm/ref
          '(roll--die))))))
```

## Assemble the graph

Validation and template expansion finish before checkpoint zero is returned.
The graph is ready for sessions; the playing walkthrough creates the conversation
and submits its first message afterward.

```rbel code=assemble-pocket-monsters
(set pocket-monster/graph
  (cwr/create-graph text-adventuring/pack pocket-monster/setup text-adventuring/local-adapters))
(set pocket-monster/instance pocket-monster/graph)
```
