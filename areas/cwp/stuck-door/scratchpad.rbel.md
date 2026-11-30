

```rbel example
(load "./MAIN.rbel.md")
=> nil
(stuck-door-play "hi")
=> "The door sticks for a moment, then swings open."


(stuck-door-trace)
```

## Dispatch a door roll

The pack defines the roll contract and binds it to the roller. Opening
a conversation and posting a message each commit a checkpoint.

```rbel code
(load "./MAIN.rbel.md")
(load "../runtime.rbel.md")
```

```rbel example=runtime-door-turn
(set door-pack
     (list '(participants player gm roller)
           '(actions (roll (input (sides . symbol)) (output (face . symbol))))
           (list 'bindings (list 'roller 'roll (fn (input) (list (join 'face (stuck-door-roll))))))))
(set door-runtime (cwp-runtime door-pack))
(set door-scene (cwp-open door-runtime 'stuck-door))
(set before-post (cwp-checkpoint door-runtime))
(set attempt (cwp-post door-runtime door-scene 'player '(gm) "Open the door."))
(set after-post (cwp-checkpoint door-runtime))
(id before-post after-post)
=> nil
(cwp-resolve-at door-runtime before-post attempt)
=> nil
(cwp-field 'body (cwp-resolve-at door-runtime after-post attempt))
=> "Open the door."
(id after-post (cwp-checkpoint door-runtime))
=> t
(set roll-outcome
     (cwp-invoke door-runtime 'gm 'roller 'roll '((sides . 6)) attempt))
(set roll-record (cwp-resolve door-runtime roll-outcome))
(cwp-field 'status roll-record)
=> succeeded
(cwp-field 'output roll-record)
=> ((face . 4))
(set roll-invocation (cwp-resolve door-runtime (cwp-field 'invocation roll-record)))
(cwp-field 'action roll-invocation)
=> roll
(id (cwp-field 'trigger roll-invocation) attempt)
=> t
(set narration
     (cwp-reply door-runtime 'gm '(player) attempt roll-outcome
       (stuck-door-narrate (cwp-field 'face (cwp-field 'output roll-record)))))
(set narration-record (cwp-resolve door-runtime narration))
(cwp-field 'body narration-record)
=> "The door sticks for a moment, then swings open."
(cwp-field 'addressees narration-record)
=> (player)
(id (cwp-field 'reply-to narration-record) attempt)
=> t
(id (cwp-field 'based-on narration-record) roll-outcome)
=> t
```

## Dispatch an inventory lookup

A fresh runtime uses the same invocation and resolution operations for
an action with a different input and output.

```rbel example=runtime-inventory-lookup
(set inventory-pack
     (list '(participants requester clerk catalog)
           '(actions (lookup (input (item . symbol)) (output (shelf . symbol))))
           (list 'bindings
                 (list 'catalog 'lookup
                       (fn (input)
                         (if (id (cwp-field 'item input) 'lantern)
                             '((shelf . west))
                             (err 'unknown-item)))))))
(set inventory-runtime (cwp-runtime inventory-pack))
(set inventory-scene (cwp-open inventory-runtime 'inventory))
(set inquiry (cwp-post inventory-runtime inventory-scene 'requester '(clerk) "Where is the lantern?"))
(set lookup-outcome
     (cwp-invoke inventory-runtime 'clerk 'catalog 'lookup '((item . lantern)) inquiry))
(set lookup-record (cwp-resolve inventory-runtime lookup-outcome))
(cwp-field 'status lookup-record)
=> succeeded
(cwp-field 'output lookup-record)
=> ((shelf . west))
(set lookup-invocation
     (cwp-resolve inventory-runtime (cwp-field 'invocation lookup-record)))
(cwp-field 'action lookup-invocation)
=> lookup
(id (cwp-field 'trigger lookup-invocation) inquiry)
=> t
```
