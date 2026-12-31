# Workloop

Workloop publishes the types a team uses to share a conversation.
The installation owns the people, organization and grants. Including
this pack adds no people and grants no permissions.

```rbel code
(namespace workloop)
(require "~cwr")
(require "~cwp-entities/compile-entity.rbel.md")
(require "~entity-index")
(require "~cwp-entities/entities/grant.rbel.md")
(require "identities.generated.rbel.md")

(define-function identity-ref (ids key)
  (or (record/get ids key) (error 'missing-identity)))

(define-function owned (name)
  (identity-ref workloop-identities/ids (text-to-symbol (append "~" name))))

(define-function pin-for (key)
  (let name (symbol-to-text key)
    (text-to-symbol (append (symbol-to-text (owned name)) "@"
      (drop (symbol-to-text (owned (append name "-revision"))) 6)))))
```

## People and organizations

A human coworker uses the person’s UUID as the authenticated participant
and local row key. The coworker row points to the profile. The organization
names its administrator explicitly. Only that role can see the collection
where CWR appends grants.

```rbel code bind=person
'((name ~person) (fields ((name (optional text)) (picture (optional text)))))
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

Each conversation has an ordered list of messages.
Both types use the same current grant index. The subject is the conversation itself
for a conversation read and the parent conversation for a post. CWR supplies the actor
for both the lookup and the author link.

```rbel code bind=grant-pin
(pin-for 'grant)
```

```rbel code bind=conversation
`((name ~conversation) (fields ((title text)))
  (relationships ((host (one ~organization) (inverse (ordered-many conversations)))))
  (read-policy ((allow (indexed)) (lookup (,grant-pin by-scope self ,(owned "read-messages") active))
                (fields (((title) (indexed))))))
  (mutations
    ((open-conversation ((mode create) (input ((host (ref ~organization)) (title text)))
                 (allow (can-append? actor (input host) conversations))
                 (lookup (,grant-pin by-authority host ,(owned "create-conversation") active nil))
                 (set ((title (input title)))) (link ((host (input host)))))))))
```

```rbel code bind=message
`((name ~message) (fields ((text text)))
  (relationships ((author (one ~coworker))
                  (conversation (one ~conversation) (inverse (ordered-many messages)))))
  (read-policy ((allow (indexed)) (lookup (,grant-pin by-scope conversation ,(owned "read-messages") active))
                (fields (((text) (indexed))))
                (links ((author (indexed)) (conversation (indexed))))))
  (mutations
    ((publish-message ((mode create) (input ((conversation (ref ~conversation)) (text text)))
                    (allow (can-append? actor (input conversation) messages))
                    (lookup (,grant-pin by-scope conversation ,(owned "send-message") active))
                    (set ((text (input text))))
                    (link ((conversation (input conversation)) (author actor))))))))
```

## Manage access

Use [CWP’s grant](../../../areas/cwp/entities/grant.rbel.md) with the
organization as authority and an optional conversation as the narrower scope.
A post needs both a readable parent and a send grant. Managing grants
and opening conversations require distinct organization capabilities.

```rbel code bind=grant
(cwp/grant grant-pin '~coworker '~organization '~conversation (owned "manage-access"))
```

## Publish the definitions

The [generated mapping](identities.generated.rbel.md) keeps a separate
logical ID and revision for each type and relationship. See the
[authoring workflow](../identities.md) before changing local names.
The [entity compiler](../../../areas/cwp/compile-entity.rbel.md) checks
each declaration against its already published dependencies.

```rbel code
(define-function allocate (owner key purpose)
  (let name (append "link-" (symbol-to-text key) (if (= purpose 'logical) "" "-revision"))
    (drop (symbol-to-text (owned name)) 6)))

(define-function publish (schema key definition)
  (with (pin (record/create 'type_ref (owned (symbol-to-text key))
                            'definition_ref (pin-for key))
         metadata (record/create 'publisher (if (= key 'grant) 'cwp 'workloop) 'pin pin)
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
Only the administrator may append to conversations and permissions.
Once the organization pin exists, bind the directory reference to it.
The current organization grant restricts profile reads in addition to
the existing profile link and the person row's reader list.

```rbel code
(define-function finish (schema)
  (with (types (record/get schema 'types) org (record/get types 'organization)
         root (record/get types 'conversation)
         profile (record/get types 'person)
         columns (record/with (record/get profile 'fields) 'directory (list 'ref (pin-for 'organization)))
         visibility `((allow (indexed)) (lookup (,grant-pin by-authority directory ,(owned "read-profile") active nil))
                      (fields (((name picture) (indexed)))))
         protected (record/with (record/without profile 'policy) 'fields columns 'read-policy visibility)
         policy '((allow (administrator)) (fields (((name) (administrator))))
                  (links ((permissions (administrator)) (conversations (administrator))
                          (administrator (administrator)))))
         access (record/with (record/get root 'read-policy) 'links '((messages (indexed)))))
    (cwp/merge--entity-schemas nil
      (record/create 'types
        (record/with types 'person protected 'organization (record/with org 'read-policy policy)
                           'conversation (record/with root 'read-policy access))
        'relationships (record/get schema 'relationships)))))
```

```rbel code bind=publication
(pipeline nil
  (publish 'person person)
  (publish 'coworker coworker)
  (publish 'organization organization)
  (publish 'conversation conversation)
  (publish 'grant grant)
  (publish 'message message)
  (finish))
```

```rbel code bind=pack
(cwp/define--pack
  `((ref ~workloop) (entity_schema ,publication)
    (capabilities (read-resource write-entities publish-message append-messages
                   open-conversation append-conversations issue append-permissions revoke))))
```

```rbel code
(export pack)
(export publication)
```

## Capabilities

A sender supplies the conversation in `conversation`. The
[compiler](../../../areas/cwp/compile-entity.rbel.md#describe-a-mutation-capability)
derives inputs and the completed result from the referenced mutation.
The target key stays separate from the input, just as it does in CWR.

```rbel code bind=send-message
'((ref ~workloop/send-message)
  (description "Post a message in a conversation.")
  (scope (input conversation))
  (mutation (~workloop/message publish-message)))
```

```rbel code bind=create-conversation
'((ref ~workloop/create-conversation)
  (description "Open a conversation in an organization.")
  (scope (input host))
  (mutation (~workloop/conversation open-conversation)))
```

Reading is a row policy. Managing access guards both issue and revoke.
Neither names a single creation mutation.

```rbel code bind=actions
(list (cwp/compile--capability publication (owned "send-message") send-message)
      (cwp/compile--capability publication (owned "create-conversation") create-conversation))
```

```rbel code
(define-function capability (name)
  (or (find actions (function (action) (= name (record/get (record/get action 'declaration) 'ref))))
      (error 'unknown-capability)))
(export capability)

(define-function capability-id (name)
  (if (= name '~workloop/read-messages) (owned "read-messages")
      (= name '~workloop/import-profile) (owned "import-profile")
      (= name '~workloop/read-profile) (owned "read-profile")
      (= name '~workloop/manage-access) (owned "manage-access")
      (record/get (capability name) 'id)))
(export capability-id)
```

## Conversation history

One query sets the maximum visible fields independently of any view.
The read capability takes the requested conversation as its scope.
The [compact and full views](views.rbel.md) supply only the fields
their controls use. CWR checks the selection against this ceiling and
applies the current grant and record policies on every evaluation.

```rbel code bind=conversation-history
`((id ,(owned "conversation-history")) (entity ~workloop/conversation)
  (select ((title t) (messages ((author t) (text t))))))
```

```rbel code bind=read-messages
`((id ,(owned "read-messages")) (scope (input conversation))
  (query ~workloop/conversation-history))
```

## Author profiles

Only a visible coworker profile link can lead to a name and picture.
The linked person checks the current directory grant. A missing profile
leaves the author identity visible. The compact view never follows it.

```rbel code bind=profile-query
`((id ,(owned "profile-query")) (entity ~workloop/coworker)
  (via profile) (select ((profile ((name t) (picture t))))))
```

```rbel code bind=read-profile
`((id ,(owned "read-profile")) (scope (input coworker))
  (query ~workloop/profile-query))
```

```rbel code bind=registry
(record/create 'queries (record/create '~workloop/conversation-history conversation-history
                                       '~workloop/profile-query profile-query)
               'read-capabilities (record/create '~workloop/read-messages read-messages
                                                 '~workloop/read-profile read-profile))
```

```rbel code
(export registry)
(define-function view (name)
  (require "views.generated.rbel.md")
  (or (record/get workloop-plans/views name) (error 'unknown-view)))
(export view)
```

## Install a team

The installation owns the names and display text. Resolve each actor
once, then use that same reference for the profile, account and grants.

```rbel code
(define-function local-id (ref)
  (let text (symbol-to-text ref)
    (unless (and (starts-with? text "cwp://") (cwp/uuidv7? (drop text 6)))
      (error 'invalid-identity))
    (drop text 6)))

(define-function ref (spec kind name)
  (list (record/get spec 'name) kind (local-id (identity-ref (record/get spec 'ids) name))))
(export ref)

(define-function resolve--team (spec ids)
  (with (names (record/get spec 'people)
         people (map names (function ((name display)) (list name (identity-ref ids name))))
         (org title admin) (record/get spec 'organization)
         conversations (record/get spec 'conversations)
         grants (record/get spec 'permissions))
    (unless (and (record? names) (record? conversations) (record? ids)
                 (= (length ids) (length (unique (map ids second))))
                 (get admin people) (get org ids)
                 (all? conversations (function ((key label)) (get key ids)))
                 (all? grants (function ((key actor scope action))
                   (and (get key ids) (get actor people)
                        (if (= scope org) (contains? '(~workloop/manage-access ~workloop/create-conversation ~workloop/read-profile ~workloop/import-profile) action)
                            (and (get scope conversations) (contains? '(~workloop/read-messages ~workloop/send-message) action)))))))
      (error 'invalid-identities))
    (record/with spec 'ids ids 'people people 'display-names names 'administrator admin)))
(export resolve--team)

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

Only the trusted host seeds the directory and the explicitly named
first management grant. The administrator relationship restricts
access to the permissions collection. Session operations are a ceiling.
Even a bound session needs a current grant for each protected action.

```rbel code
(define-function directory (spec admin org bootstrap)
  (with (title (second (record/get spec 'organization))
         key (ref spec 'grant (first bootstrap))
         root (record/create 'name title 'administrator admin 'permissions (list key) 'conversations nil)
         initial (record/create 'domain org 'authority org 'issuer admin 'recipient admin
                                'state 'active 'capability (owned "manage-access"))
         rows (list (list org root (list admin)) (list key initial (list admin))))
    (each (name id) (record/get spec 'people)
      (with (profile (ref spec 'person name) member (ref spec 'coworker name)
             readers (unique (list admin id)) display (record/get (record/get spec 'display-names) name))
        (bel/push (list profile (record/create 'name display 'directory org
                                        'picture nil) readers) rows)
        (bel/push (list member (record/create 'profile profile 'account id 'manager admin) readers) rows)))
    rows))

(define-function create--graph (spec guests extra)
  (with (people (record/get spec 'people)
         admin (record/get people (record/get spec 'administrator))
         base (installation spec)
         declared (record/with base 'coworkers
                    (append (record/get base 'coworkers) (map guests session-actor)))
         grants (map people (function ((name id))
                  (list name id (if (= id admin) (record/get pack 'capabilities)
                                    '(read-resource write-entities publish-message append-messages)))))
         setup (record/with registry 'ref (record/get spec 'name) 'runtime_ref 'local
                            'grants (append grants extra)))
    (cwr/create--graph declared admin setup '((local session nil)))))
```

Issue organization grants before creating conversations. Then grant access to
those conversations. The optional extra sessions and operation grants exercise
outsiders and excessive session capabilities in the acceptance tests.

```rbel code
(define-function issue (session authority key scope recipient capability)
  (cwr/mutate--entity session key 'issue
    (record/create 'authority authority 'scope scope 'recipient recipient 'capability capability)
    (cwr/get--session-grants session)))
(export issue)

(define-function open--team (spec (optional guests) (optional extra))
  (with (graph (create--graph spec guests extra)
         people (record/get spec 'people) manager (record/get spec 'administrator)
         id (record/get people manager) admin (cwr/open--session graph id)
         name (first (record/get spec 'organization)) org (ref spec 'organization name)
         grants (record/get spec 'permissions)
         bootstrap (find grants (function (entry) (= (rest entry) (list manager name '~workloop/manage-access))))
         conversations (record/get spec 'conversations))
    (unless bootstrap (error 'missing-management-grant))
    (cwr/commit--entities graph (directory spec id org bootstrap))
    (each (key who scope action) grants
      (when (and (= scope name) (not (= key (first bootstrap))))
        (issue admin org (ref spec 'grant key) nil (record/get people who) (capability-id action))))
    (each (key title) conversations
      (cwr/invoke--capability admin (capability '~workloop/create-conversation)
        (third (ref spec 'conversation key)) (record/create 'host org 'title title)))
    (each (key who scope action) grants
      (unless (= scope name)
        (issue admin org (ref spec 'grant key) (ref spec 'conversation scope) (record/get people who) (capability-id action))))
    (list graph (ref spec 'conversation (first (first conversations))) org)))
(export open--team)
```


## Import a profile explicitly

Both views read one local graph. There is no provider in the view
registry. Only this host operation contacts the author's coworker.
A directory import grant permits asking. The provider independently
authorizes the caller and decides what to return. Reading the local
copy still requires the local read grant and a visible profile link.

Use a provider session already bound to the caller and an executor
bound to the requested author. Keep only a name and a built-in picture
choice. A URL becomes nil, so rendering falls back to initials.
No link crosses graphs. The trusted writer preserves the original
directory and readers, and checks authorization again after dispatch.

```rbel code
(define-function import--profile (local author caller executor request-id)
  (with ((actor graph) (cwr/authorize--operation local 'write-entities (cwr/get--session-grants local))
         (sender remote) (cwr/resolve--session caller)
         (owner service) (cwr/resolve--session executor)
         key (list (record/get (first graph) 'ref) 'person (local-id author))
         row (first (cwr/latest-entry graph key))
         guard (list grant-pin 'by-authority 'directory (owned "import-profile") 'active nil))
    (unless (and row (= actor sender) (= author owner) (identical? remote service)
                 (cwr/indexed-role? graph actor row guard nil))
      (error 'permission-denied))
    (with (request (record/create 'request_id request-id 'input nil)
           invocation (cwr/request--invocation caller author 'share-profile request
                        (cwr/get--session-grants caller))
           receipt (if (record/get (cwr/read--resource caller invocation) 'final_outcome_ref)
                       (cwr/await--outcome caller invocation)
                       (cwr/run--invocation executor invocation (cwr/get--session-grants executor)))
           outcome (cwr/read--resource caller receipt)
           result (record/get outcome 'result) display (record/get result 'name)
           picture (record/get result 'picture))
      (unless (and (= 200 (record/get outcome 'status_code)) (string? display)
                   (= row (first (cwr/latest-entry graph key)))
                   (cwr/indexed-role? graph actor row guard nil))
        (error 'permission-denied))
      (cwr/commit--entities graph
        (list (list key (record/create 'directory (record/get (third (rest row)) 'directory)
                          'name display 'picture (when (= picture "initials") picture))
                    (third row))))
      key)))
(export import--profile)
```
