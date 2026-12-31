# Workloop

Workloop publishes the types a team uses to share a conversation.
The installation owns the people, organization and grants. Including
this pack adds no people and grants no permissions.

```rbel code
(namespace workloop)
(require "~cwr")
(require "~cwp-entities/compile-entity.rbel.md")
(require "~entity-index")
```

## People and organizations

A human coworker uses the person’s UUID as the authenticated participant
and local row key. The coworker row points to the profile. The organization
names its administrator explicitly. Only that role can see the collection
where CWR appends grants.

```rbel code bind=person
'((name ~person) (fields ((name text))))
```

```rbel code bind=coworker
'((name ~coworker) (fields nil)
  (relationships ((profile (one ~person)) (account (one ~coworker))
                  (manager (one ~coworker))))
  (read-policy ((allow (account manager))
                (links ((profile (account manager)) (account (account manager)))))))
```

```rbel code bind=organization
'((name ~organization) (fields ((name text)))
  (relationships ((administrator (one ~coworker)))))
```

## Conversations and messages

A conversation is a room. A message is a `room-message` appended to that room.
Both use the same current grant index. The subject is the room itself
for a room read and the parent room for a post. CWR supplies the actor
for both the lookup and the author link.

```rbel code bind=grant-pin
'cwp://01940000-0000-7000-8000-000000000015@01940000-0000-7000-8000-000000000065
```

```rbel code bind=room
`((name ~room) (fields ((title text)))
  (relationships ((host (one ~organization) (inverse (ordered-many rooms)))))
  (read-policy ((allow (indexed)) (lookup (,grant-pin by-access self active))
                (fields (((title) (indexed))))))
  (mutations
    ((open-room ((mode create) (input ((host (ref ~organization)) (title text)))
                 (allow (can-append? actor (input host) rooms))
                 (set ((title (input title)))) (link ((host (input host)))))))))
```

```rbel code bind=room-message
`((name ~room-message) (fields ((text text)))
  (relationships ((author (one ~coworker))
                  (thread (one ~room) (inverse (ordered-many posts)))))
  (read-policy ((allow (indexed)) (lookup (,grant-pin by-access thread active))
                (fields (((text) (indexed))))
                (links ((author (indexed)) (thread (indexed))))))
  (mutations
    ((publish-post ((mode create) (input ((thread (ref ~room)) (text text)))
                    (allow (can-append? actor (input thread) posts))
                    (set ((text (input text))))
                    (link ((thread (input thread)) (author actor))))))))
```

## Grant read and send access

Issuing a grant requires the graph’s issue and append capabilities and
access to the organization’s permissions collection. CWR supplies the
issuer from the session. Only that issuer may revoke an active grant.
Neither mutation accepts an issuer or a caller-supplied state.

```rbel code bind=grant
'((name ~grant)
  (fields ((state (enum active revoked)) (access (enum read-and-send))))
  (relationships ((organization (one ~organization) (inverse (ordered-many permissions)))
                  (room (one ~room))
                  (issuer (one ~coworker))
                  (recipient (one ~coworker))))
  (indexes ((by-access ((keys (room recipient state))))))
  (read-policy ((allow (issuer recipient))
                (fields (((state access) (issuer recipient))))
                (links ((room (issuer recipient)) (recipient (issuer recipient))
                        (issuer (issuer recipient)) (organization (issuer))))))
  (mutations
    ((issue ((mode create)
             (input ((organization (ref ~organization)) (room (ref ~room))
                     (recipient (ref ~coworker))))
             (allow (can-append? actor (input organization) permissions))
             (set ((state (constant active)) (access (constant read-and-send))))
             (link ((organization (input organization)) (room (input room))
                    (issuer actor) (recipient (input recipient))))))
     (revoke ((mode update) (allow issuer)
              (require (= state (constant active)))
              (set ((state (constant revoked)))))))))
```

## Publish the definitions

These fixed UUIDv7 allocations keep the example reproducible. Each
type and each relationship has a distinct logical and revision slot.
The [entity compiler](../../../areas/cwp/compile-entity.rbel.md) checks
each declaration against its already published dependencies.

```rbel code
(define-function uuid (slot)
  (append "01940000-0000-7000-8000-0000000000" (to-text slot)))

(define-function allocate (owner key purpose)
  (let slot (record/get '((profile 20) (administrator 21) (author 22)
                         (thread 23) (organization 24) (room 25)
                         (issuer 26) (recipient 27) (host 28) (account 29) (manager 30)) key)
    (uuid (if (= purpose 'logical) slot (+ 50 slot)))))

(define-function publish (schema key slot definition)
  (with (id (append "cwp://" (uuid slot))
         pin (record/create 'type_ref (text-to-symbol id)
               'definition_ref (text-to-symbol (append id "@" (uuid (+ 50 slot)))))
         metadata (record/create 'publisher 'workloop 'pin pin)
         types (record/with (record/get schema 'types) key
                 (if (= key 'coworker) (record/with metadata 'participant t) metadata)))
    (when (= key 'person)
      (set types (record/with types key
                   (record/with (record/get types key) 'policy '((read readers))))))
    (cwp/compile--entity definition (record/create 'types types 'relationships nil)
                         allocate schema)))
```

The inverse fields become available after their children compile.
Publish the complete schema with those rules checked together.
Only the administrator may append to rooms and permissions.

```rbel code
(define-function finish (schema)
  (with (types (record/get schema 'types) org (record/get types 'organization)
         root (record/get types 'room)
         policy '((allow (administrator)) (fields (((name) (administrator))))
                  (links ((permissions (administrator)) (rooms (administrator))
                          (administrator (administrator)))))
         access (record/with (record/get root 'read-policy) 'links '((posts (indexed)))))
    (cwp/merge--entity-schemas nil
      (record/create 'types
        (record/with types 'organization (record/with org 'read-policy policy)
                           'room (record/with root 'read-policy access))
        'relationships (record/get schema 'relationships)))))
```

```rbel code bind=publication
(pipeline nil
  (publish 'person 10 person)
  (publish 'coworker 11 coworker)
  (publish 'organization 14 organization)
  (publish 'room 12 room)
  (publish 'grant 15 grant)
  (publish 'room-message 13 room-message)
  (finish))
```

```rbel code bind=pack
(cwp/define--pack
  `((ref ~workloop) (entity_schema ,publication)
    (capabilities (read-resource write-entities publish-post append-posts
                   open-room append-rooms issue append-permissions revoke))))
```

```rbel code
(export pack)
(export publication)
```

## Install a team

The installation supplies the UUIDs. The runtime binds each session
directly to its person’s reference. Only the reusable schema and
capabilities come from the included pack.

```rbel code
(define-function session-actor (id)
  (cwp/define--coworker
    `((ref ,id) (integrations ((,id local session))) (default_integration ,id))))

(define-function installation (spec)
  (cwp/define--pack
    `((ref ,(record/get spec 'name))
      (includes ((workloop ,pack)))
      (coworkers ,(map (record/get spec 'people)
                    (function ((name id)) (session-actor id)))))))
(export installation)
```

Only the trusted host seeds the directory. The graph grants bound the
operations a session may attempt. Room access still requires a successful
issue mutation. The optional extra actors and grants let the acceptance
test exercise an outsider and a separately authorized operation.

```rbel code
(define-function local-id (ref)
  (let text (symbol-to-text ref)
    (unless (and (starts-with? text "cwp://") (cwp/uuidv7? (drop text 6)))
      (error 'invalid-identity))
    (drop text 6)))

(define-function directory (people admin org)
  (let rows (list (list org (record/create 'name (symbol-to-text (first org)) 'administrator admin
                                             'permissions nil 'rooms nil)
                       (list admin)))
    (each (name id) people
      (with (key (local-id id) profile (list (first org) 'person key)
             member (list (first org) 'coworker key) readers (unique (list admin id)))
        (bel/push (list profile (record/create 'name (symbol-to-text name)) readers) rows)
        (bel/push (list member (record/create 'profile profile 'account id 'manager admin) readers) rows)))
    rows))

(define-function create--graph (spec (optional guests) (optional extra))
  (with (people (record/get spec 'people)
         admin (record/get people (record/get spec 'administrator))
         org (list (record/get spec 'name) 'organization (local-id (record/get spec 'organization)))
         base (installation spec)
         declared (record/with base 'coworkers
                    (append (record/get base 'coworkers) (map guests session-actor)))
         grants (map (record/get spec 'operations)
                  (function ((name actions)) (list name (record/get people name) actions)))
         setup (record/create 'ref (first org) 'runtime_ref 'local
                 'grants (append grants extra))
         graph (cwr/create--graph declared admin setup '((local session nil))))
    (cwr/commit--entities graph (directory people admin org))
    graph))
(export create--graph)
```

The administrator opens the room, then issues each named permission.
Grant keys come from the installation so changing roster order does
not change the target of a revocation.

```rbel code
(define-function issue (session organization key room recipient)
  (cwr/mutate--entity session key 'issue
    (record/create 'organization organization 'room room 'recipient recipient)
    (cwr/get--session-grants session)))
(export issue)

(define-function open--team (spec (optional guests) (optional extra))
  (with (graph (create--graph spec guests extra)
         people (record/get spec 'people)
         admin (cwr/open--session graph (record/get people (record/get spec 'administrator)))
         room (list (record/get spec 'name) 'room 1)
         org (list (first room) 'organization (local-id (record/get spec 'organization))))
    (cwr/mutate--entity admin room 'open-room
      (record/create 'host org 'title (record/get spec 'conversation))
      (cwr/get--session-grants admin))
    (each (name key) (record/get spec 'read-and-send)
      (issue admin org (list (first room) 'grant key) room (record/get people name)))
    (list graph room org)))
(export open--team)
```
