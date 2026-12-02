# Pocket Monsters instance fixture

The opening turn starts with @you as graph owner and @gm backed by a person.

```rbel code=pocket-monster-fixture-refs
(load "rbel.rbel.md")

(set pocket-monster/runtime 'pocket-monsters-runtime)
(set pocket-monster/@you/ref 'you)
(set pocket-monster/@gm/ref 'gm)
(set pocket-monster/@you/rbel-integration-ref 'you-rbel-session)
(set pocket-monster/@gm/person-integration-ref 'gm-person-integration)
(set pocket-monster/conversations-ref 'pocket-monsters-conversations)
(set pocket-monster/@gm/inbox-ref 'gm-inbox)
(set pocket-monster/scenario-ref 'pocket-monsters-scenario)
(set pocket-monster/game-state-ref 'pocket-monsters-game-state)
```

The walkthrough supplies these grant refs when making requests as @you or @gm.

```rbel code=pocket-monster-fixture-grant-refs
(set pocket-monster/@you/invocation-grant-ref 'you-invocation-grant)
(set pocket-monster/@you/read-grant-ref 'you-read-grant)
(set pocket-monster/@gm/read-grant-ref 'gm-read-grant)
(set pocket-monster/@gm/read-receipt-grant-ref 'gm-read-receipt-grant)
(set pocket-monster/@gm/react-grant-ref 'gm-react-grant)
(set pocket-monster/@gm/respond-grant-ref 'gm-respond-grant)
(set pocket-monster/@gm/acknowledge-grant-ref 'gm-acknowledge-grant)
(set pocket-monster/@gm/publish-progress-grant-ref 'gm-publish-progress-grant)
(set pocket-monster/@gm/fulfill-grant-ref 'gm-fulfill-grant)
```

The instance starts with a conversation collection, an empty @gm inbox, and
the scenario and game state @gm reads before replying.

```rbel code=pocket-monster-fixture-instance
(set pocket-monster/instance-fixture
  (list
    '(ref pocket-monsters)
    (list 'runtime_ref pocket-monster/runtime)
    (list 'owner_ref pocket-monster/@you/ref)
    (list 'bindings
      (list
        (list pocket-monster/@you/ref pocket-monster/@you/rbel-integration-ref)
        (list pocket-monster/@gm/ref pocket-monster/@gm/person-integration-ref)))
    (list 'grants
      (list
        (list pocket-monster/@you/invocation-grant-ref pocket-monster/@you/ref
          '(create--conversation send-message read-resource))
        (list pocket-monster/@you/read-grant-ref pocket-monster/@you/ref
          '(read-resource))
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
          '(reply_to--message))))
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
