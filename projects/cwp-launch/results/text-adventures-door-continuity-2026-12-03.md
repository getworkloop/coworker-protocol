# Text adventures: REPL dogfood

Real REPL, stock Dungeon Crawler and custom-coworker Pocket Monsters, with live Codex.

## startup (0.059 seconds)

Observed:

````text
```rbel example
rbel example>
````

## load_both_play_guides (56.897 seconds)

Submitted:

````text
```
```rbel code
(load "areas/cwp/text-adventuring/play-dungeon-crawler.rbel.md")
(load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")
```
```rbel example
(map car (std/field (car dungeon-crawler/graph) 'bindings))
(map car (std/field (car pocket-monster/graph) 'bindings))

````

Observed:

````text
rbel example> ```
```rbel code
(load "areas/cwp/text-adventuring/play-dungeon-crawler.rbel.md")
(load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")
```
```rbel example
(map car (std/field (car dungeon-crawler/graph) 'bindings))
(map car (std/field (car pocket-monster/graph) 'bindings))
```
```rbel code
(load "areas/cwp/text-adventuring/play-dungeon-crawler.rbel.md")
(load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")
```
```rbel example
(map car (std/field (car dungeon-crawler/graph) 'bindings))
(map car (std/field (car pocket-monster/graph) 'bindings))

nil
nil
=> (you gm roller)
=> (you gm roller monsterGM)
rbel example>
````

## dungeon_live_opening (30.303 seconds)

Submitted:

````text
(dungeon-crawler/move "Let's play. I am Mira, and I carry a torch and a rope.")

````

Observed:

````text
rbel example> (dungeon-crawler/move "Let's play. I am Mira, and I carry a torch and a rope.")
I am working through what happens next.
I’m working through what happens next.
(dungeon-crawler/move "Let's play. I am Mira, and I carry a torch and a rope.")

=> "Mira, worn stone steps descend beneath the abandoned chapel to a sealed stone door. Your torchlight flickers across its weathered surface and iron ring. Beyond it, water drips at slow, uneven intervals. Your rope hangs at your side.

What do you do?"
rbel example>
````

## define_rule_turn (0.016 seconds)

Submitted:

````text
```
```rbel code
(def dogfood/rule-turn (play target integration text)
  (let (session conversation counter) play
    (withs (post (cwr/send-message session conversation
                   (list '(send_id "dogfood-rule") (list 'text text)) '(you-invocation-grant))
            invocation (cwr/request-invocation session target 'respond_to--message
                         (list '(request_id "dogfood-rule-response")
                               (list 'source_message_ref (std/field post 'message_ref))
                               (list 'required_execution_integration_ref integration))
                         '(you-request-response-grant))
            outcome (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                                'latest '(you-read-grant)) 'data)
            reply (std/field (cwr/read-resource session
                              (std/field (std/field outcome 'result) 'reply_message_ref)
                              'latest '(you-read-grant)) 'data)
            roll (std/field (cwr/read-resource session (car (std/field reply 'evidence_refs))
                                              'latest '(you-read-grant)) 'data))
      (list (list 'author (std/field reply 'author_ref))
            (list 'text (std/field reply 'text))
            (list 'roll (std/field (std/field roll 'result) 'value))
            (list 'reply_to (std/field reply 'reply_to_message_ref))))))
```
```rbel example

````

Observed:

````text
rbel example> ```
```rbel code
(def dogfood/rule-turn (play target integration text)
  (let (session conversation counter) play
    (withs (post (cwr/send-message session conversation
                   (list '(send_id "dogfood-rule") (list 'text text)) '(you-invocation-grant))
            invocation (cwr/request-invocation session target 'respond_to--message
                         (list '(request_id "dogfood-rule-response")
                               (list 'source_message_ref (std/field post 'message_ref))
                               (list 'required_execution_integration_ref integration))
                         '(you-request-response-grant))
            outcome (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                                'latest '(you-read-grant)) 'data)
            reply (std/field (cwr/read-resource session
                              (std/field (std/field outcome 'result) 'reply_message_ref)
                              'latest '(you-read-grant)) 'data)
            roll (std/field (cwr/read-resource session (car (std/field reply 'evidence_refs))
                                              'latest '(you-read-grant)) 'data))
      (list (list 'author (std/field reply 'author_ref))
            (list 'text (std/field reply 'text))
            (list 'roll (std/field (std/field roll 'result) 'value))
            (list 'reply_to (std/field reply 'reply_to_message_ref))))))
```
```rbel example
```
```rbel code
(def dogfood/rule-turn (play target integration text)
  (let (session conversation counter) play
    (withs (post (cwr/send-message session conversation
                   (list '(send_id "dogfood-rule") (list 'text text)) '(you-invocation-grant))
            invocation (cwr/request-invocation session target 'respond_to--message
                         (list '(request_id "dogfood-rule-response")
                               (list 'source_message_ref (std/field post 'message_ref))
                               (list 'required_execution_integration_ref integration))
                         '(you-request-response-grant))
            outcome (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                                'latest '(you-read-grant)) 'data)
            reply (std/field (cwr/read-resource session
                              (std/field (std/field outcome 'result) 'reply_message_ref)
                              'latest '(you-read-grant)) 'data)
            roll (std/field (cwr/read-resource session (car (std/field reply 'evidence_refs))
                                              'latest '(you-read-grant)) 'data))
      (list (list 'author (std/field reply 'author_ref))
            (list 'text (std/field reply 'text))
            (list 'roll (std/field (std/field roll 'result) 'value))
            (list 'reply_to (std/field reply 'reply_to_message_ref))))))
```
```rbel example

rbel example>
````

## dungeon_stock_software_door (60.092 seconds)

Submitted:

````text
(dogfood/rule-turn dungeon-crawler/play 'gm 'gm-software-integration "I push the stone door open.")

````

Observed:

````text
rbel example> (dogfood/rule-turn dungeon-crawler/play 'gm 'gm-software-integration "I push the stone door open.")
(dogfood/rule-turn dungeon-crawler/play 'gm 'gm-software-integration "I push the stone door open.")

=> ((author gm)
 (text
  "The stone door scrapes open. Your torch reveals a narrow stairway descending
into the crypt. A bronze bell hangs beside the first step. What do you do?
")
 (roll 8)
 (reply_to (dungeon-crawler message 5)))
rbel example>
````

## dungeon_live_after_open_door (124.449 seconds)

Submitted:

````text
(dungeon-crawler/move "I hold my torch through the open doorway. What do I see beyond it?")

````

Observed:

````text
rbel example> (dungeon-crawler/move "I hold my torch through the open doorway. What do I see beyond it?")
I am working through what happens next.
I’m working through what happens next.
(dungeon-crawler/move "I hold my torch through the open doorway. What do I see beyond it?")

=> "Your torch reveals wet stone steps descending to a shallow pool. Water drips from the ceiling, sending ripples across the reflection of an arched passage at the bottom. Beside the first step hangs the bronze bell, its clapper attached to a frayed cord within reach.

What do you do?"
rbel example>
````
