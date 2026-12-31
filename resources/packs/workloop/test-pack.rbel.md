# Workloop publication

The reusable pack supplies typed relationships and no installation identities.

```rbel example=workloop-schema
(require "pack.rbel.md")
=> nil

(let assembled (cwp/compose--pack workloop/pack)
  (list (record/get assembled 'coworkers)
        (map (record/get (record/get assembled 'entity_schema) 'types) first)))
=> (nil (person coworker organization room grant room-message))
```

Only a committed grant enables the indexed role. Start a live query
before issuance, then revoke without editing the subject. Even an
actor with the issue and append capabilities cannot issue a grant
through another administrator’s organization.

```rbel example=workloop-indexed-role
(require "pack.rbel.md")
=> nil

(do
  (set spec '((name demo) (organization cwp://01940000-0000-7000-8000-000000000090)
              (people ((lee cwp://01940000-0000-7000-8000-000000000091)
                       (sam cwp://01940000-0000-7000-8000-000000000092)))
              (administrator lee) (conversation "Office")
              (operations ((lee (read-resource write-entities open-room append-rooms
                                 issue append-permissions revoke))
                           (sam (read-resource write-entities issue append-permissions)))))
       opened (workloop/open--team spec)
       graph (first opened) room (second opened) org (third opened)
       people (record/get spec 'people) recipient (record/get people 'sam)
       sam (cwr/open--session graph recipient)
       lee (cwr/open--session graph (record/get people 'lee))
       key '(demo grant 1))
  (try reason (workloop/issue sam org key room recipient) reason 'unexpected))
=> permission-denied

(do
  (set pin (cwp/revision-ref (record/get (record/get workloop/publication 'types) 'room))
       events nil
       stop (cwr/subscribe--entity-query sam '(sam)
              `(entity-query (id integer) (,pin (title text))) '((id 1))
              (function (status at value) (bel/push (list status value) events))))
  (workloop/issue lee org key room recipient)
  (cwr/mutate--entity lee key 'revoke nil '(lee))
  (stop)
  (reverse events))
=> ((ok nil) (ok ((title "Office"))) (ok nil))
```
