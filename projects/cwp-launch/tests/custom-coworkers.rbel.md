# Custom coworker turn

Pocket Monsters starts with the stock pack and adds @monsterGM before play.
Its software reply and child roll must name that custom coworker, while the
person and prepared AI turns retain the stock @gm identity.

```rbel code=custom-coworker-authorship
(require "~@/areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md")
(if (not (= '(you gm roller/coworker) pocket-monster/stock-coworkers))
    (error 'custom-coworker-in-stock-pack))
(if (not (and (= 'monsterGM (record/get pocket-monster/@you/berry-reply 'author_ref))
             (= pocket-monster/berry-message-ref
                (record/get pocket-monster/@you/berry-reply 'reply_to_message_ref))
             (= 'monsterGM (record/get pocket-monster/@you/berry-roll-invocation 'caller_ref))
             (= 'roller/coworker (record/get pocket-monster/@you/berry-roll-invocation 'executor_ref))
             (= 8 (record/get (record/get pocket-monster/@you/berry-roll-outcome 'result) 'value))))
    (error 'custom-coworker-turn-invalid))
'custom-coworker-checks-passed
```
