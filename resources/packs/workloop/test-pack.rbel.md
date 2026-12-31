# Workloop composition

An installation chooses the namespace and the roster. Only the first
person can read the collection. Both participate in the conversations
it creates.

```rbel example=workloop-roster
(require "pack.rbel.md")
=> nil

(with (team (workloop/create--pack '(lee sam))
       pack (cwp/define--pack `((ref ~office) (includes ((chat ,team)))))
       assembled (cwp/compose--pack pack))
  (list (record/get assembled 'coworkers)
        (record/get assembled 'resources)))
=> ((chat/lee chat/sam)
    ((chat/threads
       ((data ((action create--conversation)
               (participants (chat/lee chat/sam))))
        (readers (chat/lee))))))
```
