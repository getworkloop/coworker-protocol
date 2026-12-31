# Workloop

Workloop gives a team a shared conversation. An installation supplies
the people in the room. The first person can read the collection used
to start conversations. Everyone on the list participates in each one.

```rbel code
(namespace workloop)
(require "~@/areas/cwp/cwp.rbel.md")
```

Each person has one local session integration. The host decides who
may open it and which operations they can perform.

```rbel code
(define-function person (name)
  (cwp/define--coworker
    `((ref ,name)
      (integrations ((,name rbel-session session)))
      (default_integration ,name))))
(export person)
```

The collection holds participant references. [Pack composition](../../../areas/cwp/pack-composition.rbel.md)
qualifies each `cwp/ref` with the name chosen by the installation.
CWR creates the conversation and its messages later.

```rbel code
(define-function create--pack (members)
  (let participants (map members (function (name) `(cwp/ref ,name)))
    (cwp/define--pack
      `((ref ~workloop)
        (coworkers ,(map members person))
        (resources
          ((threads ((readers (,(first members)))
                     (data ((action create--conversation)
                            (participants ,participants)))))))
        (capabilities (create--conversation send-message read-resource))))))
(export create--pack)
```

Run `coworkers/bin/rbel test --dir resources/packs/workloop` from the repository root.
