# Local Dungeon Crawler bindings

Dungeon Crawler uses the same session and Roller adapters as Pocket Monsters.
Only the game-master narration changes. The software turn asks Roller for a
repeatable check and links its outcome as evidence. The Codex-named integration
retains a prepared dungeon reply for the demo; this file does not connect a
live AI provider.

## Reuse the shared adapters

Load the player session and Roller handlers before defining the dungeon's
responses. Each graph receives its own adapter registrations.

```rbel code=shared-dungeon-adapters
(load "runtime-bindings.rbel.md")
```

## Publish a response

A reply identifies the response invocation it fulfills. It can also cite a
stored outcome, so the reader can inspect the die roll behind the narration.

```rbel code=dungeon-submit-reply
(def dungeon-crawler/submit-reply (session invocation conversation text evidence)
  (cwr/request-invocation session conversation 'reply_to--message
    (list (list 'request_id (append "dungeon-reply-" (prs (caddr invocation))))
          (list 'fulfills_invocation_ref invocation)
          (list 'reply (list (list 'text text)))
          (list 'evidence_refs evidence))
    '(gm-fulfill-grant)))

```

## Resolve the stone door

Roller returns a d20 result. A value of at least 8 opens the door; a lower
value leaves it closed and reveals a clue. Seed 7 makes this demonstration
repeatable. Both branches cite the recorded roll outcome.

The two possible replies are text values that the door rule selects.

```rbel string id=dungeon-door-opens bind=dungeon-crawler/door-opens
The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
```

```rbel string id=dungeon-door-holds bind=dungeon-crawler/door-holds
The stone door holds fast. Beside its iron ring, your torch reveals three
shallow grooves in the stone. What do you try next?
```

```rbel code=dungeon-door-response
(def dungeon-crawler/respond-to-door (session invocation source conversation)
  (let outcome-ref (cwr/demo-request-roll session 'roller invocation 20 7 '(gm-roll-grant))
    (let outcome (std/field (cwr/read-resource session outcome-ref 'latest '(gm-read-grant)) 'data)
      (let value (std/field (std/field outcome 'result) 'value)
        (dungeon-crawler/submit-reply session invocation conversation
          (if (<= 8 value)
              dungeon-crawler/door-opens
              dungeon-crawler/door-holds)
          (list outcome-ref))))))

```

## Register the game-master handlers

The software integration uses the door rule above. The Codex-named integration
uses prepared narration until a live adapter is connected. The player session
and Roller keep their shared implementations.

```rbel string id=dungeon-prepared-reply bind=dungeon-crawler/prepared-reply
Far below, something taps twice against stone. The bronze bell remains still,
and a cold draft climbs the stairs. What do you do?
```

```rbel code=dungeon-adapter-registrations
(set dungeon-crawler/local-adapters
  (put 'gm-software (list 'response dungeon-crawler/respond-to-door)
    (put 'gm-codex
      (list 'response
        (fn (session invocation source conversation)
          (dungeon-crawler/submit-reply session invocation conversation
            dungeon-crawler/prepared-reply nil)))
      text-adventuring/local-adapters)))
```
