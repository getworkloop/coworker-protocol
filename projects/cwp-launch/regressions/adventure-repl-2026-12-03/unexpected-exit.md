# Text adventures: REPL dogfood

Real REPL, stock Dungeon Crawler and custom-coworker Pocket Monsters, with live Codex.

## startup (0.061 seconds)

Observed:

````text
```rbel example
rbel example> 
````

## load_both_play_guides (54.982 seconds)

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

## dungeon_live_opening (27.515 seconds)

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

=> "Mira, your torchlight flickers over a sealed stone door at the foot of the chapel steps. An iron ring hangs from its face; moisture beads along the threshold. Beyond the stone, water drips at uneven intervals. Your rope hangs at your side.

What do you do?"
rbel example> 
````

## pocket_live_opening (31.326 seconds)

Submitted:

````text
(pocket-monster/move "Let's play. I am Rowan. I crouch at the meadow edge and listen to the rustling without approaching.")

````

Observed:

````text
rbel example> (pocket-monster/move "Let's play. I am Rowan. I crouch at the meadow edge and listen to the rustling without approaching.")
I am working through what happens next.
I’m working through what happens next.
I’m working through what happens next.
(pocket-monster/move "Let's play. I am Rowan. I crouch at the meadow edge and listen to the rustling without approaching.")

=> "The rustling comes in uneven bursts, followed by a thin squeak and a faint metallic jingle. A few grass stems tremble several paces away, then go still. Whatever is hiding there hasn't emerged.

What does Rowan do?"
rbel example> 
````

## define_rule_turn (0.015 seconds)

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

## dungeon_stock_software_door (60.523 seconds)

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

## pocket_custom_software_berry (60.048 seconds)

Submitted:

````text
(dogfood/rule-turn pocket-monster/play 'monsterGM 'software-gm-integration "I step into the tall grass, crouch down, and offer the creature a berry.")

````

Observed:

````text
rbel example> (dogfood/rule-turn pocket-monster/play 'monsterGM 'software-gm-integration "I step into the tall grass, crouch down, and offer the creature a berry.")
(dogfood/rule-turn pocket-monster/play 'monsterGM 'software-gm-integration "I step into the tall grass, crouch down, and offer the creature a berry.")

=> ((author monsterGM)
 (text
  "The creature takes the berry and settles beside you. It seems willing to follow. Beyond the meadow, a narrow trail leads toward a ruined watchtower.
")
 (roll 8)
 (reply_to (pocket-monsters message 5)))
rbel example> 
````

## dungeon_live_examine_bell (121.762 seconds)

Submitted:

````text
(dungeon-crawler/move "I examine the bronze bell without touching it. What markings do I see?")

````

Observed:

````text
rbel example> (dungeon-crawler/move "I examine the bronze bell without touching it. What markings do I see?")
I am working through what happens next.
(dungeon-crawler/move "I examine the bronze bell without touching it. What markings do I see?")

=> "Beneath the green patina, three hooded figures bow their heads. An inscription circles the bell’s rim: **“One toll for the departed. Two for those who return.”** Its clapper hangs motionless; you find no other markings on the visible surface.

What do you do?"
rbel example> 
````

## pocket_live_watchtower (130.101 seconds)

Submitted:

````text
(pocket-monster/move "I let the creature follow at its own pace, and walk toward the ruined watchtower. What do we see at the entrance?")

````

Observed:

````text
rbel example> (pocket-monster/move "I let the creature follow at its own pace, and walk toward the ruined watchtower. What do we see at the entrance?")
I am working through what happens next.
I’m working through what happens next.
(pocket-monster/move "I let the creature follow at its own pace, and walk toward the ruined watchtower. What do we see at the entrance?")

=> "Ivy frames the watchtower’s entrance, where a crooked wooden door hangs open. Fresh muddy footprints cross the threshold. Inside, sunlight falls through a broken roof, and a faint blue glow pulses beneath a stone stairway.

Your small companion catches up beside you, then perks up at a soft tapping from within: three taps, a pause, then three more.

What does Rowan do?"
rbel example> 
````

## dungeon_live_leave (174.807 seconds)

Submitted:

````text
(dungeon-crawler/move "I decide to leave the crypt. I climb back to the chapel and step outside into daylight. What is around me now?")

````

Observed:

````text
rbel example> (dungeon-crawler/move "I decide to leave the crypt. I climb back to the chapel and step outside into daylight. What is around me now?")
I am working through what happens next.
I’m working through what happens next.
(dungeon-crawler/move "I decide to leave the crypt. I climb back to the chapel and step outside into daylight. What is around me now?")

=> "Daylight greets you outside the roofless chapel. Wind stirs long grass among leaning gravestones; a split yew shades the low churchyard wall. A winding path leads downhill toward patchwork fields and the smoking chimneys of a distant village. Behind you, the chapel doorway stands quiet.

What do you do?"
rbel example> 
````

## pocket_live_recall (120.382 seconds)

Submitted:

````text
(pocket-monster/move "Before entering, I pause beside my companion. Remind me how we met and what we know about this tower so far.")

````

Observed:

````text
rbel example> (pocket-monster/move "Before entering, I pause beside my companion. Remind me how we met and what we know about this tower so far.")
I am working through what happens next.

````

Stopped: REPL exited during pocket_live_recall
