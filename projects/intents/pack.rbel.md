# Personal intents

Install `intents/schema` as the second argument to `cwr/initialize--graph`.
The personal graph grants its owner read-resource, write-entities,
establish-intent, append-intents and edit-deadline. Call
`(intents/initialize session)` once before replaying messages. Keep the
session and raw entity operations inside the trusted worker.

## Publish the outcome and its evidence

A graph owns its register independently of any conversation. An intent
points back to the original conversation and message by graph-local
number. The immutable message establishes **what was requested**.
Satisfaction would require separate evidence against the criteria and
deadline. Neither operation below can attest that the work was done.

```rbel code
(namespace intents)
(require "~cwr")
(require "~@/areas/cwp/compile-entity.rbel.md")
(require "~@/projects/teamworkloop/i2/views.rbel.md")
```

```rbel code bind=definition
'((name ~intent)
  (fields ((objective text) (deadline text) (criteria text)
           (conversation integer) (source integer) (status (enum open satisfied))))
  (relationships ((register (one ~register) (inverse (ordered-many intents)))
                  (owner (one ~principal)) (observer (optional-one ~principal))))
  (read-policy ((allow (owner observer))
                (links ((register (owner))))
                (fields (((objective deadline criteria conversation source) (owner)) ((status) (owner observer))))))
  (mutations
    ((establish-intent
       ((mode create)
        (input ((register (ref ~register)) (observer (optional (ref ~principal))) (objective text) (deadline text)
                (criteria text) (conversation integer) (source integer)))
        (allow (can-append? actor (input register) intents))
        (link ((register (input register)) (owner actor) (observer (input observer))))
        (set ((objective (input objective)) (deadline (input deadline))
              (criteria (input criteria)) (conversation (input conversation))
              (source (input source)) (status (constant open))))))
     (edit-deadline
       ((mode update) (allow owner) (require (= status (constant open)))
        (input ((deadline text))) (set ((deadline (input deadline)))))))))
```

The publisher keeps type and relationship pins stable across restarts.

```rbel code bind=schema
(cwp/compile--entity definition
  '((types
      ((intent ((publisher intents)
                (pin ((type_ref cwp://01a2c960-8d87-7620-99a3-8ce102309061)
                      (definition_ref cwp://01a2c960-8d87-7620-99a3-8ce102309061@01a2c960-8d87-7620-99a3-8ce102309071)))))
       (register ((publisher intents)
                  (pin ((type_ref cwp://01a2c960-8d87-7620-99a3-8ce102309062)
                        (definition_ref cwp://01a2c960-8d87-7620-99a3-8ce102309062@01a2c960-8d87-7620-99a3-8ce102309072)))
                  (fields ((name text)))))
       (principal ((publisher intents) (participant t) (fields nil)
                   (pin ((type_ref cwp://01a2c960-8d87-7620-99a3-8ce102309063)
                         (definition_ref cwp://01a2c960-8d87-7620-99a3-8ce102309063@01a2c960-8d87-7620-99a3-8ce102309073)))))))
    (relationships nil))
  (function (owner key purpose)
    (record/get (record/get
      '((register ((logical "01a2c960-8d87-7620-99a3-8ce102309064")
                   (revision "01a2c960-8d87-7620-99a3-8ce102309074")))
        (observer ((logical "01a2c960-8d87-7620-99a3-8ce102309066")
                   (revision "01a2c960-8d87-7620-99a3-8ce102309076")))
        (owner ((logical "01a2c960-8d87-7620-99a3-8ce102309065")
                (revision "01a2c960-8d87-7620-99a3-8ce102309075")))) key) purpose)))
```

```rbel code
(export schema)
(define-function initialize (session)
  (with ((actor graph) (cwr/resolve--session session)
         ref (cwr/create--ref graph 'register 1))
    (unless (safe (cwr/read--resource session ref))
      (cwr/write--entities session (list (list ref '((name "Objectives") (intents nil)) (list actor)))
                           (cwr/get--session-grants session)))
    ref))
(export initialize)
```

## Record once per explicit request

The inference adapter supplies a structured proposal. It cannot choose
the owner, target, source conversation or status. Resolve the committed
author before returning even an existing intent. A retry after a later
edit returns the original identity without replaying its initial values.
The trusted caller may name a coworker who needs to embed the result.
That role can check the status alone.

```rbel code
(define-function checked-text (value limit)
  (unless (and value (string? value) (<= (length value) limit)
               (find value (function (ch) (not (bel/in ch \sp \tab \lf \cr)))))
    (error 'invalid-intent-text))
  value)

(define-function establish (session message proposal (optional observer))
  (with ((actor graph) (cwr/resolve--session session)
         grants (cwr/get--session-grants session)
         source (third message) ref (cwr/create--ref graph 'intent source)
         evidence (cwr/read--resource session message)
         room (record/get evidence 'conversation_ref))
    (unless (and (= message (cwr/create--ref graph 'message source))
                 (= room (cwr/create--ref graph 'conversation (third room)))
                 (= actor (record/get evidence 'author_ref))
                 (cwr/read--resource session room))
      (error 'invalid-intent-source))
    (unless (safe (cwr/read--resource session ref))
      (cwr/mutate--entity session ref 'establish-intent
        (record/create 'register (cwr/create--ref graph 'register 1)
                       'conversation (third room) 'source source 'observer observer
                       'objective (checked-text (record/get proposal 'objective) 1024)
                       'criteria (checked-text (record/get proposal 'criteria) 2048)
                       'deadline (if (record/get proposal 'deadline)
                                     (checked-text (record/get proposal 'deadline) 128)
                                     "Not set"))
        grants))
    ref))
(export establish)
```

## Select each surface

i2 compiles the fields and validates the control against the published
mutation. The local message checkpoint is an integer, so adapt only
the root parameter of i2's UUID page plan. Both paths use the same
authorized selection. Pin edits to the row version even when unrelated
messages advance the graph checkpoint.

```rbel code
(define-function plan (name)
  (let (query filters)
    (i2/compile--view schema 'intents
      '((~intent-card ((name ~intent-card) (entity ~intent)
                       (body ((objective heading) (deadline text) (status badge)))))
        (~intent-detail ((name ~intent-detail) (entity ~intent)
                         (body ((objective heading) (deadline text) (status badge)
                                (criteria text) (conversation number) (source number)))
                         (actions ((edit-deadline
                           ((label "Save deadline") (input ((deadline (text))))
                            (invoke (edit-deadline (deadline (input deadline))))))))))) name)
    (list (list 'entity-query '(id integer) (third query)) filters)))

(set card (plan '~intent-card) detail (plan '~intent-detail))
(define-function selection (session ref name)
  (unless (= ref (cwr/create--ref (second (cwr/resolve--session session)) 'intent (third ref)))
    (error 'invalid-intent-ref))
  (if (= name '~intent-card) card (= name '~intent-detail) detail (error 'unknown-view)))

(define-function version (session ref checkpoint)
  (record/get (cwr/read--resource-version session ref checkpoint (cwr/get--session-grants session))
              'version_ref))

(define-function project (session ref checkpoint value)
  ; An observer can embed the address but cannot open either owner view.
  (when (record/get value 'objective)
    (let grants (cwr/get--session-grants session)
      (record/with value 'ref ref 'revision (version session ref checkpoint)
        'editable (when (and (= 'open (record/get value 'status))
                             (safe (cwr/authorize--operation session 'write-entities grants))
                             (safe (cwr/authorize--operation session 'edit-deadline grants))) t)))))

(define-function read-view (session ref name)
  (project session ref 'latest
    (i2/read--view session (cwr/get--session-grants session) (selection session ref name) (third ref))))
(export read-view)

(define-function subscribe (session ref name receive)
  (i2/subscribe--view session (cwr/get--session-grants session) (selection session ref name)
    (function (status checkpoint value)
      (receive status checkpoint (project session ref checkpoint value))) (third ref)))
(export subscribe)

(define-function edit-deadline (session ref revision text)
  (selection session ref '~intent-detail)
  (unless (= revision (version session ref 'latest)) (error 'stale-intent))
  (cwr/mutate--entity session ref 'edit-deadline
    (record/create 'deadline (checked-text text 128)) (cwr/get--session-grants session))
  (read-view session ref '~intent-detail))
(export edit-deadline)
```
