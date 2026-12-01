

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

## Resolve live and pinned runtime URLs

Initialize the same pack twice. Post through the first runtime URL
and read that message through its live URL and its new checkpoint URL.

```rbel example=runtime-urls
(set door-host (cwp-host "local.randalls-macbook-pro"))
(set hosted-door-pack
     (join (list 'bindings
                 (list 'roller 'roll
                       (fn (input)
                         (let pinned (cwp-pin door-host first-door)
                           (let captured (set during-roll-url pinned)
                             (list (join 'face (stuck-door-roll))))))))
           door-pack))
(set first-door (cwp-init door-host hosted-door-pack))
first-door
=> "cwp://local.randalls-macbook-pro/runtimes/1"
(set second-door (cwp-init door-host hosted-door-pack))
(= first-door second-door)
=> nil
(set url-scene (cwp-open (cwp-runtime-at door-host first-door) 'stuck-door))
(set before-url (cwp-pin door-host first-door))
(set url-attempt
     (cwp-post (cwp-runtime-at door-host first-door) url-scene 'player '(gm) "Open the door."))
(set after-url (cwp-pin door-host first-door))
after-url
=> "cwp://local.randalls-macbook-pro@4/runtimes/1"
(cwp-field 'body (cwp-read door-host "cwp://local.randalls-macbook-pro/runtimes/1" url-attempt))
=> "Open the door."
(cwp-field 'body (cwp-read door-host after-url url-attempt))
=> "Open the door."
(cwp-read door-host before-url url-attempt)
=> nil
(cwp-read door-host second-door url-attempt)
=> nil
url-attempt
=> "cwp://local.randalls-macbook-pro/runtimes/1/messages/1"
(cwp-field 'body (cwp-read door-host "cwp://local.randalls-macbook-pro/runtimes/1/messages/1"))
=> "Open the door."
(cwp-field 'body (cwp-read door-host "cwp://local.randalls-macbook-pro@4/runtimes/1/messages/1"))
=> "Open the door."
(cwp-read door-host "cwp://local.randalls-macbook-pro@3/runtimes/1/messages/1")
=> nil
(cwp-read door-host "cwp://local.randalls-macbook-pro/runtimes/2/messages/1")
=> nil
(set url-runtime (cwp-runtime-at door-host first-door))
(set url-outcome
     (cwp-invoke url-runtime 'gm 'roller 'roll '((sides . 6)) url-attempt))
(set url-reply (cwp-reply url-runtime 'gm '(player) url-attempt url-outcome "The door opens."))
(cwp-field 'reply-to (cwp-read door-host url-reply))
=> "cwp://local.randalls-macbook-pro/runtimes/1/messages/1"
(set linked-outcome (cwp-field 'based-on (cwp-read door-host url-reply)))
linked-outcome
=> "cwp://local.randalls-macbook-pro/runtimes/1/outcomes/1"
(set linked-invocation (cwp-field 'invocation (cwp-read door-host linked-outcome)))
linked-invocation
=> "cwp://local.randalls-macbook-pro/runtimes/1/invocations/1"
(cwp-field 'body (cwp-read door-host (cwp-field 'trigger (cwp-read door-host linked-invocation))))
=> "Open the door."
during-roll-url
=> "cwp://local.randalls-macbook-pro@5/runtimes/1"
(cwp-field 'type (cwp-read door-host "cwp://local.randalls-macbook-pro@5/runtimes/1/invocations/1"))
=> invocation
(cwp-read door-host "cwp://local.randalls-macbook-pro@5/runtimes/1/outcomes/1")
=> nil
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
