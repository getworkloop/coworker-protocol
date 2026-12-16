# Two adventures in one REPL

Create Pocket Monsters and retain a session before loading Dungeon Crawler.
Playing the dungeon must preserve that session and leave Pocket Monsters at
checkpoint zero. Dungeon narration and dice evidence belong to its own graph.

```rbel code=two-adventure-setup
(require "~@/areas/cwp/text-adventuring/instance-pocket-monster.rbel.md")
(set dungeon-check/pocket-session
  (cwr/open--session pocket-monster/graph 'gm 'gm-person-integration))
(set dungeon-check/pocket-state
  (cwr/read--resource dungeon-check/pocket-session pocket-monster/game-state-ref '(gm-read-grant)))
(require "~@/areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md")

(if (not (= 'gm (record/get dungeon-crawler/last-reply 'author_ref)))
    (err 'stock-gm-authorship-lost))
(if (not (and (= 'gm (record/get dungeon-crawler/roll-invocation 'caller_ref))
             (= 8 (record/get (record/get dungeon-crawler/roll-outcome 'result) 'value))))
    (err 'stock-gm-dice-evidence-lost))
(if (not (= 0 (first (cwr/get--graph-state pocket-monster/graph)))) (err 'dungeon-changed-pocket-checkpoint))
(if (not (= dungeon-check/pocket-state
  (cwr/read--resource dungeon-check/pocket-session pocket-monster/game-state-ref '(gm-read-grant))))
    (err 'dungeon-replaced-pocket-session-or-state))
(if (= pocket-monster/scenario-ref dungeon-crawler/scenario-ref) (err 'scenario-refs-collided))
(if (not (= 'text-adventuring (record/get (first dungeon-crawler/graph) 'pack_ref)))
    (err 'dungeon-did-not-use-shared-pack))
(if (not (= 'text-adventuring (record/get (first pocket-monster/graph) 'pack_ref)))
    (err 'pocket-did-not-use-shared-pack))
(if (not (= '(you gm roller/coworker) pocket-monster/stock-coworkers))
    (err 'custom-coworker-in-stock-pack))
(if (not (= '(you gm roller/coworker)
           (map (record/get (first dungeon-crawler/graph) 'bindings) first)))
    (err 'dungeon-added-custom-coworker))
(if (not (record/get (record/get (first pocket-monster/graph) 'bindings) 'monsterGM))
    (err 'pocket-custom-coworker-missing))
(if (record/get (record/get (first dungeon-crawler/graph) 'bindings) 'monsterGM)
    (err 'custom-coworker-leaked-to-dungeon))
```

Continue the dungeon as a person twice, inspect each result, and verify the
same conversation grows to eight messages. A bad local input must not admit
new work. Inspection must not run the software door handler again.

```rbel code=continue-and-inspect
(set dungeon-check/first-continuation
  (dungeon-crawler/person-turn "I inspect the bronze bell."
    "A thin cord runs from the bell into a crack in the ceiling. What do you do?"))
(if (not (= 200 (record/get dungeon-check/first-continuation 'status_code)))
    (err 'person-continuation-failed))
(set dungeon-check/second-continuation
  (dungeon-crawler/person-turn "I follow the cord with my torch."
    "The cord passes through a narrow stone channel toward a rusted mechanism. What do you do?"))
(if (not (= 200 (record/get dungeon-check/second-continuation 'status_code)))
    (err 'second-continuation-failed))
(if (not (= 8 (length (record/get
  (dungeon-crawler/read dungeon-crawler/you dungeon-crawler/conversation-ref '(you-read-grant))
  'message_refs)))) (err 'continuation-created-another-conversation))
(set dungeon-check/checkpoint (first (cwr/get--graph-state dungeon-crawler/graph)))
(if (safe (list (dungeon-crawler/person-turn nil "Missing move")))
    (err 'invalid-player-move-accepted))
(set dungeon-check/inspection
  (dungeon-crawler/read dungeon-crawler/you
    (record/get dungeon-crawler/roll-outcome 'invocation_ref) '(you-read-grant)))
(if (not (= dungeon-check/checkpoint (first (cwr/get--graph-state dungeon-crawler/graph))))
    (err 'inspection-or-invalid-input-changed-dungeon))
(if (not (= 0 (first (cwr/get--graph-state pocket-monster/graph))))
    (err 'continuation-changed-other-adventure))
'dungeon-isolation-checks-passed
```
