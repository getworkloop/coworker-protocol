# Pocket Monsters graph fixture

The [Pocket Monsters walkthrough](./invocation-pocket-monster.rbel.md) loads
this fixture to give each run the same starting data. The fixture names the
runtime, the coworkers, their integrations, and the resources the opening uses.
@you owns the graph and plays from the RBel REPL. A person plays @gm.

```rbel code=pocket-monster-fixture-refs
(load "rbel.rbel.md")
(load "coworker-gm-codex.rbel.md")
(load "coworker-gm-software.rbel.md")
(load "coworker-roller-software.rbel.md")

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

```rbel code=pocket-monster-fixture-grant-refs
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

The conversation collection supplies the participants and subscribes @gm to
new messages. @gm’s inbox is empty at the start, and the scenario and game
state are available to @gm. Each resource lists its readers alongside its data.
The walkthrough creates the conversation and posts the opening message through
the [demo runtime](./runtime-demo.rbel.md).

```rbel code=pocket-monster-fixture-instance
(set pocket-monster/instance-fixture
  (list
    '(ref pocket-monsters)
    (list 'runtime_ref pocket-monster/runtime)
    (list 'owner_ref pocket-monster/@you/ref)
    (list 'bindings
      (list
        (list pocket-monster/@you/ref pocket-monster/@you/rbel-integration-ref)
        (list pocket-monster/@gm/ref pocket-monster/@gm/person-integration-ref)
        (list pocket-monster/roller-ref 'roller-software-integration)))
    (list 'software_responses
      (list
        (list (list pocket-monster/@gm/ref pocket-monster/@gm/software-integration-ref)
          (fn (session invocation source conversation)
            (text-adventuring/gm-software-respond session invocation conversation
              pocket-monster/roller-ref pocket-monster/@gm/roll-grant-ref
              pocket-monster/@gm/read-grant-ref pocket-monster/@gm/fulfill-grant-ref)))
        (list (list pocket-monster/@gm/ref pocket-monster/@gm/codex-integration-ref)
          (fn (session invocation source conversation)
            (text-adventuring/gm-codex-respond session invocation source conversation
              pocket-monster/@gm/read-grant-ref pocket-monster/@gm/fulfill-grant-ref)))))
    (list 'actions
      (list (list (list pocket-monster/roller-ref 'roll--die)
                  text-adventuring/roll-contract)))
    (list 'execution_grants
      (list (list (list pocket-monster/roller-ref 'roller-software-integration)
                  '(roller-execute-grant))))
    (list 'action_handlers
      (list (list (list pocket-monster/roller-ref 'roller-software-integration 'roll--die)
                  text-adventuring/roll-action)))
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
          '(roll--die))))
    (list 'resources
      (list
        (list pocket-monster/conversations-ref
          (list
            '(action create--conversation)
            (list 'participants
              (list pocket-monster/@you/ref pocket-monster/@gm/ref))
            (list 'inboxes
              (list (list pocket-monster/@gm/ref pocket-monster/@gm/inbox-ref))))
          (list pocket-monster/@you/ref))
        (list pocket-monster/@gm/inbox-ref '((items nil)) (list pocket-monster/@gm/ref))
        (list pocket-monster/scenario-ref
          '((text "For this game, we want to play Pocket Monsters, a pokemon inspired game where you can live out pokemon but as a real person."))
          (list pocket-monster/@gm/ref))
        (list pocket-monster/game-state-ref
          '((scene "The player is at the edge of a sunny meadow, with no monster companions yet. Something small rustles in the tall grass. A narrow trail leads toward a ruined watchtower. The adventure is waiting for the player's first move."))
          (list pocket-monster/@gm/ref))))))
```
