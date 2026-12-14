# Pocket Monsters custom coworker

Pocket Monsters adds @monsterGM after the stock pack is instantiated. Its
software adapter uses the shared rule interpreter with its own grants. The
owner gives it access to the scenario and includes it in new conversations.
Loading this definition does not change any graph or run an adapter.

```rbel code=add-monster-game-master
(namespace nil)
(load "runtime-demo.rbel.md")
(load "coworker-gm-software.rbel.md")

(def pocket-monster/software-response (session invocation source conversation)
  (text-adventuring/rule-response session invocation source conversation
    '(software-gm-read-grant) '(software-gm-reply-grant) '(software-gm-roll-grant)))

(set pocket-monster/gm-definition
  (cwp/define--coworker
    (list '(ref monsterGM)
          (list 'actions
            (list (list 'respond_to--message text-adventuring/respond-to-message-action)))
          '(integrations ((software-gm-integration monster-software response)))
          '(default_integration software-gm-integration))))

(def pocket-monster/add-coworkers (owner)
  (let (actor graph) (cwr/resolve--session owner)
    (let resources (record/get (car (record/get (car graph) 'assembly_inputs)) 'resources)
      (cwr/extend--graph owner
        (list (list 'coworkers (list pocket-monster/gm-definition))
              (list 'resources
                (list
                  '(conversations
                    ((data ((action create--conversation)
                            (participants (you gm monsterGM))
                            (inboxes ((gm (cwr/resource gm-inbox))))))
                     (readers (you))))
                  (list 'scenario
                    (put 'readers '((gm monsterGM)) (record/get resources 'scenario)))
                  (list 'game-state
                    (put 'readers '((gm monsterGM)) (record/get resources 'game-state))))))
        '((grants ((software-gm-read-grant monsterGM (read-resource))
                   (software-gm-reply-grant monsterGM (reply_to--message))
                   (software-gm-roll-grant monsterGM (roll--die)))))
        (list (list 'monster-software 'response pocket-monster/software-response))))))
```
