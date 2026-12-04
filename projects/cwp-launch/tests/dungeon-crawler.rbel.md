# Two adventures in one REPL

Create Pocket Monsters and retain a session before loading Dungeon Crawler.
Playing the dungeon must preserve that session and leave Pocket Monsters at
checkpoint zero. Dungeon narration and dice evidence belong to its own graph.

```rbel code=two-adventure-setup
(load "../../../areas/cwp/text-adventuring/instance-pocket-monster.rbel.md")
(set dungeon-check/pocket-session
  (cwr/open-session pocket-monster/runtime pocket-monster/graph 'gm 'gm-person-integration))
(set dungeon-check/pocket-state
  (std/field (cwr/read-resource dungeon-check/pocket-session pocket-monster/game-state-ref
                'latest '(gm-read-grant)) 'data))
(load "../../../areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md")

(if (no (= 'gm (std/field dungeon-crawler/last-reply 'author_ref)))
    (err 'stock-gm-authorship-lost))
(if (no (and (= 'gm (std/field dungeon-crawler/roll-invocation 'caller_ref))
             (= 8 (std/field (std/field dungeon-crawler/roll-outcome 'result) 'value))))
    (err 'stock-gm-dice-evidence-lost))
(if (no (= 0 (car (cwr/demo-state pocket-monster/graph)))) (err 'dungeon-changed-pocket-checkpoint))
(if (no (= dungeon-check/pocket-state
  (std/field (cwr/read-resource dungeon-check/pocket-session pocket-monster/game-state-ref
                'latest '(gm-read-grant)) 'data)))
    (err 'dungeon-replaced-pocket-session-or-state))
(if (= pocket-monster/scenario-ref dungeon-crawler/scenario-ref) (err 'scenario-refs-collided))
(if (no (= 'text-adventuring (std/field (car dungeon-crawler/graph) 'pack_ref)))
    (err 'dungeon-did-not-use-shared-pack))
(if (no (= 'text-adventuring (std/field (car pocket-monster/graph) 'pack_ref)))
    (err 'pocket-did-not-use-shared-pack))
(if (no (= '(you gm roller/coworker) pocket-monster/stock-coworkers))
    (err 'custom-coworker-in-stock-pack))
(if (no (= '(you gm roller/coworker)
           (map car (std/field (car dungeon-crawler/graph) 'bindings))))
    (err 'dungeon-added-custom-coworker))
(if (no (std/field (std/field (car pocket-monster/graph) 'bindings) 'monsterGM))
    (err 'pocket-custom-coworker-missing))
(if (std/field (std/field (car dungeon-crawler/graph) 'bindings) 'monsterGM)
    (err 'custom-coworker-leaked-to-dungeon))
```

Continue the dungeon as a person twice, inspect each result, and verify the
same conversation grows to eight messages. A bad local input must not admit
new work. Inspection must not run the software door handler again.

```rbel code=continue-and-inspect
(set dungeon-check/first-continuation
  (dungeon-crawler/person-turn "I inspect the bronze bell."
    "A thin cord runs from the bell into a crack in the ceiling. What do you do?"))
(if (no (= 200 (std/field dungeon-check/first-continuation 'status_code)))
    (err 'person-continuation-failed))
(set dungeon-check/second-continuation
  (dungeon-crawler/person-turn "I follow the cord with my torch."
    "The cord passes through a narrow stone channel toward a rusted mechanism. What do you do?"))
(if (no (= 200 (std/field dungeon-check/second-continuation 'status_code)))
    (err 'second-continuation-failed))
(if (no (= 8 (len (std/field
  (dungeon-crawler/read dungeon-crawler/you dungeon-crawler/conversation-ref '(you-read-grant))
  'message_refs)))) (err 'continuation-created-another-conversation))
(set dungeon-check/checkpoint (car (cwr/demo-state dungeon-crawler/graph)))
(if (safe (list (dungeon-crawler/person-turn nil "Missing move")))
    (err 'invalid-player-move-accepted))
(set dungeon-check/inspection
  (dungeon-crawler/read dungeon-crawler/you
    (std/field dungeon-crawler/roll-outcome 'invocation_ref) '(you-read-grant)))
(if (no (= dungeon-check/checkpoint (car (cwr/demo-state dungeon-crawler/graph))))
    (err 'inspection-or-invalid-input-changed-dungeon))
(if (no (= 0 (car (cwr/demo-state pocket-monster/graph))))
    (err 'continuation-changed-other-adventure))
'dungeon-isolation-checks-passed
```
