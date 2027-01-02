# Workloop publication

The reusable pack supplies typed relationships and no installation identities.

```rbel example=workloop-schema
(require "pack.rbel.md")
=> nil

(let assembled (cwp/compose--pack workloop/pack)
  (list (record/get assembled 'coworkers)
        (map (record/get (record/get assembled 'entity_schema) 'types) first)))
=> (nil (person coworker organization conversation grant message))
```

## Derive the interface

Changing a fixture mutation’s input changes the exposed contract.
A missing action or a scope unrelated to the append target must fail.

```rbel example=capability-contract
(require "pack.rbel.md")
=> nil

(do
  (set send (workloop/capability '~workloop/send-message)
       declaration (record/get send 'declaration)
       schema workloop/publication
       types (record/get schema 'types)
       message (record/get types 'message)
       action (record/get (record/get message 'mutations) 'publish-message)
       inputs (record/with (record/get action 'input) 'note '(optional text))
       changed (record/with message 'mutations
                 (record/create 'publish-message (record/with action 'input inputs)))
       fixture (cwp/merge--entity-schemas nil
                 (record/create 'types (record/with types 'message changed)
                                'relationships (record/get schema 'relationships))))
  (define-function derive (source spec)
    (cwp/compile--capability source (record/get send 'id) spec))
  (list (map (record/get send 'input) first)
        (map (record/get (derive fixture declaration) 'input) first)
        (try reason (derive schema (record/with declaration 'scope '(input text))) reason 'unexpected)
        (try reason (derive schema (record/with declaration 'mutation '(~workloop/message absent)))
             reason 'unexpected)))
=> ((conversation text) (conversation text note) invalid-capability invalid-capability)
```

## Check a grant on an open session

Sam has the operations needed to attempt an issue but cannot append
to Lee’s permissions. A live query tracks the current read grant,
including its absence. A separate archive capability uses the very
same CWP grant entity and index independently of the conversation read rule.

```rbel example=workloop-indexed-role
(require "pack.rbel.md")
=> nil

(do
  (set spec (workloop/resolve--team
              '((name demo) (organization (~org "Office" ~lee))
                (people ((~lee "Lee") (~sam "Sam")))
                (conversations ((~desk "Office")))
                (permissions ((~manage ~lee ~org ~workloop/manage-access)
                              (~create ~lee ~org ~workloop/create-conversation))))
              '((~org cwp://01940000-0000-7000-8000-000000000090)
                (~lee cwp://01940000-0000-7000-8000-000000000091)
                (~sam cwp://01940000-0000-7000-8000-000000000092)
                (~manage cwp://01940000-0000-7000-8000-000000000093)
                (~create cwp://01940000-0000-7000-8000-000000000094)
                (~desk cwp://01940000-0000-7000-8000-000000000095)))
       people (record/get spec 'people) recipient (record/get people '~sam)
       opened (workloop/open--team spec nil (list (list 'extra recipient '(issue append-permissions))))
       graph (first opened) conversation (second opened) org (third opened)
       sam (cwr/open--session graph recipient)
       lee (cwr/open--session graph (record/get people '~lee))
       key '(demo grant 1)
       read-id (workloop/capability-id '~workloop/read-messages))
  (try reason (workloop/issue sam org key conversation recipient read-id) reason 'unexpected))
=> permission-denied

(do
  (set types (record/get workloop/publication 'types)
       pin (cwp/revision-ref (record/get types 'conversation))
       events nil
       stop (cwr/subscribe--entity-query sam '(~sam)
              `(entity-query (id uuid) (,pin (title text))) (record/create 'id (third conversation))
              (function (status at value) (bel/push (list status value) events))))
  (workloop/issue lee org key conversation recipient read-id)
  (cwr/mutate--entity lee key 'revoke nil '(~lee))
  (stop)
  (reverse events))
=> ((ok nil) (ok ((title "Office"))) (ok nil))

(do
  (set grant-pin (record/get (cwp/resolve--entity-name workloop/publication nil '~cwp/grant) 'definition_ref))
  (define-function archive? ()
    (if (cwr/indexed-role? graph recipient (first (cwr/latest-entry graph conversation))
          (list grant-pin 'by-scope 'self 'archive 'active) nil) t nil))
  (workloop/issue lee org '(demo grant 2) conversation recipient 'archive)
  (set allowed (archive?))
  (cwr/mutate--entity lee '(demo grant 2) 'revoke nil '(~lee))
  (list allowed (archive?)))
=> (t nil)

(do
  (set admin (record/get people '~lee)
       send-id (workloop/capability-id '~workloop/send-message)
       send (workloop/capability '~workloop/send-message))
  (workloop/issue lee org '(demo grant 3) conversation admin read-id)
  (workloop/issue lee org '(demo grant 4) conversation admin send-id)
  (workloop/issue lee org '(demo grant 5) conversation recipient read-id)
  (workloop/issue lee org '(demo grant 6) conversation recipient send-id)
  (define-function post (session id text)
    (cwr/invoke--capability session send id (record/create 'conversation conversation 'text text)))
  (define-function history (session)
    (record/get (cwr/read--view session (workloop/view 'compact) conversation) 'messages))
  (post lee "01940000-0000-7000-8000-000000000101" "First")
  (post lee "01940000-0000-7000-8000-000000000102" "Private")
  (post lee "01940000-0000-7000-8000-000000000103" "Third")
  ; Model a saved message whose audience is narrower than the conversation.
  (set hidden '(demo message "01940000-0000-7000-8000-000000000102"))
  (cwr/commit--entities graph
    (list (list hidden (third (rest (first (cwr/latest-entry graph hidden)))) (list admin))))
  (set prior (history sam))
  (post sam "01940000-0000-7000-8000-000000000104" "Fourth")
  (list prior (history sam) (history lee)))
=> ((((text "First")) ((text "Third")))
    (((text "First")) ((text "Third")) ((text "Fourth")))
    (((text "First")) ((text "Private")) ((text "Third")) ((text "Fourth"))))
```
