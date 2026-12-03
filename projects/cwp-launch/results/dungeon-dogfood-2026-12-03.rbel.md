```rbel code
(load "rbel.rbel.md")
```
```rbel example
```

# Dungeon Crawler play session

Loaded the prepared opening in code mode, then tried new player choices through the software game master. Saved with the REPL; the adventure load path below is adjusted relative to this file.

```rbel code
(load "../../../areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md")
```
```rbel example
(std/field dungeon-crawler/last-reply 'text)
=> "The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
"

```

## Examine the bell

```rbel code
(def dungeon-play/move (send-id text)
  (let post (cwr/send-message dungeon-crawler/you dungeon-crawler/conversation-ref
              (list (list 'send_id send-id) (list 'text text)) '(you-invocation-grant))
    (let response (cwr/request-invocation dungeon-crawler/you 'gm 'respond_to--message
                   (list (list 'request_id (append send-id "-response"))
                         (list 'source_message_ref (std/field post 'message_ref))
                         '(required_execution_integration_ref gm-software-integration))
                   '(you-request-response-grant))
      (let outcome (dungeon-crawler/read dungeon-crawler/you
                      (cwr/await-outcome dungeon-crawler/you response) '(you-read-grant))
        (dungeon-crawler/read dungeon-crawler/you
          (std/field (std/field outcome 'result) 'reply_message_ref) '(you-read-grant))))))
(set dungeon-play/bell
  (dungeon-play/move "dogfood-bell" "I examine the bronze bell without touching it. Are there any markings?"))
```
```rbel example
(std/field dungeon-play/bell 'text)
=> "The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
"

```

## Leave the crypt

```rbel code
(set dungeon-play/exit
  (dungeon-play/move "dogfood-exit" "I turn around and climb back out of the crypt into daylight."))
```
```rbel example
(std/field dungeon-play/exit 'text)
=> "The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
"
(std/field (dungeon-crawler/read dungeon-crawler/you
  (std/field dungeon-play/exit 'reply_to_message_ref) '(you-read-grant)) 'text)
=> "I turn around and climb back out of the crypt into daylight."
(std/field dungeon-play/exit 'author_ref)
=> gm
(len (std/field (dungeon-crawler/read dungeon-crawler/you dungeon-crawler/conversation-ref '(you-read-grant)) 'message_refs))
=> 8

```

## Inspect as the game master

The player's session cannot read the game-state resource. Read it through the game-master session instead.

```rbel example
(std/field (dungeon-crawler/read dungeon-crawler/gm dungeon-crawler/game-state-ref '(gm-read-grant)) 'scene)
=> "You stand at the bottom of worn stone steps beneath the ruined chapel.
Your torch lights a sealed stone door with an iron ring.
Water drips somewhere beyond it. You carry a rope.
"
(= (std/field dungeon-play/bell 'text) (std/field dungeon-play/exit 'text))
=> t

```

## Observed result

Free play is blocked: examining the bell and leaving the crypt both returned the same door-opening narration. The conversation recorded both player moves and replies as gm, but the game-state resource still contains the starting scene. The software handler does not inspect the player message. No live AI was called.
