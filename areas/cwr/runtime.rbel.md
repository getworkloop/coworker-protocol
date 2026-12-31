# In-memory Coworker Runtime

When a coworker changes a resource, what can another coworker read?
The runtime checks who may read the record and which version was
visible at the requested checkpoint. A checkpoint marks one committed
change to the graph. All records in that change become visible together.

Try the [Roller walkthrough](../cwp/text-adventuring/invocation-roller.rbel.md)
to follow a software action from request to result. The
[person-backed walkthrough](../cwp/text-adventuring/invocation-person.rbel.md)
lets a person complete pending work in the REPL.
[Pocket Monsters](../cwp/text-adventuring/invocation-pocket-monster.rbel.md)
uses the same [action lifecycle](cwr.rbel.md#action-lifecycle).

The examples use grants that list allowed operations. They cover part
of the CWP policy model. The conversation demos keep their earlier
contracts. For a configured action the runtime separately records
admission, receipt by the executor and submission of the result.

## Read a graph at a checkpoint

Before creating the first records at checkpoint zero, `cwr/create--graph`
validates the pack, owner, setup and installed adapters. With the
appropriate grants, the graph owner and each coworker can read that
coworker’s declaration.

The runtime keeps previous versions in memory. By default, stopping
the runtime discards them. The optional [log adapter](adapters/graph-log.rbel.md)
attaches a writer to the state cell after recovery. It records the change before the new state
becomes visible. A failed append leaves the old state in place.

```rbel code=graph-storage
(namespace cwr)
; The protocol walkthrough loads this runtime after defining the pack constructor.
(if (not (get 'cwp/define--pack globe identical?))
    (require "~cwp"))
```

## How a reference leads to a record

In `(demo item 10)`, `demo` identifies the graph, `item` names the
kind of record and 10 identifies the item within that kind. The
local key can also be a canonical lowercase UUIDv7. A graph can contain
both kinds of keys as records acquire permanent identities.
Every declared type has its own tree. A reference to
another graph cannot select a local record.

```rbel code
(define-function local-reference? (ref space)
  (and (list? ref) (= 3 (length ref)) (= space (first ref))
       (symbol? (second ref))
       (let key (third ref)
         (or (and (integer? key) (>= key 0)) (and key (string? key))))))
```

Integer keys follow their decimal digits. The node for 1 can hold a
record and still have a child for the next digit of 10. The symbol
`entry` holds the value at a node. Each child uses a character as its key.

UUIDs issued together share a timestamp. Four hexadecimal digits from
the random tail select a branch. The last step compares the complete
UUID, so two records can share all four digits and still be distinct.
The index checks UUID syntax when it admits a row. A lookup can only
match a complete key that passed this check.

A lookup follows the path until it reaches the entry. An update returns
a tree with a new path to that entry. The other branches stay shared.

```rbel code
(define-function key-path (key)
  (if (integer? key) (to-text key)
      (append (take (drop key 24) 4) (list key))))

(define-function find--entry (tree digits)
  (while (and tree digits)
    (set tree (record/get tree (first digits)) digits (rest digits)))
  (record/get tree 'entry))

(define-function with-entry (tree digits entry)
  (if digits
      (let digit (first digits)
        (record/with-entry
          (list digit (with-entry (when tree (record/get tree digit)) (rest digits) entry))
          tree))
      (record/with-entry (list 'entry entry) tree)))
```

Adding item 10 leaves item 1 intact. The original tree still
answers only the first lookup.

```rbel example=conversation-shared-prefix
(with (original (with-entry nil "1" 'one)
       extended (with-entry original "10" 'ten))
  (list (find--entry extended "1") (find--entry extended "10")
        (find--entry original "10")))
=> (one ten nil)
```


## Compile entity definitions

A graph owns its definitions. A pack supplies the first ones and a
registration adds new names at a checkpoint. Every endpoint names an
exact revision. A new publication leaves earlier pins intact. Runtime control
records own their storage kinds. Compiling the schema checks those
kinds on installation, graph-local registration and replay. Conversations
and messages remain indexable.

A kind shares its link indexes across publications. Keep scalar names
from every publication separate from link names. A self-link must use
the same publication at both ends because the index selects the endpoint
pin by kind.

```rbel code
(define-function add--direction (directions kind link field schema)
  (let others (record/get directions kind)
    (when (or (not field) (not (symbol? field))
              (any? (record/get schema 'definitions)
                (function ((id definition))
                  (and (get field (cwp/entity-columns definition))
                       (= kind (cwp/definition-kind schema id)))))
              (get field others))
      (error 'invalid-relationship-field))
    (record/with directions kind (prepend others (list field link)))))

(define-function compiled--schema (plan)
  (third (drop plan 2)))
(export compiled--schema)

(define-function compile--schema (plan schema)
  (with (current (compiled--schema plan)
         combined (cwp/merge--entity-schemas current schema)
         types (record/get combined 'types)
         links nil outgoing nil incoming nil)
    (unless (and types
                 (not (any? '(entity-schema entity-invocation entity-outcome issued-grant
                              invocation outcome response response-outcome grade
                              create-conversation create-conversation-outcome post post-outcome
                              reply-action reply-action-outcome progress-outcome
                              reaction read-receipt publish-read-receipt add-reaction
                              remove-reaction message-activity-outcome)
                        (function (kind) (get kind types)))))
      (error 'invalid-entity-schema))
    (when (= current combined) (error 'conflicting-entity-definition))
    (each link (record/get combined 'relationships)
      (with (name (record/get link 'name)
             source (cwp/definition-kind combined (record/get link 'from))
             target (cwp/definition-kind combined (record/get link 'to)))
        (when (and (= source target) (not (= (record/get link 'from) (record/get link 'to))))
          (error 'invalid-relationship-field))
        (set link (record/with link 'source source 'target target))
        (set outgoing (add--direction outgoing source link (record/get link 'ordered-many) combined)
             incoming (add--direction incoming target link (record/get link 'inverse-one) combined))
        (bel/push (list name link) links)))
    (each source outgoing
      (each field (second source)
        (when (get (first field) (record/get incoming (first source)))
          (error 'invalid-relationship-field))))
    (list types links outgoing incoming combined)))

(define-function entity-plan (state) (third (rest state)))
(define-function entity-trees (state) (third (drop state 2)))
(define-function request-tree (state) (third (drop state 3)))
(export entity-plan)

(define-function indexed-reference? (ref space plan)
  (and plan (local-reference? ref space) (get (second ref) (first plan))
       (or (integer? (third ref)) (cwp/uuidv7? (third ref)))))

(export indexed-reference?)

(define-function lookup (trees ref)
  (find--entry (record/get trees (second ref)) (key-path (third ref))))
```

## Add one link

Each ordered field owns a list of distinct local references, newest
first, and a membership tree. The original sequence stays available
for full resource reads. A complete list replaces the field on replay.
An append shares both list tails and the unchanged membership branches.
A child stores one parent per inverse field. Reads check agreement so
an edit to one endpoint never requires rewriting the other endpoint.

```rbel code
(define-function link-change? (refs)
  (and (pair? refs) (identical? (first refs) 'append-link)))

(define-function index--links (space target refs previous)
  (with (change (link-change? refs)
         prior (when change previous)
         (ordered members history) (or prior (list nil nil nil))
         pending (if change (rest refs) refs))
    (when (and change (not (= (length refs) 2))) (error 'invalid-link-change))
    (while pending
      (let ref (bel/pop pending)
        (bel/push ref history)
        (when (and (local-reference? ref space) (identical? (second ref) target)
                   (or (integer? (third ref)) (cwp/uuidv7? (third ref))))
          (let path (key-path (third ref))
            (unless (find--entry members path)
              (set members (with-entry members path t))
              (bel/push ref ordered))))))
    (list ordered members history)))

; Entity rows add an exact pin after the four ordinary resource fields.
; The first write chooses a publication. Updates keep that choice.
(define-function row-pin (row) (third (drop row 2)))
(define-function row-address (row) (third (drop row 3)))
(export row-pin)
(export row-address)

(define-function row-definition (plan kind row)
  (let current (record/get (first plan) kind)
    (if row
        (let saved (cwp/pinned-definition (compiled--schema plan) (row-pin row))
          (unless (and (or (= 5 (length row))
                           (and (= 6 (length row)) (cwp/publication-ref? (row-address row))
                                (= (third (first row))
                                   (drop (symbol-to-text (cwp/revision-owner (row-address row))) 6))))
                       saved current
                       (= (cwp/logical-ref saved) (cwp/logical-ref current)))
            (error 'invalid-record-pin))
          saved)
        current)))
(export row-definition)

(define-function pin--rows (space state rows (optional revisions))
  (let plan (entity-plan state)
    (if plan
        (map rows
          (function (row)
            (let ref (first row)
              (if (indexed-reference? ref space plan)
                  (with (previous (first (lookup (entity-trees state) ref))
                         address (record/get revisions ref)
                         pin (or (row-pin previous) (cwp/revision-ref (record/get (first plan) (second ref)))))
                    (unless (= 4 (length row)) (error 'invalid-entity-row))
                    (when (and previous (not (= (not address) (not (row-address previous)))))
                      (error 'revision-required))
                    (append row (if address (list pin address) (list pin))))
                  row))))
        rows)))

(define-function index--entity (plan space row previous)
  (with ((ref version readers data . metadata) row kind (second ref)
         forward nil inverse nil)
    (each direction (record/get (third plan) kind)
      (let (field link) direction
        (bel/push (list field (index--links space (record/get link 'target)
                               (record/get data field) (record/get (second previous) field))) forward)))
    (each direction (record/get (third (rest plan)) kind)
      (let field (first direction)
        (bel/push (list field (record/get data field)) inverse)))
    (list row forward inverse)))

```

## Find rows by declared keys

Partition each posting list by owner revision and index. Resolve the
declared keys against that exact publication. A relationship contributes
its own revision and a scalar contributes its field name. Route values
by printed characters to avoid scanning unrelated tuples. Compare the
original tuple at the leaf too, since different values can print alike.

```rbel code
(define-function posting-path (pin name values) (list pin name values))
(export posting-path)

(define-function posting-digits (definition name values)
  (with (pin (cwp/revision-ref definition)
         keys (record/get (record/get (record/get definition 'indexes) name) 'keys)
         columns (map keys
                   (function (key)
                     (or (record/get (cwp/relationship-pin definition key) 'definition_ref) key))))
    (append (list 'postings pin name columns) (to-text values) (list values))))

(define-function find--posting (state kind path)
  (with ((pin name values) path
         definition (cwp/pinned-definition (compiled--schema (entity-plan state)) pin))
    (find--entry (record/get (entity-trees state) kind)
                 (posting-digits definition name values))))
(export find--posting)
```

A reverse posting maps an exact relationship and target to its owners.
Maintain it even for a private direction. This lookup is for trusted
runtime code only. Public traversal still needs a declared inverse and
the usual authorization on both endpoints. An empty relationship has
no reverse entry, though it can participate in an explicit nil filter.

```rbel code
(define-function reverse-digits (definition field target)
  (let revision (record/get (cwp/relationship-pin definition field) 'definition_ref)
    (when (and revision target)
      ; For an entity target, branch like the identity index. Keep the
      ; complete target at the leaf, including its space and kind.
      (append (list 'reverse revision)
              (if (and (pair? target) (local-reference? target (first target))
                       (not (integer? (third target))))
                  (take (drop (third target) 24) 4)
                  (to-text target))
              (list target)))))

(define-function reverse-posting (state kind pin field target)
  (with (definition (cwp/pinned-definition (compiled--schema (entity-plan state)) pin)
         path (reverse-digits definition field target))
    (when path (second (find--entry (record/get (entity-trees state) kind) path)))))
(export reverse-posting)
```

Each list has an identity token for live readers. A change outside the
list shares the token. A change to a member that leaves its keys alone
keeps its position and is tracked by the usual reference dependency.

```rbel code
; Capture the ref alone. Bringing the tree into the predicate makes
; speculative closure inspection depend on unrelated graph data.
(define-function other-member (ref)
  (function (key) (not (= key ref))))

(define-function move--posting (tree ref old new)
  ; A ref occurs once per posting. Reuse the tail on a head removal.
  ; Keep the bulk filter for deeper removals instead of walking the
  ; prefix twice with an interpreted loop.
  (when old
    (with (refs (second (find--entry tree old))
           remaining (if (not refs) nil
                         (= (first refs) ref) (rest refs)
                         (prepend (filter (rest refs) (other-member ref))
                                  (first refs))))
      (set tree (with-entry tree old (when remaining (list (list t) remaining))))))
  (when new
    (let refs (second (find--entry tree new))
      (set tree (with-entry tree new (list (list t) (prepend refs ref))))))
  tree)

; Compare key values before resolving columns and constructing paths.
; A missing prior row is distinct from a tuple of unset values.
(define-function index--keys (tree definition row prior)
  (with (before (third (rest prior)) after (third (rest row)))
    (each index (record/get definition 'indexes)
      (with ((name spec) index keys (record/get spec 'keys)
             old (when prior (map keys (function (key) (record/get before key))))
             new (map keys (function (key) (record/get after key))))
        (unless (and prior (= old new))
          (set tree (move--posting tree (first row)
                      (when prior (posting-digits definition name old))
                      (posting-digits definition name new))))))
    (each publication (record/get definition 'relationship-publications)
      (with (field (first publication) old (record/get before field) new (record/get after field))
        (unless (= old new)
          (set tree (move--posting tree (first row)
                      (reverse-digits definition field old)
                      (reverse-digits definition field new)))))))
  tree)

(define-function index--row (trees plan space checkpoint row)
  (let (ref version readers data . metadata) row
    (let indexed (indexed-reference? ref space plan)
      (when (and metadata (not indexed)) (error 'invalid-record-pin))
      (if (and indexed (<= version checkpoint))
        (with (kind (second ref) path (key-path (third ref))
               tree (record/get trees kind) previous (find--entry tree path)
               definition (row-definition plan kind row))
          (when (and previous (or (not (= (row-pin (first previous)) (row-pin row)))
                                  (not (= (not (row-address (first previous))) (not (row-address row))))))
            (error 'invalid-record-pin))
          (if (and previous (> (second (first previous)) version)) trees
              (record/with trees kind
                (with-entry (index--keys tree definition row (first previous))
                            path (index--entity plan space row previous)))))
          trees))))
```

## Publish a checkpoint

Graph state retains the compiled schema, identity trees, retry tree and
revision addresses. Walk only the new prefix of each history, oldest
first. The first row wins ties within a checkpoint. A receipt uses
its actor and request ID as the path.

```rbel code
; Current entity addresses and immutable revision UUIDs share a registry.
; Replay recreates the registry from committed rows, including the original
; checkpoint of every revision. A revision can never move to another entity.
(define-function entity-addresses (state) (third (drop state 4)))
(export entity-addresses)

(define-function claim--revision (addresses row reserved)
  (with (address (row-address row) ref (first row) version (second row))
    (unless (cwp/publication-ref? address) (error 'invalid-record-pin))
    (with (owner (cwp/revision-owner address) revision (cwp/revision-key address)
           prior (record/get addresses owner))
      (when (or (get revision addresses) (contains? reserved owner) (contains? reserved revision)
                (and prior (or (not (= owner (first prior))) (not (= ref (second prior)))
                               (<= version (third prior)))))
        (error 'conflicting-entity-revision))
      (let claim (list owner ref version)
        (record/with addresses owner claim revision claim)))))

(define-function check--targets (space bindings trees schema fields data)
  (each field fields
    (with ((key kind) field base (if (cwp/optional-field? kind) (second kind) kind)
           value (record/get data key))
      (when (and (pair? base) (identical? (first base) 'ref)
                 (or value (not (cwp/optional-field? kind))))
        (with (id (second base) target (cwp/pinned-definition schema id))
          (unless (and target
                       (if (record/get target 'participant)
                           (and value (symbol? value) (get value bindings))
                           (and (local-reference? value space)
                                (identical? (second value) (cwp/definition-kind schema id))
                                (or (integer? (third value)) (cwp/uuidv7? (third value)))
                                (= id (row-pin (first (lookup trees value)))))))
            (error 'invalid-entity-reference))))))
  t)

; Validate mutation inputs against the committed view.
(define-function check--references (graph schema fields data)
  (let config (first graph)
    (check--targets (record/get config 'ref) (record/get config 'bindings)
                    (entity-trees (first (second graph))) schema fields data)))
(export check--references)

; A checkpoint can introduce both ends in either order. Replay checks
; each batch before adding the next batch to the lookup trees.
(define-function check--typed-rows (rows space bindings trees plan)
  (each row rows
    (when (row-pin row)
      (with (schema (compiled--schema plan)
             definition (cwp/pinned-definition schema (row-pin row))
             fields (cwp/entity-columns definition) data (third (rest row)))
        ; Public inverses also store a single endpoint on the owner.
        ; Include it in validation without exposing it as a scalar.
        (each item (record/get definition 'relationship-publications)
          (with ((key link) item target (list 'ref (record/get link 'from)))
            (when (get 'ordered-many link)
              (set fields (record/with fields key
                (if (identical? 'one (record/get link 'cardinality)) target
                    (list 'optional target)))))))
        (each column (record/get definition 'derived)
          (when (get (first column) data) (error 'invalid-entity-field)))
        ; Legacy scalar-only resources retain their lazy projection checks.
        (when (or (get 'read-policy definition)
                  (any? fields (function ((key kind)) (not (contains? '(symbol text) kind)))))
          (unless (record? data) (error 'invalid-entity-row))
          (each field fields
            (with ((key kind) field entry (get key data))
              (unless (if entry (cwp/valid-field? kind (second entry)) (cwp/optional-field? kind))
                (error 'invalid-entity-field))))
          (check--targets space bindings trees schema fields data))))))

(define-function index--changes (space before state (optional bindings))
  (with ((checkpoint rows requests . prior) state
         plan (entity-plan before) trees (entity-trees before)
         retries (request-tree before) addresses (entity-addresses before)
         additions nil rebuild nil batch nil)
    (while (not (identical? rows (second before)))
      (unless rows (error 'missing-record-history))
      (bel/push (bel/pop rows) additions))
    (while additions
      (with (row (bel/pop additions) ref (first row))
        (when (and batch (not (= (second (first batch)) (second row))))
          (check--typed-rows batch space bindings trees plan)
          (set batch nil))
        (when (row-address row)
          (set addresses (claim--revision addresses row (cwp/schema-keys (compiled--schema plan)))))
        (if (and (pair? ref) (pair? (rest ref)) (identical? (second ref) 'entity-schema)
                 (= ref (list space 'entity-schema (second row))) (> (second row) 0))
            (set plan (compile--schema plan (third (rest row))) rebuild t)
            (do (set trees (index--row trees plan space checkpoint row))
                (when (row-pin row) (bel/push row batch))))))
    (check--typed-rows batch space bindings trees plan)
    ; A new direction can describe already stored rows. Only schema
    ; changes need this backfill. New posts touch just the changed prefix.
    (when rebuild
      (each key (cwp/schema-keys (compiled--schema plan))
        (when (get key addresses) (error 'conflicting-entity-revision)))
      (set additions (reverse (second state)) trees nil)
      (while additions
        (set trees (index--row trees plan space checkpoint (bel/pop additions)))))
    (while (not (identical? requests (third before)))
      (unless requests (error 'missing-request-history))
      (bel/push (bel/pop requests) additions))
    (while additions
      (with (receipt (bel/pop additions) key (first receipt))
        (when (and (pair? key) (= 2 (length key)) (string? (second key)))
          (set retries (with-entry retries (prepend (second key) (first key)) receipt)))))
    (list checkpoint (second state) (third state) plan trees retries addresses)))
(export index--changes)

(define-function initialize--graph (configuration (optional schema))
  (with (records (map (record/get configuration 'resources)
                   (function ((ref data readers)) (list ref 0 readers data)))
         initial (list 0 nil nil (when schema (compile--schema nil schema)))
         pinned (pin--rows (record/get configuration 'ref) initial records))
    (list configuration (list (index--changes (record/get configuration 'ref) initial (list 0 pinned nil)
                                      (record/get configuration 'bindings))))))

(define-function get--graph-state (instance)
  (first (second instance)))
```

## Deliver committed changes

The graph can carry a third, process-local cell for live queries. Its
first slot holds subscriptions and its second marks synchronous delivery.
Finish the append and install both the index and configuration before
calling readers. A callback can cancel another subscription in this
batch. Reject nested commits during fan-out so every reader sees the
same checkpoint. A failed listener cannot undo the write.

```rbel code
(define-function publish--changes (listeners records before)
  (bel/xar (rest listeners) t)
  (unless (and (rbel/snapshot 'enabled nil)
               (safe (rbel/snapshot 'submit
                       (map (first listeners) (function (slot) ((second slot) listeners slot))))))
    (each slot (first listeners)
      (when (first slot) (safe ((first slot) listeners slot records before)))))
  (bel/xar (rest listeners) nil))

(define-function protected? (definition)
  (or (record/get definition 'policy) (record/get definition 'read-policy)))
(export protected?)

(define-function commit--checkpoint (instance checkpoint records sends
                                     (optional trusted) (optional configuration) (optional revisions))
  (when (second (third instance)) (error 'delivery-in-progress))
  (unless trusted
    (let types (first (entity-plan (get--graph-state instance)))
      (when types
        (each change records
          (let key (first change)
            (when (and (pair? key) (pair? (rest key))
                       (protected? (record/get types (second key))))
              (error 'permission-denied)))))))
  (with (cell (second instance)
          before (bel/car cell)
          space (record/get (first instance) 'ref)
          pinned (pin--rows space before records revisions)
          after (index--changes space before
                  (list checkpoint (append pinned (second before)) sends)
                  (record/get (or configuration (first instance)) 'bindings)))
    (when (bel/cdr cell) ((second cell) checkpoint pinned sends (third before)))
    (bel/xar cell after)
    (when configuration (bel/xar instance configuration))
    (when (first (third instance)) (publish--changes (third instance) pinned before))
    after))

(define-function action-code (setup action)
  (if (identical? action 'respond_to--message) (list cwp/respond-to-message-action)
      (or (record/get (record/get setup 'action_code) action)
          (error 'unregistered-action-code))))

(define-function save-definition (setup worker)
  (each pair (record/get worker 'actions)
    (let contract (first (action-code setup (first pair)))
      (unless (all? '(input_valid output_valid capability)
                (function (key) (identical? (record/get contract key) (record/get (second pair) key))))
        (error 'unregistered-action-code))))
  (let bindings (map (record/get worker 'action_bindings)
                  (function ((route action handler))
                    (when handler
                      (unless (identical? handler (second (action-code setup action)))
                        (error 'unregistered-action-code)))
                    (list route action (when handler t))))
    (record/with worker 'actions (map (record/get worker 'actions)
                          (function ((name contract))
                            (list name (record/without contract 'input_valid 'output_valid))))
                        'action_bindings bindings)))

(define-function load-definition (setup saved)
  (cwp/define--coworker
    (record/with saved
      'actions (map (record/get saved 'actions)
                 (function ((action metadata))
                   (let code (first (action-code setup action))
                     (list action (record/with metadata
                       'input_valid (record/get code 'input_valid)
                       'output_valid (record/get code 'output_valid))))))
      'action_bindings (map (record/get saved 'action_bindings)
        (function ((route action handler))
          (if handler (list route action (or (second (action-code setup action))
                                             (error 'unregistered-action-code)))
              (list route action)))))))

; A copied declaration keeps the same visibility as a pack declaration.
(define-function coworker-readers (config ref)
  (unique (list (record/get config 'owner_ref) ref)))

; A live read tracks every candidate before authorization, including
; missing or hidden children of derived relationships. A later change
; to a child can restore the value without editing its parent.
(define-function track--dependency (dependencies ref)
  (when dependencies (bel/xar dependencies (prepend (first dependencies) ref))))
(export track--dependency)

(define-function latest-entry (instance ref)
  (when (local-reference? ref (record/get (first instance) 'ref))
    (lookup (entity-trees (get--graph-state instance)) ref)))
(export latest-entry)
(export local-reference?)
(export find--entry)
(export with-entry)
(export key-path)

; Historical full reads reconstruct the requested list from its last
; replacement and the intervening appends. Current reads use the shared tail.
(define-function expand--links (instance row entry)
  (with ((ref version readers data . metadata) row state (get--graph-state instance)
         plan (entity-plan state) fields (when (and plan (local-reference? ref (record/get (first instance) 'ref)))
                                           (record/get (third plan) (second ref))))
    (while fields
      (let field (first (bel/pop fields))
        (when (link-change? (record/get data field))
          (let refs (if entry (reverse (third (record/get (second entry) field)))
                        (with (rows (second state) posts nil done nil)
                          (while (and rows (not done))
                            (let (key at audience saved . metadata) (bel/pop rows)
                              (when (and (= key ref) (<= at version))
                                (let links (record/get saved field)
                                  (if (link-change? links) (bel/push (second links) posts)
                                      (set posts (append links posts) done t))))))
                          posts))
            (set data (record/with data field refs)
                 row (append (list ref version readers data) (drop row 4)))))))
    row))

(define-function find--record (instance ref checkpoint)
  (with (state (get--graph-state instance)
         current (and (= checkpoint (first state)) (indexed-reference? ref (record/get (first instance) 'ref) (entity-plan state)))
         entry (when current (latest-entry instance ref))
         saved (if current (first entry)
                 (find (second state)
                   (function ((record-ref version readers data . metadata))
                     (and (= ref record-ref) (<= version checkpoint)))))
         row (when saved (expand--links instance saved entry)))
    ; Resolve the exact saved version, including historical reads.
    (if (and row (symbol? ref) (> (second row) 0)
             (identical? (record/get (first (drop row 3)) 'kind) 'coworker-version))
        (let data (first (drop row 3))
          (list ref (second row) (third row)
            (load-definition (second (record/get (first instance) 'assembly_inputs))
                             (record/get data 'definition))))
        row)))

; Full resource reads retain the original field names. Check both
; endpoints at the requested checkpoint and require continued access.
; Indexed pages avoid expanding these complete lists.
; Authored mutations derive the stored audience from the new role
; values. Check the actor's current membership even on an old session.
; Legacy policies keep the audience supplied by the host.
(define-function admitted? (actor data rule)
  (or (identical? rule 'readers)
      (any? rule (function (key) (identical? actor (record/get data key))))))

; Look up the current posting even for historical reads. Record its
; identity, including an empty posting, just like an indexed query.
(define-function indexed-role? (graph actor row lookup dependencies)
  (with ((pin name field . values) lookup state (get--graph-state graph)
         schema (compiled--schema (entity-plan state))
         kind (cwp/definition-kind schema pin)
         target (cwp/pinned-definition schema pin)
         subject (if (= field 'self) (first row) (record/get (third (rest row)) field)))
    (when (and kind subject (record/get target 'read-policy)
               (= pin (cwp/revision-ref (record/get (record/get schema 'types) kind)))
               (get name (record/get target 'indexes)))
      (with (path (posting-path pin name (append (list subject actor) values))
             posting (find--posting state kind path))
        (track--dependency dependencies (list 'posting kind path (first posting)))
        (second posting)))))

(export indexed-role?)

(define-function row-visible? (actor row definition (optional link) (optional graph) (optional dependencies))
  (and row (contains? (third row) actor)
       (with (policy (protected? definition) data (third (rest row)))
         (or (not policy)
             (if (record/get definition 'read-policy)
                 (and graph (record/get (record/get (first graph) 'bindings) actor)
                      (if (record/get policy 'lookup)
                          (indexed-role? graph actor row (record/get policy 'lookup) dependencies)
                          (admitted? actor data (record/get policy 'allow)))
                      (or (not link)
                          (let field (record/get link
                                       (if (= (second (first row)) (record/get link 'source))
                                           'ordered-many 'inverse-one))
                            (let rule (record/get (record/get policy 'links) field)
                              (if (record/get policy 'lookup) (= rule '(indexed))
                                  (admitted? actor data rule))))))
                 (and (admitted? actor data (record/get policy 'read))
                      (or (not link)
                          (admitted? actor data (record/get (record/get policy 'links)
                                                 (record/get link 'name))))))))))
(export row-visible?)
(export admitted?)

; A grouped rule applies to each named column, including derived ones.
; Only the original policy format inherits the row rule by default.
(define-function column-visible? (actor definition data current key)
  (with (authored (record/get definition 'read-policy)
         rules (record/get (protected? definition) 'fields)
         rule (if (and authored (get key (record/get definition 'relationships)))
                  (record/get (record/get authored 'links) key)
                  authored
                  (second (find rules (function ((names roles)) (contains? names key))))
                  (record/get rules key)))
    (if (record/get authored 'lookup) (= rule '(indexed))
        rule (and (admitted? actor data rule) (admitted? actor current rule))
        (not authored))))
(export column-visible?)

(define-function select--columns (actor definition data current)
  (filter (if (record/get definition 'relationships) (cwp/entity-columns definition)
              (record/get definition 'fields))
    (function ((key kind)) (column-visible? actor definition data current key))))
(export select--columns)

; Apply the same historical and current column rules to derived keys.
; Keep the original row for role checks even when role columns are private.
(define-function derive--columns (actor definition original current visible
                                   graph ref checkpoint dependencies (optional wanted) (optional path))
  (with (derived (record/get definition 'derived) fields (record/get definition 'fields)
         sources (if (record/get definition 'relationships) (cwp/entity-columns definition) fields))
    (if (or derived (any? sources (function ((name kind))
                                   (and (pair? kind) (= (first kind) 'optional)))))
        (do (require "entity-expressions.rbel.md")
            (let columns (select--columns actor
                           (record/with definition 'fields (append fields derived)) original current)
              (cwr/project--derived sources derived visible (function (key) (get key columns))
                (function (form) (cwr/count--related graph actor ref checkpoint dependencies form path))
                wanted)))
        visible)))
(export derive--columns)

; The current plan names a direction. An older row can still point
; through its own publication of that same relationship. Keep the
; other endpoint exact and never turn a private reverse index into
; a public direction.
(define-function same-direction? (current saved)
  (and saved current (record/get saved 'ordered-many)
       (= (cwp/logical-ref current) (cwp/logical-ref saved))
       (= (record/get current 'ordered-many) (record/get saved 'ordered-many))
       (= (record/get current 'inverse-one) (record/get saved 'inverse-one))))

(define-function resolve--direction (plan link endpoint-pin forward?)
  (when link
    (if (= endpoint-pin (record/get link (if forward? 'from 'to))) link
        (unless forward?
          (with (owner (cwp/pinned-definition (compiled--schema plan) endpoint-pin)
                 saved (cwp/published-relationship owner (record/get link 'inverse-one)))
            (when (and (same-direction? link saved)
                       (= endpoint-pin (record/get saved 'to))
                       (= (record/get link 'from) (record/get saved 'from)))
              (record/with saved 'source (record/get link 'source)
                                 'target (record/get link 'target))))))))
(export resolve--direction)

(define-function pinned-link (plan id)
  (or (second (find (second plan) (function ((key item)) (= id (cwp/revision-ref item)))))
      (when (cwp/publication-ref? id)
        (with (schema (compiled--schema plan) saved (cwp/pinned-relationship schema id)
               current (record/get (second plan) (record/get saved 'name)))
          (when (and (same-direction? current saved) (= id (cwp/revision-ref saved)))
            (record/with saved 'source (cwp/definition-kind schema (record/get saved 'from))
                               'target (cwp/definition-kind schema (record/get saved 'to))))))))
(export pinned-link)

(define-function readable-endpoint (graph actor ref kind checkpoint link (optional dependencies))
  (with (state (get--graph-state graph)
         entry (and (local-reference? ref (record/get (first graph) 'ref))
                    (identical? (second ref) kind) (latest-entry graph ref)))
    (with (plan (entity-plan state)
           definition (when entry (row-definition plan kind (first entry)))
           direction (when entry (resolve--direction plan link (row-pin (first entry))
                                   (= kind (record/get link 'source)))))
      (when (and direction (row-visible? actor (first entry) definition direction graph dependencies))
      (if (= checkpoint (first state)) entry
          (let row (find--record graph ref checkpoint)
            (when (row-visible? actor row definition direction graph dependencies)
              (index--entity (entity-plan state) (record/get (first graph) 'ref) row nil))))))))

; A projection may skip a private child. A count cannot, since the
; result would describe only part of the collection. Start with the
; original membership, register every dependency, and fail the entire
; traversal if any endpoint is unavailable. The leading t distinguishes
; a complete empty collection from denial. The trusted evaluator checks
; each predicate's own dependencies against both versions of its row.
(define-function derived-children (graph actor ref checkpoint field dependencies (optional subset))
  (with (state (get--graph-state graph) plan (entity-plan state)
         kind (second ref) link (record/get (record/get (third plan) kind) field)
         parent (and link (readable-endpoint graph actor ref kind checkpoint link dependencies)))
    (when parent
      (with (children (if subset (first subset)
                        (record/get (third (rest (cwr/find--record graph ref checkpoint))) field))
             target (record/get link 'target) inverse (record/get link 'inverse-one)
             complete t result nil)
        (each child children
          (cwr/track--dependency dependencies child)
          (with (entry (readable-endpoint graph actor child target checkpoint link dependencies)
                 latest (when entry (latest-entry graph child)))
            (if (and entry (= ref (record/get (third entry) inverse))
                     (= ref (record/get (third latest) inverse)))
                (bel/push (list child (row-definition plan target (first entry))
                                (third (rest (first entry))) (third (rest (first latest)))) result)
                (set complete nil))))
        (when complete (prepend (reverse result) t))))))
(export derived-children)

(define-function visible-fields (graph actor ref checkpoint data)
  (with (plan (entity-plan (get--graph-state graph)) space (record/get (first graph) 'ref))
    (when (and plan (pair? ref) (pair? (rest ref)) (get (second ref) (first plan)))
      (unless (indexed-reference? ref space plan) (error 'resource-unavailable))
      (with (current (first (latest-entry graph ref))
             definition (row-definition plan (second ref) current)
             original (list ref checkpoint (list actor) data)
             stored data
             policy (protected? definition)
             columns (when policy (select--columns actor definition data (third (rest current))))
             allowed (function (link)
                       (and (or (not link) (resolve--direction plan link (row-pin current)
                              (= (second ref) (record/get link 'source))))
                            (row-visible? actor current definition link graph)
                            (row-visible? actor original definition link graph))))
        (unless (allowed nil) (error 'resource-unavailable))
      (each direction (record/get (third plan) (second ref))
        (with ((field link) direction pending (when (allowed link) (record/get data field))
               kind (record/get link 'target) inverse (record/get link 'inverse-one)
               visible nil)
          (while pending
            (with (key (bel/pop pending) child (readable-endpoint graph actor key kind checkpoint link))
              (when (and child (= ref (record/get (third child) inverse)))
                (bel/push key visible))))
          (when (get field data) (set data (record/with data field (reverse visible))))))
      (each direction (record/get (third (rest plan)) (second ref))
        (with ((field link) direction key (record/get data field)
               parent (when (allowed link) (readable-endpoint graph actor key (record/get link 'source) checkpoint link))
               links (record/get (second parent) (record/get link 'ordered-many)))
          (when (and key (not (find--entry (second links) (key-path (third ref)))))
            (set data (record/with data field nil)))))
        (when policy
          (set data (filter data
            (function ((key value))
              (or (get key columns)
                  (let link (or (record/get (record/get (third plan) (second ref)) key)
                                (record/get (record/get (third (rest plan)) (second ref)) key))
                    (and link (allowed link))))))))
        (set data (derive--columns actor definition stored (third (rest current)) data
                    graph ref checkpoint nil))))
    data))

(define-function read--record (instance actor ref checkpoint)
  (let record (find--record instance ref checkpoint)
    (if (and record (contains? (third record) actor))
        ; The target shares the outcome, but only the caller gets grant details.
        (let (key version readers data . metadata) record
          (if (and (pair? key) (pair? (rest key))
                   (protected? (record/get (first (entity-plan (get--graph-state instance))) (second key))))
              (list key version readers (visible-fields instance actor key checkpoint data))
          ; Only outcome records need a version comparison. Initial keys can be dotted pairs.
          (if (and (pair? key) (pair? (rest key)) (identical? (second key) 'outcome)
                   (< 0 version)
                   (= 403 (record/get data 'status_code))
                   (record/get (record/get data 'result) 'explanation)
                   (let invocation (find--record instance (record/get data 'invocation_ref) version)
                     (not (identical? actor (record/get (third (rest invocation)) 'caller_ref)))))
              (list key version readers (record/with data 'result '((reason permission-denied))))
              (if metadata (take record 4) record))))
        (error 'resource-unavailable))))
(export initialize--graph)
(export get--graph-state)
(export find--record)
(export read--record)
```

An initial resource can have a dotted key. A participant still needs to be
on its reader list.

```rbel example=initial-pair-key
(let graph (cwr/initialize--graph
             '((resources (((space . topic) ((title notes)) (reader))))))
  (list (third (rest (cwr/read--record graph 'reader '(space . topic) 0)))
        (if (safe (cwr/read--record graph 'other '(space . topic) 0))
            'visible 'hidden)))
=> (((title notes)) hidden)
```

`cwr/open--session` uses the graph’s runtime and the participant’s default
integration. An explicit third argument selects another integration. CWR checks the participant's integration against the graph's
bindings and the host’s execution grants. Loading the runtime again preserves existing session handles, so
separate adventure documents can share one REPL. Later calls use the session to identify the participant for grant
checks and authorship. Reading a resource requires a grant for the operation
and access to that resource. `cwr/read--resource` returns the latest data.
Omit grants to use the session’s grants, or supply a list to restrict the
read. An explicit empty list grants nothing. `cwr/read--resource-version`
returns data with the checkpoint and version for a historical or latest read.

```rbel code=demo-sessions
(if (not (get 'cwr/demo-sessions globe identical?))
    (set cwr/demo-sessions nil))

(define-function open--session (graph participant
                        (optional integration (record/get (record/get (first graph) 'bindings) participant)))
  (let fixture (first graph)
    (if (and integration (record/get fixture 'runtime_ref)
             (or (identical? integration (record/get (record/get fixture 'bindings) participant))
                 (record/get (record/get fixture 'execution_grants) (list participant integration))
                 (record/get (record/get fixture 'software_responses)
                   (list participant integration))))
        (let session (list 'session)
          (set cwr/demo-sessions
            (prepend cwr/demo-sessions (list session participant graph integration)))
          session)
        (error 'invalid-session-binding))))

(define-function get--session-binding (session)
  (or (rest (find cwr/demo-sessions (function (entry) (identical? session (first entry)))))
      (error 'invalid-session)))

(define-function resolve--session (session)
  (let (actor instance integration) (get--session-binding session)
    (list actor instance)))

; Keep the graph out of the filter closure. Its numeric guard scans captured values.
(define-function grants-for-actor (actor grants)
  (map (filter grants
         (function ((ref grantee operations)) (identical? actor grantee))) first))

(define-function get--session-grants (session)
  (let (actor instance) (resolve--session session)
    (grants-for-actor actor (record/get (first instance) 'grants))))

; Keep the some/id/mem pattern for indexed grant lookup.
(define-function authorize--operation (session operation grants)
  (let (actor instance) (resolve--session session)
    (if (bel/some (function ((ref grantee operations))
                (and (identical? actor grantee) (bel/mem ref grants) (bel/mem operation operations)))
              (record/get (first instance) 'grants))
        (list actor instance)
        (error 'permission-denied))))

(define-function read--resource (session ref (optional grants (get--session-grants session)))
  (record/get (cwr/read--resource-version session ref 'latest grants) 'data))

(define-function read--resource-version (session ref at grants)
  (let (actor instance) (authorize--operation session 'read-resource grants)
    (let latest (first (get--graph-state instance))
      (let checkpoint (if (identical? at 'latest) latest at)
        (if (<= 0 checkpoint latest)
            (let (ref version readers data) (read--record instance actor ref checkpoint)
              (list (list 'checkpoint_ref checkpoint)
                    (list 'version_ref version)
                    (list 'data (if (and (pair? ref) (pair? (rest ref))
                                         (protected? (record/get (first (entity-plan (get--graph-state instance))) (second ref))))
                                    data (visible-fields instance actor ref checkpoint data)))))
            (error 'unknown-checkpoint))))))
(export open--session)
(export get--session-binding)
(export resolve--session)
(export get--session-grants)
(export authorize--operation)
(export read--resource)
(export read--resource-version)
```

## Register graph-local types

The `define-entities` grant allows a caller to add a schema. Its row
uses the graph reference and registration checkpoint as its identity.
Replay compiles the same declarations before processing later rows.
Compilation runs before calling the writer, so a conflict leaves the
log and the published state alone.

```rbel code
(define-function define--entities (session schema grants)
  (with ((actor graph) (authorize--operation session 'define-entities grants)
         state (get--graph-state graph) next (+ 1 (first state))
         ref (cwr/create--ref graph 'entity-schema next)
         frozen (cwp/freeze--entity-schema (compiled--schema (entity-plan state)) schema))
    (commit--checkpoint graph next (list (list ref next (list actor) frozen)) (third state))
    next))
(export define--entities)

; This is the trusted storage boundary, like initialize--graph. Session
; callers use write--entities, which checks the grant and the old audience.
(define-function commit--entities (graph rows (optional revisions))
  (with (state (get--graph-state graph) next (+ 1 (first state))
         space (record/get (first graph) 'ref) plan (entity-plan state)
         changes nil)
    (unless rows (error 'empty-entity-commit))
    (while rows
      (let (ref data readers) (bel/pop rows)
        (unless (indexed-reference? ref space plan) (error 'unknown-entity-type))
        (bel/push (list ref next readers data) changes)))
    (commit--checkpoint graph next (reverse changes) (third state) t nil revisions)
    next))
(export commit--entities)
```



## Grade a resource

Supply a subject reference and optionally the checkpoint you read.
CWR resolves the actual version and copies its audience onto a new
grade resource. History is newest first. A workflow reads the latest
matching assessment from its reviewer for that version and rubric.
Other grades remain available for context.

```rbel code=resource-grades
(define-function grade--resource (session subject score (optional reason) (optional rubric) (optional at 'latest) (optional request))
  (with (receipt (read--resource-version session subject at (get--session-grants session))
          version (record/get receipt 'version_ref)
          binding (resolve--session session)
          actor (first binding)
          graph (second binding)
          state (get--graph-state graph)
          next (+ 1 (first state))
          ref (cwr/create--ref graph 'grade next)
          readers (third (read--record graph actor subject version))
          grade (cwp/define--grade subject version actor score reason rubric)
          data (if request (record/with grade 'observation_request request) grade))
    (if (find--record graph ref next) (error 'duplicate-resource-ref))
    (commit--checkpoint graph next (list (list ref next readers data)) (third state))
    ref))

(define-function list--grades (session subject (optional at 'latest))
  (with (receipt (read--resource-version session subject at (get--session-grants session))
          version (record/get receipt 'version_ref)
          graph (second (resolve--session session))
          rows (second (get--graph-state graph))
          grades nil)
    ; Only matching grades need to be retained. Preserve newest-first order.
    (while rows
      (let (ref checkpoint readers data . metadata) (bel/pop rows)
        (when (and (pair? ref) (pair? (rest ref)) (identical? 'grade (second ref))
                   (> checkpoint 0) (= ref (cwr/create--ref graph 'grade checkpoint))
                   (= subject (record/get data 'subject_ref))
                   (= version (record/get data 'version_ref)))
          (bel/push (record/with data 'grade_ref ref) grades))))
    (reverse grades)))

(define-function review--resource (session subject rule (optional at 'latest))
  (with (grades (list--grades session subject at)
          grade (find grades
                      (function (item)
                        (and (= (record/get item 'grader_ref) (record/get rule 'reviewer_ref))
                             (= (record/get item 'rubric_ref) (record/get rule 'rubric_ref)))))
          score (if grade (record/get grade 'score)))
    (record/create 'requirement rule 'grade grade
      'status (if (not grade) 'missing (= score 0) 'ungradable
                  (>= score (record/get rule 'minimum)) 'passed 'below-threshold))))
(export grade--resource)
(export list--grades)
(export review--resource)
```

For configured actions the host maps each target and action to a proposal
slot and review rule in setup. The current proposal must equal the input.
Until the review passes, retrying the request leaves no invocation or
consumed grant. Already admitted requests retain normal retry semantics.

```rbel code=require-review
(define-function check--review (session graph target action input)
  (let policy (record/get (record/get (first graph) 'reviews) (list target action))
    (if policy
        (let subject (cwr/get--graph-resource-ref graph (record/get policy 'slot))
          (if (not (= input (read--resource session subject))) (error 'different-proposal))
          (let review (review--resource session subject (record/get policy 'rule))
            (if (not (identical? 'passed (record/get review 'status)))
                (error (list 'review-required (record/get review 'status)))))))))
```

Creating a conversation copies the collection's participants and inbox
subscriptions. The runtime stores the conversation, invocation, and final
outcome together. `cwr/invoke--action` returns the invocation ref, which the caller
can pass to `cwr/await--outcome` to find the already-recorded outcome. Reading
that outcome gives the caller the new conversation ref.

`cwr/create--conversation` performs those steps and returns the conversation
ref, using the calling participant's graph grants. The underlying operations
remain available when the caller needs the invocation or outcome itself.

```rbel code=demo-create-conversation
(define-function create--completed-invocation (outcome)
  (list '(state completed) (list 'final_outcome_ref outcome)))

(define-function create--ref (instance kind checkpoint)
  (list (record/get (first instance) 'ref) kind checkpoint))

(define-function create--outcome (status invocation checkpoint result)
  (list (list 'status_code status) '(complete t)
        (list 'invocation_ref invocation)
        (list 'checkpoint_ref checkpoint)
        (list 'result result)))

(define-function invoke--action (session collection action input grants)
  (if (and (identical? action 'create--conversation) (not input))
      (let (actor instance) (authorize--operation session action grants)
        (let (latest records sends . indexes) (get--graph-state instance)
          (let (ref version readers config) (read--record instance actor collection latest)
            (let checkpoint (+ latest 1)
              (bel/with (conversation (create--ref instance 'conversation checkpoint)
                     invocation (create--ref instance 'create-conversation checkpoint)
                     outcome (create--ref instance 'create-conversation-outcome checkpoint)
                     members (or (record/get config 'members) (record/get config 'participants)))
                (if (and (not (indexed-reference? ref (record/get (first instance) 'ref)
                                                   (entity-plan (get--graph-state instance))))
                         (identical? action (record/get config 'action)) (contains? members actor))
                    (do
                      (commit--checkpoint instance checkpoint
                        (list
                          (list conversation checkpoint members
                            (list (list 'participants members)
                                  (list 'inboxes (record/get config 'inboxes))
                                  '(message_refs nil)))
                          (list invocation checkpoint members (create--completed-invocation outcome))
                          (list outcome checkpoint members
                            (create--outcome 200 invocation checkpoint
                              (list (list 'conversation_ref conversation)))))
                        sends)
                      invocation)
                    (error 'permission-denied)))))))
      (error 'unsupported-invocation)))

(define-function await--outcome (session invocation)
  (let (actor instance) (resolve--session session)
    (let (ref version readers data)
         (read--record instance actor invocation (first (get--graph-state instance)))
      (when (indexed-reference? ref (record/get (first instance) 'ref)
                                (entity-plan (get--graph-state instance)))
        (error 'outcome-unavailable))
      (or (record/get data 'final_outcome_ref) (error 'outcome-unavailable)))))

(define-function create--conversation (session collection)
  (with (grants (get--session-grants session)
          invocation (invoke--action session collection 'create--conversation nil grants)
          outcome (read--resource session
                               (await--outcome session invocation) grants))
    (if (not (= 200 (record/get outcome 'status_code))) (error 'conversation-creation-failed))
    (or (record/get (record/get outcome 'result) 'conversation_ref)
        (error 'conversation-creation-failed))))
(export create--ref)
(export invoke--action)
(export await--outcome)
(export create--conversation)
```

## Publish a named change

The trusted publisher receives a checked replacement. Keep values out of
the receipt so a later read cannot recover a field after revocation.

```rbel code
(define-function publish--mutation (graph state actor ref name data readers (optional parent) (optional revisions))
  (with (next (+ 1 (first state))
         invocation (create--ref graph 'entity-invocation next)
         outcome (create--ref graph 'entity-outcome next)
         audience (list actor))
    (unless (identical? state (get--graph-state graph)) (error 'stale-graph))
    (commit--checkpoint graph next
      (append (list (list ref next readers data)) (when parent (list parent))
        (list (list invocation next audience
              (record/with (create--completed-invocation outcome)
                           'caller_ref actor 'target_ref ref 'action name))
            (list outcome next audience
              (create--outcome 200 invocation next (record/create 'entity_ref ref)))))
      (third state) t nil revisions)
    invocation))
(export publish--mutation)
```


Sending a message stores the caller's text and adds an item to each subscribed
recipient's inbox at the same checkpoint. The item names the message and
checkpoint so @gm can read the original text. Repeating the same send returns
its existing receipt. Reusing the same send ID for a different conversation or
text raises a conflict.

```rbel code=demo-send-message
(define-function create--delivery (instance latest checkpoint message subscription)
  (let (recipient inbox) subscription
    (let (ref version readers data) (read--record instance recipient inbox latest)
      (let item (list (list 'item_ref (list message recipient))
                      '(reason subscription)
                      (list 'source_message_ref message)
                      (list 'source_checkpoint_ref checkpoint)
                      '(state pending))
        (list inbox checkpoint readers
          (list (list 'items (prepend (record/get data 'items) item))))))))

(define-function append--ref (data field ref)
  (put field
       (list (append (record/get data field) (list ref)))
       data))

(define-function read--editable-row (instance actor ref)
  (let row (if (get (second ref) (first (entity-plan (get--graph-state instance))))
               (first (latest-entry instance ref))
               (find--record instance ref (first (get--graph-state instance))))
    (if (and row (contains? (third row) actor)) row (error 'resource-unavailable))))

(define-function append--link (instance ref data field child)
  (if (get field (record/get (third (entity-plan (get--graph-state instance))) (second ref)))
      (record/with data field (list 'append-link child))
      (append--ref data field child)))

(define-function post--message (instance actor conversation send-id text)
  (let (latest records sends . indexes) (get--graph-state instance)
    (let (ref version members data . metadata) (read--editable-row instance actor conversation)
      (let checkpoint (+ latest 1)
        (bel/with (message (create--ref instance 'message checkpoint)
               invocation (create--ref instance 'post checkpoint)
               outcome (create--ref instance 'post-outcome checkpoint)
               recipients (filter (record/get data 'inboxes)
                                (function (entry) (not (identical? actor (first entry))))))
          (let receipt (list (list 'message_ref message)
                             (list 'invocation_ref invocation)
                             (list 'checkpoint_ref checkpoint))
            (commit--checkpoint instance checkpoint
              (append
                (list
                  (list message checkpoint members
                    (list (list 'author_ref actor)
                          (list 'conversation_ref conversation)
                          (list 'text text)))
                  (list conversation checkpoint members
                    (append--link instance conversation data 'message_refs message))
                  (list invocation checkpoint members (create--completed-invocation outcome))
                  (list outcome checkpoint members
                    (create--outcome 200 invocation checkpoint
                      (list (list 'message_ref message)))))
                (map recipients
                     (function (subscription)
                       (create--delivery instance latest checkpoint message subscription))))
              (prepend sends (list (list actor send-id) conversation text receipt)))
            receipt))))))

(define-function send--message (session conversation request grants)
  (let (actor instance) (authorize--operation session 'send-message grants)
    (bel/with (send-id (record/get request 'send_id)
           text (record/get request 'text)
           sends (request-tree (get--graph-state instance)))
      (if (and (pair? conversation) (identical? (second conversation) 'conversation)
               (string? send-id) send-id (string? text) text)
          (let previous (find--entry sends (prepend send-id actor))
            (if previous
                (let (key previous-conversation previous-text receipt) previous
                  (if (and (= conversation previous-conversation) (= text previous-text))
                      receipt
                      (error 'send-id-conflict)))
                (post--message instance actor conversation send-id text)))
          (error 'invalid-message)))))
(export send--message)
```

Starting a response links pending work to the source message. When @gm supplies
an inbox item, the runtime checks the acknowledgement grant and updates that
item in the same commit. The inbox record stays visible to its owner.

```rbel code=demo-start-response
(define-function create--request-key (operation actor request-id)
  (if (and request-id (string? request-id))
      (list operation actor request-id)
      (error 'invalid-request-id)))

(define-function retry--request (key input requests)
  (let previous (get key requests)
    (if previous
        (if (= input (second previous))
            (third previous)
            (error 'request-id-conflict)))))

(define-function acknowledge--item (instance actor conversation source item-ref latest checkpoint)
  (let (ref version readers thread) (read--record instance actor conversation latest)
    (let inbox (record/get (record/get thread 'inboxes) actor)
      (let (ref version readers data) (read--record instance actor inbox latest)
        (let items (record/get data 'items)
          (let item (find items (function (entry) (= item-ref (record/get entry 'item_ref))))
            (if (and item (= source (record/get item 'source_message_ref))
                     (identical? 'pending (record/get item 'state)))
                (list inbox checkpoint readers
                  (list (list 'items
                    (map items
                         (function (entry)
                           (if (identical? entry item) (put 'state '(acknowledged) entry) entry))))))
                (error 'inbox-item-unavailable))))))))

(define-function admit--response (instance caller actor integration request key)
  (let (latest records requests . indexes) (get--graph-state instance)
    (bel/with (source (record/get request 'source_message_ref)
           item-ref (record/get request 'acknowledge_inbox_item_ref)
           checkpoint (+ latest 1))
      (let (ref version members message) (read--record instance actor source latest)
        (let conversation (record/get message 'conversation_ref)
          (if (and conversation (pair? source) (identical? 'message (second source))
                   (contains? members caller))
              (let invocation (create--ref instance 'response checkpoint)
                (let receipt (list (list 'invocation_ref invocation)
                                   (list 'checkpoint_ref checkpoint)
                                   (list 'execution_integration_ref integration))
                  (commit--checkpoint instance checkpoint
                    (prepend (if item-ref
                          (list (acknowledge--item instance actor conversation
                                  source item-ref latest checkpoint)))
                      (list invocation checkpoint members
                        (append
                          (list '(state pending)
                                (list 'source_message_ref source)
                                (list 'conversation_ref conversation)
                                (list 'executor_ref actor)
                                (list 'execution_integration_ref integration))
                          (if (identical? 'respond_to--message (first key))
                              (list '(action respond_to--message)
                                    (list 'caller_ref caller)
                                    (list 'required_execution_integration_ref integration))))))
                    (prepend requests (list key (list actor request) receipt)))
                  receipt))
              (error 'invalid-source-message)))))))

(define-function start--response (session participant request grants)
  (let (actor instance) (authorize--operation session 'start-response grants)
    (let integration (third (get--session-binding session))
      (if (not (and (identical? actor participant)
                   (identical? integration (record/get (record/get (first instance) 'bindings) actor))))
          (error 'permission-denied)
          (do
            (if (record/get request 'acknowledge_inbox_item_ref)
                (authorize--operation session 'acknowledge-inbox-item grants))
            (let key (create--request-key 'start-response actor (record/get request 'request_id))
              (or (retry--request key (list participant request) (third (get--graph-state instance)))
                  (admit--response instance actor participant integration request key))))))))
(export start--response)
```

`reply_to--message` checks the declared resource versions before storing
the reply. A successful commit links the reply to the original message and
completes the response and the reply action together.

```rbel code=demo-reply
(define-function find--reply-conflict (instance actor latest dependencies)
  (find dependencies
        (function ((ref expected))
          (let (ref version readers data) (read--record instance actor ref latest)
            (not (= expected version))))))

(define-function finish--response (instance actor integration conversation request key)
  (let (latest records requests . indexes) (get--graph-state instance)
    (let response (record/get request 'fulfills_invocation_ref)
      (let (ref version members data) (read--record instance actor response latest)
        (if (not (and (identical? 'response (second ref))
                     (identical? actor (record/get data 'executor_ref))
                     (identical? integration (record/get data 'execution_integration_ref))
                     (= conversation (record/get data 'conversation_ref))
                     (identical? 'pending (record/get data 'state))))
            (error 'response-unavailable)
            (bel/with (text (record/get (record/get request 'reply) 'text)
                   evidence (record/get request 'evidence_refs)
                   dependencies (record/get request 'resource_version_dependencies)
                   checkpoint (+ latest 1))
              (bel/with (invocation (create--ref instance 'reply-action checkpoint)
                     outcome (create--ref instance 'reply-action-outcome checkpoint)
                     reply (create--ref instance 'message checkpoint)
                     response-outcome (create--ref instance 'response-outcome checkpoint))
                (let conflict (find--reply-conflict instance actor latest dependencies)
                  (let status (if conflict 409
                                  (and text (string? text)
                                       (not (record/get request 'game_state_edits))
                                       (all? evidence
                                             (function (evidence-ref)
                                               (read--record instance actor evidence-ref latest)))) 200
                                  400)
                    (commit--checkpoint instance checkpoint
                      (if (= status 200)
                          (let (ref version readers thread)
                               (read--editable-row instance actor conversation)
                            (list
                              (list reply checkpoint members
                                (append
                                  (list (list 'author_ref actor)
                                        (list 'conversation_ref conversation)
                                        (list 'reply_to_message_ref (record/get data 'source_message_ref))
                                        (list 'fulfilled_invocation_ref response)
                                        (list 'text text))
                                  (if evidence (list (list 'evidence_refs evidence)))))
                              (list conversation checkpoint readers
                                (append--link instance conversation thread 'message_refs reply))
                              (list response checkpoint members
                                (put 'final_outcome_ref (list response-outcome)
                                  (put 'state '(completed) data)))
                              (list response-outcome checkpoint members
                                (create--outcome 200 response checkpoint
                                  (list (list 'reply_message_ref reply))))
                              (list invocation checkpoint members (create--completed-invocation outcome))
                              (list outcome checkpoint members
                                (create--outcome 200 invocation checkpoint
                                  (list (list 'reply_message_ref reply)
                                        (list 'fulfilled_invocation_ref response)
                                        (list 'response_outcome_ref response-outcome))))))
                          (list
                            (list invocation checkpoint (list actor)
                              (list '(state failed) (list 'final_outcome_ref outcome)))
                            (list outcome checkpoint (list actor)
                              (create--outcome status invocation checkpoint
                                (if conflict (list (list 'conflicting_dependency conflict))
                                    '((reason invalid-reply)))))))
                      (prepend requests (list key (list conversation request) invocation)))
                    invocation)))))))))

```

A response request can require an installed software integration. The runtime
admits the response under @gm’s identity, then calls that integration with its
own session. Repeating the request returns the original invocation ref.

```rbel code=demo-request-response
(define-function fail--unfinished-response (instance actor invocation)
  (let (latest records requests . indexes) (get--graph-state instance)
    (let (ref version readers data) (read--record instance actor invocation latest)
      (if (and (identical? 'response (second ref)) (identical? 'pending (record/get data 'state)))
          (let checkpoint (+ latest 1)
            (let outcome (create--ref instance 'response-outcome checkpoint)
              (commit--checkpoint instance checkpoint
                (list
                  (list invocation checkpoint readers
                    (put 'final_outcome_ref (list outcome) (put 'state '(failed) data)))
                  (list outcome checkpoint readers
                    (create--outcome 500 invocation checkpoint
                      '((reason software-response-failed)))))
                requests)))))))

(export fail--unfinished-response)

```

A session integration with a declared response action and execution grants
can pull pending responses. Admission persists the work before returning.
A pull leaves it pending until the atomic reply commit, so one consumer
per integration can resume after a restart. This scan assumes a small graph.
Inline handlers still run to completion during dispatch.

```rbel code=session-responses
(define-function session-response? (fixture actor integration)
  (let route (list actor integration)
    (and (contains? (record/get fixture 'manual_integrations) route)
         (record/get (record/get fixture 'execution_grants) route)
         (record/get (record/get fixture 'actions) (list actor 'respond_to--message)))))

(define-function next--response (session grants)
  (let (actor instance) (authorize--operation session 'execute--invocation grants)
    (let integration (third (get--session-binding session))
      (unless (session-response? (first instance) actor integration)
        (error 'unsupported-response-integration))
      (let row (find (reverse (second (get--graph-state instance)))
                     (function ((ref version readers data . metadata))
                       (and (pair? ref) (identical? 'response (second ref))
                            (identical? 'pending (record/get data 'state))
                            (identical? 'respond_to--message (record/get data 'action))
                            (identical? actor (record/get data 'executor_ref))
                            (identical? integration (record/get data 'execution_integration_ref))
                            (identical? 'pending (record/get (read--resource session ref grants) 'state)))))
        (when row (first row))))))
(export next--response)
```

## Invite a responder to an existing conversation

A participant can invite a coworker with a session that can answer
messages. Change the readers of the conversation and future messages.
Earlier messages keep their original readers, including on a retry.

```rbel code=invite-responder
(define-function invite--coworker (session conversation actor id)
  (with ((caller graph) (authorize--operation session 'respond_to--message (get--session-grants session))
         (latest records requests . indexes) (get--graph-state graph)
         key (create--request-key 'invite-coworker caller id)
         input (list conversation actor)
         fixture (first graph))
    (or (retry--request key input requests)
        (let (ref version readers data) (read--record graph caller conversation latest)
          (unless (and (identical? 'conversation (second ref))
                       (contains? (record/get data 'participants) caller)
                       (session-response? fixture actor (record/get (record/get fixture 'bindings) actor)))
            (error 'invalid-recipient))
          (with (next (+ 1 latest)
                 members (if (contains? readers actor) readers (append readers (list actor))))
            (commit--checkpoint graph next
              (list (list ref next members (record/with data 'participants members)))
              (prepend requests (list key input actor)))
            actor)))))
(export invite--coworker)
```

## Stop a pending response

```rbel code=stop-pending

; A current participant with access to the request can stop it. Completion
; and withdrawal compete for the same pending state in the graph log.
(define-function stop--response (session invocation request-id (optional time))
  (let (actor graph) (authorize--operation session 'respond_to--message (get--session-grants session))
    (let (latest records requests . indexes) (get--graph-state graph)
      (let (ref version readers data) (read--record graph actor invocation latest)
        (unless (and (identical? 'response (second ref))
                     (identical? 'respond_to--message (record/get data 'action))
                     (let (room version audience thread)
                       (read--record graph actor (record/get data 'conversation_ref) latest)
                     (and (contains? (record/get thread 'participants) actor)
                          (read--record graph actor (record/get data 'source_message_ref) latest))))
          (error 'unauthorized-stop))
        (when (identical? 'pending (record/get data 'state))
          (with (checkpoint (+ latest 1) outcome (create--ref graph 'response-outcome checkpoint))
            (commit--checkpoint graph checkpoint
              (list (list invocation checkpoint readers
                      (record/with data 'state 'stopped 'final_outcome_ref outcome
                        'stop_request_id request-id 'stopped_by actor 'stopped_at_ms time))
                    (list outcome checkpoint readers
                      (create--outcome 409 invocation checkpoint (record/create 'reason 'stopped-by-participant 'stopped_by actor))))
              requests)))))))
(export stop--response)

; Stage a local provider request without running the provider during an edit.
(define-function queue--response (session target request)
  (let (actor graph) (authorize--operation session 'respond_to--message (get--session-grants session))
    (with (fixture (first graph)
            integration (record/get (record/get fixture 'bindings) target)
            key (create--request-key 'respond_to--message actor (record/get request 'request_id)))
      (unless (record/get (record/get fixture 'software_responses) (list target integration))
        (error 'unsupported-response-integration))
      (or (retry--request key (list target request) (third (get--graph-state graph)))
          (admit--response graph actor target integration request key)))))
(export queue--response)

(define-function dispatch--response (instance caller target request key)
  (with (fixture (first instance)
          integration (or (record/get request 'required_execution_integration_ref)
                          (record/get (record/get fixture 'bindings) target))
          handler (record/get (record/get fixture 'software_responses) (list target integration)))
    (unless (or handler (session-response? fixture target integration))
      (error 'unsupported-response-integration))
    (when (record/get request 'acknowledge_inbox_item_ref) (error 'invalid-response-request))
    (let receipt (admit--response instance caller target integration request key)
      (let invocation (record/get receipt 'invocation_ref)
        (when handler
          (let session (open--session instance target integration)
            (let (ref version readers data)
                 (read--record instance target invocation (record/get receipt 'checkpoint_ref))
              (safe (handler session invocation
                      (record/get data 'source_message_ref) (record/get data 'conversation_ref)))
              (fail--unfinished-response instance target invocation))))
        invocation))))

(define-function request--message-invocation (session target action request grants)
  (if (not (contains? '(reply_to--message respond_to--message) action)) (error 'unsupported-invocation)
      (let (actor instance) (authorize--operation session action grants)
        (let key (create--request-key action actor (record/get request 'request_id))
          (let previous (retry--request key (list target request) (third (get--graph-state instance)))
            (if (identical? action 'respond_to--message)
                (if previous (record/get previous 'invocation_ref)
                    (dispatch--response instance actor target request key))
                (or previous
                    (finish--response instance actor
                      (third (get--session-binding session)) target request key))))))))
```

A read receipt identifies the version @gm saw. The conversation's
`reaction_refs` lists the active reactions. Each session can add or remove
its own reaction using the source message, its conversation as `audience_ref`
and the exact `reaction.emoji` string. Grant `add-reaction` and
`remove-reaction` independently.

A new request records a completed invocation even if the desired state
already holds. Add returns the active ref. Remove returns the removed ref
or nil if absent. Earlier checkpoints and receipts remain readable.
Retrying a request returns the original receipt without changing the current
reactions. No message or response request is created.

### Find reactions on one message

Keep the conversation's ordered list for existing readers. Group the same
refs by message so an ordinary read or write only opens reactions on its
source. Older logs have just the ordered list. Derive the groups from it
and save them with the next reaction change, without rewriting history.

```rbel code=reaction-groups
(define-function group-reactions (instance latest refs groups)
  (if (not refs) groups
      (let data (third (rest (find--record instance (first refs) latest)))
        (group-reactions instance latest (rest refs)
          (append--ref groups (record/get data 'source_message_ref) (first refs))))))

(define-function reaction-groups (instance latest thread)
  (if (get 'reactions_by_message thread) (record/get thread 'reactions_by_message)
      (group-reactions instance latest (record/get thread 'reaction_refs) nil)))

(define-function matching-reactions (instance latest refs actor emoji)
  (filter refs (function (ref)
    (let data (third (rest (find--record instance ref latest)))
      (and (= actor (record/get data 'author_ref))
           (= emoji (record/get (record/get data 'reaction) 'emoji)))))))

(define-function change-reactions (thread groups source added removed)
  (let update (function (refs)
                (if added (append refs (list added))
                    (filter refs (function (ref) (not (contains? removed ref))))))
    (let current (update (record/get groups source))
      (record/with thread 'reaction_refs (update (record/get thread 'reaction_refs))
        'reactions_by_message (if current (put source (list current) groups)
                                  (record/without groups source))))))
```

A participant can read a new post without access to earlier reactions in
the same conversation. Check access to the post first, then return only
the reactions on that post that the participant can read. Older writers
could save the same reaction twice. Show it once and keep both refs for
removal.

```rbel code=list-message-reactions
(define-function list--reactions (session source)
  (with ((actor instance) (authorize--operation session 'read-resource (get--session-grants session))
         latest (first (get--graph-state instance))
         message (third (rest (read--record instance actor source latest)))
         audience (record/get message 'conversation_ref)
         thread (third (rest (read--record instance actor audience latest)))
         groups (reaction-groups instance latest thread))
    (let visible (filter (map (record/get groups source)
              (function (ref)
                (let (key version readers data . metadata) (find--record instance ref latest)
                  (when (and (identical? 'reaction (second key))
                             (contains? readers actor) (= source (record/get data 'source_message_ref)))
                    data)))) (function (data) data))
      (bel/dedup visible (function (a b)
        (and (= (record/get a 'author_ref) (record/get b 'author_ref))
             (= (record/get (record/get a 'reaction) 'emoji)
                (record/get (record/get b 'reaction) 'emoji))))))))
(export list--reactions)
```

### Commit message activity

A new member may see the conversation without seeing earlier messages.
Share a reaction and its operation records only with current members who
could read the source. Keep the conversation itself open to all members.

Even when the active list stays the same, commit the invocation outcome
and request receipt together so an earlier retry cannot undo a later edit.

```rbel code=demo-message-activity
(define-function record--message-activity (instance actor operation source request key)
  (with (state (get--graph-state instance)
         latest (first state)
         checkpoint (+ latest 1)
         row (read--record instance actor source latest)
         message (third (rest row))
         audience (record/get request 'audience_ref)
         reaction (record/get request 'reaction)
         emoji (record/get reaction 'emoji)
         source-version (record/get request 'source_version_ref)
         read-receipt (identical? operation 'publish-read-receipt)
         removing (identical? operation 'remove-reaction))
    (unless (and (pair? source) (identical? (second source) 'message)
                 (= audience (record/get message 'conversation_ref))
                 (if read-receipt (= source-version (second row))
                     (and emoji (string? emoji))))
      (error 'invalid-message-activity))
    (let (ref version members thread) (read--record instance actor audience latest)
      (with (readers (if read-receipt members
                     (filter members (function (member) (contains? (third row) member))))
             groups (unless read-receipt (reaction-groups instance latest thread))
             matches (matching-reactions instance latest (record/get groups source) actor emoji)
             creating (not (or removing matches))
             activity (if creating
                          (create--ref instance (if read-receipt 'read-receipt 'reaction) checkpoint)
                          (first matches))
             invocation (create--ref instance operation checkpoint)
             outcome (create--ref instance 'message-activity-outcome checkpoint)
             result (list (list (if read-receipt 'read_receipt_ref 'reaction_ref) activity))
             receipt (append result (list (list 'invocation_ref invocation)
                                          (list 'checkpoint_ref checkpoint)))
             updated (if read-receipt (append--ref thread 'read_receipt_refs activity)
                         creating (change-reactions thread groups source activity nil)
                         (and removing matches) (change-reactions thread groups source nil matches))
             changes (append
               (when creating
                 (list (list activity checkpoint readers
                   (list (list 'author_ref actor)
                         (list 'audience_ref audience)
                         (list 'source_message_ref source)
                         (if read-receipt (list 'source_version_ref source-version)
                             (list 'reaction reaction))))))
               (when updated (list (list audience checkpoint members updated)))))
        (commit--checkpoint instance checkpoint
          (append changes
            (list (list invocation checkpoint readers (create--completed-invocation outcome))
                  (list outcome checkpoint readers (create--outcome 200 invocation checkpoint result))))
          (prepend (third state) (list key (list source request) receipt)))
        receipt))))

(define-function publish--message-activity (session operation source request grants)
  (let (actor instance) (authorize--operation session operation grants)
    (let key (create--request-key operation actor (record/get request 'request_id))
      (or (retry--request key (list source request) (third (get--graph-state instance)))
          (record--message-activity instance actor operation source request key)))))

(define-function publish--read-receipt (session source request grants)
  (publish--message-activity session 'publish-read-receipt source request grants))

(define-function add--reaction (session source request grants)
  (publish--message-activity session 'add-reaction source request grants))
(define-function remove--reaction (session source request grants)
  (publish--message-activity session 'remove-reaction source request grants))
(export remove--reaction)
(export publish--read-receipt)
(export add--reaction)
```

Once the response is pending, its executor can publish `responding` to the
conversation. The runtime links the response and conversation to the progress
outcome at the same checkpoint. The outcome stays in history when the reply
completes the response.

```rbel code=demo-publish-progress
(define-function record--progress (instance actor invocation request key)
  (let (latest records requests . indexes) (get--graph-state instance)
    (let (ref version readers response) (read--record instance actor invocation latest)
      (bel/with (audience (record/get request 'audience_ref)
             activity (record/get request 'activity))
        (if (not (and (identical? 'response (second ref))
                     (identical? actor (record/get response 'executor_ref))
                     (identical? 'pending (record/get response 'state))
                     (identical? 'responding activity)
                     (= audience (record/get response 'conversation_ref))))
            (error 'invalid-progress)
            (let (ref version members thread) (read--record instance actor audience latest)
              (let checkpoint (+ latest 1)
                (let outcome (create--ref instance 'progress-outcome checkpoint)
                  (let published
                       (list '(status_code 200) '(complete nil)
                             (list 'invocation_ref invocation)
                             (list 'outcome_ref outcome)
                             (list 'checkpoint_ref checkpoint)
                             (list 'result (list (list 'activity activity))))
                    (commit--checkpoint instance checkpoint
                      (list
                        (list outcome checkpoint members published)
                        (list invocation checkpoint readers
                          (put 'progress_outcome_ref (list outcome) response))
                        (list audience checkpoint members
                          (append--ref thread 'progress_outcome_refs outcome)))
                      (prepend requests (list key (list invocation request) published)))
                    published)))))))))

(define-function publish--progress (session invocation request grants)
  (let (actor instance) (authorize--operation session 'publish-progress grants)
    (let key (create--request-key 'publish-progress actor (record/get request 'submission_id))
      (or (retry--request key (list invocation request) (third (get--graph-state instance)))
          (record--progress instance actor invocation request key)))))
(export publish--progress)
```

## Action admission and execution

A graph supplies `actions`, keyed by target and action. Each contract names its
capability and input/output predicates. The selected binding identifies an
executor integration; `action_handlers` optionally supplies software for it.
A person integration needs no software handler. Configuration functions are
trusted local code, and fixture grants remain operation allowlists.

Requesting an action records its invocation, validates the input and caller's
authority, and selects execution. An accepted invocation stays pending. The
request neither calls a handler nor waits for a result. Request IDs recover the
same invocation; changed inputs under an existing ID are conflicts.

```rbel code=action-admission
; Keep the some/id/mem pattern for indexed grant lookup.
(define-function action-permitted? (graph actor capability grants)
  (bel/some (function ((ref grantee operations))
          (and (identical? actor grantee) (bel/mem ref grants) (bel/mem capability operations)))
        (record/get (first graph) 'grants)))

(define-function get--action-contract (graph target action)
  (record/get (record/get (first graph) 'actions) (list target action)))

(export action-permitted?)
(export get--action-contract)
```

## Issue one grant for a pending task

A graph owner can give an issuer permission to authorize one exact call.
Each entry in `delegations` names the issuer, recipient, target, action
and input. An issuer presents the pending task it sent to the recipient.
The task must carry the agreed input. The resulting grant only authorizes
a child of that task. It confers no right to issue another grant.

The authority has one stable grant reference in this graph. A repeat
issuance for the same task returns the same grant, even after use.
Only the issuer, recipient and graph owner can read this record, and
each still needs read permission.

```rbel code=issue-grant
(define-function issue--grant (session authority task)
  (let (issuer graph) (resolve--session session)
    (let (latest records requests . indexes) (get--graph-state graph)
      (with (policy (record/get (record/get (first graph) 'delegations) authority)
              recipient (record/get policy 'recipient)
              ref (create--ref graph 'issued-grant authority)
              prior (find--record graph ref latest))
        (if (not (identical? issuer (record/get policy 'issuer))) (error 'permission-denied))
        (let (key version readers work) (read--record graph issuer task latest)
          (if (not (and (identical? (second task) 'invocation)
                       (identical? issuer (record/get work 'caller_ref))
                       (identical? recipient (record/get work 'executor_ref))
                       (= (record/get policy 'input) (record/get work 'input))))
              (error 'permission-denied))
          (if prior
              (if (and (< 0 (second prior))
                       (= task (record/get (third (rest prior)) 'task_ref)))
                  ref (error 'permission-denied))
              (not (identical? 'pending (record/get work 'state))) (error 'permission-denied)
              (let grant (record/with policy 'authority_ref authority 'task_ref task)
                (commit--checkpoint graph (+ latest 1)
                  (list (list ref (+ latest 1)
                          (list issuer recipient (record/get (first graph) 'owner_ref)) grant))
                  requests)
                ref)))))))

(export issue--grant)
```

### Withdraw permission before admission

The graph owner may revoke an unused issued grant. Keep its previous
versions for review. Repeating the withdrawal leaves the checkpoint
unchanged. Once CWR selects the executor the grant is spent, so revocation
cannot cancel an admitted call or undo a completed booking.

```rbel code=revoke-grant
(define-function revoke--grant (session ref)
  (let (actor graph) (resolve--session session)
    (if (not (and (identical? actor (record/get (first graph) 'owner_ref))
                 (pair? ref) (identical? (second ref) 'issued-grant)))
        (error 'permission-denied))
    (let (latest records requests . indexes) (get--graph-state graph)
      (let (key version readers grant) (read--record graph actor ref latest)
        (if (not (< 0 version)) (error 'permission-denied)
            (record/get grant 'used_by) (error 'grant-already-used)
            (not (record/get grant 'revoked_by))
            (commit--checkpoint graph (+ latest 1)
              (list (list key (+ latest 1) readers
                      (record/with grant 'revoked_by actor 'revoked_at (+ latest 1))))
              requests))
        ref))))

(export revoke--grant)
```

### Explain a refused grant

Match the recipient, task, target and action before explaining a refusal.
Only callers who can read the grant get details. Report changed field names
without copying values. Exact equality still decides whether the grant
applies, including for non-record inputs and reordered fields.

```rbel code=evaluate-issued-grant
(define-function changed--fields (approved requested)
  (if (and (cwr/assembly-record? approved) (cwr/assembly-record? requested))
      (filter (unique (map (append approved requested) first))
            (function (key) (not (= (get key approved) (get key requested)))))))

; Return (entry explanation). Only an entry can authorize execution.
(define-function evaluate--issued-grant (session graph actor target action request grants)
  (if (and (pair? grants) (not (rest grants)) (pair? (first grants))
           (identical? (second (first grants)) 'issued-grant))
      (let entry (find--record graph (first grants) (first (get--graph-state graph)))
        (if (and entry (< 0 (second entry)))
            (let grant (third (rest entry))
              (if (and (identical? actor (record/get grant 'recipient))
                       (identical? target (record/get grant 'target))
                       (identical? action (record/get grant 'action))
                       (= (record/get request 'parent_invocation_ref) (record/get grant 'task_ref)))
                  (with (approved (record/get grant 'input)
                          requested (record/get request 'input)
                          reason (if (record/get grant 'used_by) 'grant-already-used
                                     (record/get grant 'revoked_by) 'grant-revoked
                                     (not (= approved requested)) 'input-mismatch))
                    (if (not reason) (list entry nil)
                        (safe (read--resource session (first grants)))
                        (list nil (if (identical? reason 'input-mismatch)
                                      (record/create 'reason reason 'fields
                                        (changed--fields approved requested))
                                      (record/create 'reason reason)))))))))))
```

## Request work while executing an action

Only the selected executor can link new work to an active parent. A
received action is running. The older message response path performs its
work while pending. A retry recovers the existing child before this check.

Only the child caller and target can read its records, and they still
need a read grant. The child requires its own action grant.

```rbel code=check-parent
(define-function check--parent (session parent)
  (let (actor graph route) (get--session-binding session)
    (let (ref version audience data)
         (read--record graph actor parent (first (get--graph-state graph)))
      (if (not (and (identical? actor (record/get data 'executor_ref))
                   (identical? route (record/get data 'execution_integration_ref))
                   (or (and (identical? 'invocation (second ref)) (identical? 'running (record/get data 'state)))
                       (and (identical? 'response (second ref)) (identical? 'pending (record/get data 'state))))))
          (error 'inactive-or-unowned-parent)))))
```

Admission records the parent reference alongside the child's own caller,
input and grants. The outcome keeps the same readers as the invocation.

```rbel code=admit-action
(define-function admit--action (session graph actor target action request grants key)
  (if (record/get request 'parent_invocation_ref)
      (check--parent session (record/get request 'parent_invocation_ref)))
  (let (latest records requests . indexes) (get--graph-state graph)
    (let checkpoint (+ latest 1)
      (let invocation (create--ref graph 'invocation checkpoint)
        (commit--checkpoint graph checkpoint
          (list (list invocation checkpoint (list actor target)
            (append
              (list '(state pending)
                    (list 'caller_ref actor)
                    (list 'target_ref target)
                    (list 'action action)
                    (list 'input (record/get request 'input))
                    (list 'requested_grant_refs grants)
                    (list 'outcome_refs nil))
              (if (record/get request 'parent_invocation_ref)
                  (list (list 'parent_invocation_ref
                              (record/get request 'parent_invocation_ref)))))))
          (prepend requests (list key (list target request grants) invocation)))
        invocation))))

; Assign the executor and consume the grant at the same checkpoint.
(define-function select--action (graph actor invocation integration issued)
  (let (latest records requests . indexes) (get--graph-state graph)
    (let (ref version readers data) (read--record graph actor invocation latest)
      (commit--checkpoint graph (+ latest 1)
        (prepend (if issued
              (let (grant-ref version audience grant) issued
                (list (list grant-ref (+ latest 1) audience
                        (record/with grant 'used_by invocation)))))
          (list invocation (+ latest 1) readers
                (put 'execution_integration_ref (list integration)
                  (put 'executor_ref (list (record/get data 'target_ref)) data))))
        requests)
      invocation)))

(define-function finish--action (graph actor invocation status result)
  (let (latest records requests . indexes) (get--graph-state graph)
    (let (ref version readers data) (read--record graph actor invocation latest)
      (let checkpoint (+ latest 1)
        (let outcome (create--ref graph 'outcome checkpoint)
          (commit--checkpoint graph checkpoint
            (list
              (list invocation checkpoint readers
                (put 'state (list (if (= status 200) 'completed 'failed))
                  (put 'final_outcome_ref (list outcome)
                    (append--ref data 'outcome_refs outcome))))
              (list outcome checkpoint readers
                (create--outcome status invocation checkpoint result)))
            requests)
          invocation)))))

```

Omitting the integration uses the coworker's default. To select another
integration, the host must assign it execution grants for this coworker.
A session can receive the request by hand. Automated integrations also
need a handler for the requested action.

```rbel code=select-action-integration
(define-function select--action-integration (fixture target action required)
  (let default (record/get (record/get fixture 'bindings) target)
    (if (or (not required) (identical? required default)) default
        (and (symbol? required)
             (record/get (record/get fixture 'execution_grants) (list target required))
             (or (contains? (record/get fixture 'manual_integrations) (list target required))
                 (record/get (record/get fixture 'action_handlers) (list target required action))))
          required)))

(define-function request--action (session target action request grants)
  (let (actor graph) (resolve--session session)
    (let key (create--request-key action actor (record/get request 'request_id))
      (or (retry--request key (list target request grants) (third (get--graph-state graph)))
          (do (check--review session graph target action (record/get request 'input))
            (let invocation (admit--action session graph actor target action request grants key)
              (with (input (record/get request 'input)
                     contract (get--action-contract graph target action)
                     decision (evaluate--issued-grant session graph actor target action request grants)
                     issued (first decision)
                     integration (select--action-integration (first graph) target action
                                   (record/get request 'required_execution_integration_ref)))
                (if (not contract)
                    (finish--action graph actor invocation 404 '((reason action-unavailable)))
                    (not (safe ((record/get contract 'input_valid) input)))
                    (finish--action graph actor invocation 400 '((reason invalid-action-input)))
                    (not (or issued (action-permitted? graph actor (record/get contract 'capability) grants)))
                    (finish--action graph actor invocation 403
                      (if (second decision)
                          (record/create 'reason 'permission-denied 'explanation (second decision))
                          '((reason permission-denied))))
                    (not integration)
                    (finish--action graph actor invocation 422 '((reason integration-unavailable)))
                    (select--action graph actor invocation integration issued)))))))))

(define-function request--invocation (session target action request grants)
  (if (contains? '(reply_to--message respond_to--message) action)
      (request--message-invocation session target action request grants)
      (request--action session target action request grants)))
(export select--action-integration)
(export request--invocation)
```

## Say something and receive a response

`cwr/send--prompt` sends text and returns the reply text. It selects the caller's
grants from the graph and, when there is one other participant, addresses that
participant. Supply a recipient as the optional fourth argument when needed.
For asynchronous callers, `cwr/admit--prompt` commits the same post and returns
a pair of values in a list. The first is the send receipt. Call the second
once with no arguments to dispatch the response and obtain its text. A failed
response leaves the admitted post intact.

The recipient must belong to the conversation. The helper allocates fresh IDs;
call the individual operations directly when retries need stable IDs or when
the invocation itself is needed.

```rbel code=say
(define-function create--message-id (instance actor number)
  (let candidate (append "cwr-say-" (to-text number))
    (let requests (third (get--graph-state instance))
      (if (or (get (list actor candidate) requests)
              (get (list 'respond_to--message actor candidate) requests))
          (create--message-id instance actor (+ number 1))
          candidate))))

(define-function admit--prompt (session conversation text (optional recipient))
  (if (not (and text (string? text))) (error 'expected-message))
  (let (actor instance) (resolve--session session)
    (with (grants (get--session-grants session)
            thread (read--resource session conversation grants)
            others (filter (record/get thread 'participants)
                         (function (participant) (not (identical? participant actor))))
            target (if recipient
                       (if (contains? others recipient) recipient (error 'invalid-recipient))
                       (if (and others (not (rest others))) (first others)
                           (error 'ambiguous-recipient)))
            checked-send (authorize--operation session 'send-message grants)
            checked-response (authorize--operation session 'respond_to--message grants)
            request-id (create--message-id instance actor (first (get--graph-state instance)))
            post (send--message session conversation
                    (list (list 'send_id request-id) (list 'text text)) grants))
      (list post
        (function ()
          (with (invocation (request--invocation session target 'respond_to--message
                               (list (list 'request_id request-id)
                                     (list 'source_message_ref (record/get post 'message_ref))) grants)
                  outcome (read--resource session (await--outcome session invocation) grants))
            (if (not (= 200 (record/get outcome 'status_code))) (error 'response-failed))
            (record/get (read--resource session
                         (record/get (record/get outcome 'result) 'reply_message_ref) grants) 'text)))))))

(define-function send--prompt (session conversation text (optional recipient))
  ((second (admit--prompt session conversation text recipient))))
(export admit--prompt)
(export create--message-id)
(export send--prompt)
```

## Request a declared tool

CWR reads the tool selected for the session’s coworker and integration. The
selection supplies the target, action, and software binding. The action
contract supplies the input fields. A model calls the tool by name.

The session must own a pending `respond_to--message` invocation before it
can request the tool. CWR checks the name against the session’s declaration,
then uses ordinary action admission to validate arguments and check grants.
The parent invocation and call ID identify repeated delivery of the same call.

```rbel code=request-declared-tool
(define-function resolve--tool (session)
  (let (actor graph integration) (get--session-binding session)
    (let (ref version readers coworker)
         (read--record graph actor actor (first (get--graph-state graph)))
      (let selection (record/get (record/get coworker 'native_tools) integration)
        (bel/with (target (record/get selection 'target)
               action (record/get selection 'action)
               binding (record/get selection 'integration))
          (let contract (get--action-contract graph target action)
            (if (and contract (record/get contract 'input)
                     (record/get (record/get (first graph) 'action_handlers) (list target binding action)))
                (put 'input (list (record/get contract 'input)) selection)
                (error 'unavailable-tool-action))))))))

(define-function request--tool (session parent name call-id arguments grants)
  (let (actor graph integration) (get--session-binding session)
    (let (ref version readers response)
         (read--record graph actor parent (first (get--graph-state graph)))
      (if (not (and (pair? ref) (identical? 'response (second ref))
                   (identical? actor (record/get response 'executor_ref))
                   (identical? integration (record/get response 'execution_integration_ref))
                   (identical? 'respond_to--message (record/get response 'action))
                   (identical? 'pending (record/get response 'state))))
          (error 'tool-parent-unavailable))))
  (let tool (resolve--tool session)
    (if (not (= name (append "cwp." (record/get tool 'name))))
        (error 'unavailable-tool-action))
    (request--invocation session (record/get tool 'target) (record/get tool 'action)
      (list (list 'request_id (to-text (list parent call-id)))
            (list 'parent_invocation_ref parent)
            (list 'input arguments)
            (list 'required_execution_integration_ref (record/get tool 'integration)))
      grants)))
(export resolve--tool)
(export request--tool)
```

Here, the game master owns a pending response but has no declared tool. CWR
rejects the request before creating an invocation, leaving checkpoint zero
unchanged.

```rbel example=reject-undeclared-tool
(let graph (cwr/initialize--graph
             '((runtime_ref demo-runtime)
               (bindings ((gm codex)))
               (resources
                 ((gm ((ref gm)) (gm))
                  ((demo response 1) ((action respond_to--message)
                                      (state pending)
                                      (executor_ref gm)
                                      (execution_integration_ref codex)) (gm))))))
  (let session (cwr/open--session graph 'gm 'codex)
    (list (if (safe (cwr/request--tool session '(demo response 1) "cwp.roller--roll--die"
                     "call-1" '((sides 6)) nil))
              'admitted 'rejected)
          (first (cwr/get--graph-state graph)))))
=> (rejected 0)
```

## Receive pending work

The executor opens its own participant-bound session. Receiving an invocation
requires an execution grant and must match both the selected coworker and the
selected integration. The runtime changes pending work to running and returns
its recorded input and context. Receiving running work again reads the same
context without another state change. Caller grants do not authorize completion.

```rbel code=receive-invocation
(define-function get--executor-data (session invocation operation grants)
  (let (actor graph) (authorize--operation session operation grants)
    (when (indexed-reference? invocation (record/get (first graph) 'ref)
                              (entity-plan (get--graph-state graph)))
      (error 'invocation-unavailable))
    (let (ref version readers data)
         (read--record graph actor invocation (first (get--graph-state graph)))
      (if (and (identical? actor (record/get data 'executor_ref))
               (identical? (third (get--session-binding session))
                   (record/get data 'execution_integration_ref)))
          data
          (error 'wrong-invocation-executor)))))

(define-function receive--invocation (session invocation grants)
  (let data (get--executor-data session invocation 'execute--invocation grants)
    (if (record/get data 'final_outcome_ref) (error 'invocation-completed))
    (if (not (contains? '(pending running) (record/get data 'state))) (error 'invocation-unavailable))
    (let (actor graph) (resolve--session session)
      (let running (put 'state '(running) data)
        (if (identical? 'pending (record/get data 'state))
            (let (latest records requests . indexes) (get--graph-state graph)
              (let (ref version readers data) (read--record graph actor invocation latest)
                (commit--checkpoint graph (+ latest 1)
                  (list (list invocation (+ latest 1) readers running)) requests))))
        (prepend running (list 'invocation_ref invocation))))))
(export receive--invocation)
```

## Submit a result

A person or software executor submits a result with a submission ID. The
runtime checks the session's completion grant and exact execution binding,
then validates successful output. Invalid output records a non-final rejection
without completing the invocation. A corrected result uses a new submission ID.
An explicit failure uses status 500; successful completion uses 200.

Repeating the same submission recovers its receipt, including after completion.
Changing its contents conflicts. A new submission after final completion is
rejected. Reads and rejected executor identities create no new records.

```rbel code=submit-invocation-result
(define-function reject--action-result (graph actor invocation)
  (let (latest records requests . indexes) (get--graph-state graph)
    (let (ref version readers data) (read--record graph actor invocation latest)
      (let checkpoint (+ latest 1)
        (let outcome (create--ref graph 'outcome checkpoint)
          (commit--checkpoint graph checkpoint
            (list
              (list invocation checkpoint readers
                (append--ref data 'outcome_refs outcome))
              (list outcome checkpoint readers
                (list '(status_code 400) '(complete nil)
                      (list 'invocation_ref invocation)
                      (list 'checkpoint_ref checkpoint)
                      '(result ((reason invalid-action-result))))))
            requests)
          outcome)))))

(define-function submit--result (session invocation request grants)
  (let data (get--executor-data session invocation 'complete--invocation grants)
    (let (actor graph) (resolve--session session)
      (let key (create--request-key 'complete--invocation actor
                    (record/get request 'submission_id))
        (let input (list invocation request grants)
          (or (retry--request key input (third (get--graph-state graph)))
              (do
                (if (record/get data 'final_outcome_ref) (error 'invocation-completed))
                (if (not (identical? 'running (record/get data 'state))) (error 'invocation-not-running))
                (bel/with (status (or (record/get request 'status_code) 200)
                       result (record/get request 'result)
                       contract (get--action-contract graph (record/get data 'target_ref)
                                                      (record/get data 'action)))
                  (if (not (contains? '(200 500) status)) (error 'invalid-completion-status))
                  (let outcome
                       (if (and (= status 200)
                                (not (safe ((record/get contract 'output_valid)
                                             (record/get data 'input) result))))
                           (reject--action-result graph actor invocation)
                           (do (finish--action graph actor invocation status result)
                               (await--outcome session invocation)))
                    (let (latest records requests . indexes) (get--graph-state graph)
                      (let (ref version readers outcome-data)
                           (read--record graph actor outcome latest)
                        (let receipt (list (list 'invocation_ref invocation)
                                           (list 'outcome_ref outcome)
                                           (list 'complete (record/get outcome-data 'complete)))
                          (commit--checkpoint graph latest nil
                            (prepend requests (list key input receipt)))
                          receipt))))))))))))
(export submit--result)
```

## Run configured software explicitly

`cwr/run--invocation` is an executor convenience: receive work, call its software
handler, and submit the result through the same completion operation used by a
person. Handler failures and invalid generated results end with retained failure
outcomes. Running completed work again returns its outcome without calling the
handler. The shared [software adapter](adapters/software.rbel.md) executes
pack-supplied handlers through this lifecycle. [Follow one calendar request](#follow-one-calendar-request)
to see how the caller gets the result.

```rbel code=run-software-invocation
(define-function run--invocation (session invocation grants)
  (let existing (get--executor-data session invocation 'execute--invocation grants)
    (get--executor-data session invocation 'complete--invocation grants)
    (if (record/get existing 'final_outcome_ref)
        (record/get existing 'final_outcome_ref)
        (let context (receive--invocation session invocation grants)
          (let (actor graph) (resolve--session session)
            (let handler (record/get (record/get (first graph) 'action_handlers)
                           (list actor (record/get context 'execution_integration_ref)
                                       (record/get context 'action)))
              (if (not handler) (error 'software-handler-unavailable))
              (let returned (safe (list (handler session invocation (record/get context 'input))))
                (let receipt
                     (submit--result session invocation
                       (list (list 'submission_id (append "software-result-" (to-text (third invocation))))
                             (list 'status_code (if returned 200 500))
                             (list 'result (if returned (first returned) '((reason executor-failed)))))
                       grants)
                  (if (not (record/get receipt 'complete))
                      (submit--result session invocation
                        (list (list 'submission_id (append "software-failure-" (to-text (third invocation))))
                              '(status_code 500) '(result ((reason invalid-action-result)))) grants))
                  (await--outcome session invocation)))))))))
(export run--invocation)
```

### Roll a die during a response

The adventure's software game master uses the same action dispatcher for dice
work. Its parent response must still be pending and owned by the calling
session. The child roll retains that parent ref. Its outcome remains readable
by the response's audience so the player can follow the reply's evidence.

```rbel code=adventure-roll-action
(define-function request--roll (session target parent sides seed grants)
  (let (actor graph) (resolve--session session)
    (let (ref version readers response)
         (read--record graph actor parent (first (get--graph-state graph)))
      (if (not (and (identical? 'response (second ref))
                   (identical? 'pending (record/get response 'state))
                   (identical? actor (record/get response 'executor_ref))
                   (identical? (third (get--session-binding session))
                       (record/get response 'execution_integration_ref))))
          (error 'roll-unavailable)
          (let invocation
               (request--invocation session target 'roll--die
                 (list (list 'request_id (to-text (list parent target sides seed)))
                       (list 'parent_invocation_ref parent)
                       (list 'input (list (list 'sides sides) (list 'seed seed))))
                 grants)
            (let execution (run--invocation
                             (open--session graph target)
                             invocation
                             (record/get (record/get (first graph) 'execution_grants)
                               (list target (record/get (record/get (first graph) 'bindings) target))))
              (let outcome (await--outcome session invocation)
              (let (latest records requests . indexes) (get--graph-state graph)
                (let (ref version audience data) (read--record graph actor invocation latest)
                  (let (ref version audience result) (read--record graph actor outcome latest)
                    (if (not (= 200 (record/get result 'status_code))) (error 'roll-failed))
                    (commit--checkpoint graph (+ latest 1)
                      (list
                        (list invocation (+ latest 1) readers
                          (put 'source_message_ref
                            (list (record/get response 'source_message_ref)) data))
                        (list outcome (+ latest 1) readers result))
                      requests)
                    outcome))))))))))
(export request--roll)
```

## Assemble a graph from a pack

`cwr/create--graph` takes a pack, the graph’s owner, setup and installed
adapters. Setup supplies graph identity, parameter values, initial
grants, and optional resource-ref bindings. Pack resource templates refer to
parameters with `(cwr/parameter name field ...)`. Parameter markers may also
select coworkers and integration owners before validation. Values are checked
against the parameter schema before expansion. Resource templates refer to parameters and other resources with
`(cwr/resource slot)`. Expansion constructs fresh data for each graph. It keeps functions intact.
A function captures its lexical bindings, which may include the function
itself. Walking those bindings as template data would follow a cycle.

An integration declaration is `(ref coworker adapter mode)`. An installed
adapter is `(name mode handler)`. A `provider` handler accepts session,
invocation, action name, input, and action contract; it handles both responses
and coworker-defined actions. Legacy modes remain `session`, `response`, and
`action`. An action binding can supply a fourth value, its software handler.
The assembler binds that handler to the installed adapter, which receives
`(handler session invocation input)`. Three-value bindings use the installed
handler directly. Session integrations have no software handler. Readiness checks local
registration and callable shape, never execute a handler or contact a provider.
Pack inclusion combines in-memory declarations before parameter expansion and
validation. Grants use fixture allowlists, and refs use native symbols.

See the [Codex wiring walkthrough](../cwp/text-adventuring/live-roller-tool.rbel.md#wire-an-execution-adapter)
for an example of a pack and host registration assembled together.

```rbel code=assembly-values
(define-function assembly-record? (record)
  (and (list? record)
       (all? record (function (entry) (and (list? entry) (= 2 (length entry)))))
       (not (duplicates (map record first)))))

(define-function assembly-function? (value)
  (and (pair? value) (identical? 'lit (bel/car value)) (pair? (bel/cdr value)) (bel/mem (second value) '(clo prim))))

; Instructions can be many thousands of characters. Copy text as a string
; rather than recursively processing one list cell for every character.
(define-function copy--data (value)
  (if (or (bel/atom value) (assembly-function? value)) value
      (string? value) (append value nil)
      (bel/cons (copy--data (bel/car value)) (copy--data (bel/cdr value)))))

(define-function assembly-value? (schema value)
  (if (identical? schema 'text) (and value (string? value))
      (identical? schema 'integer) (integer? value)
      (identical? schema 'record) (assembly-record? value)
      (identical? schema 'symbol) (and value (symbol? value))
      (and (assembly-record? schema) (assembly-record? value)
           (= (length schema) (length value))
           (all? schema
                 (function ((field type))
                   (and (get field value)
                        (assembly-value? type (record/get value field))))))))

(define-function get--parameter-value (path parameters)
  (if (not path) (copy--data parameters)
      (if (get (first path) parameters)
          (get--parameter-value (rest path) (record/get parameters (first path)))
          (error 'unknown-assembly-parameter))))

(define-function expand--parameters (value parameters)
  (if (or (bel/atom value) (assembly-function? value) (string? value)) value
      (identical? (bel/car value) 'cwr/parameter)
        (if (and (list? value) (bel/cdr value))
            (get--parameter-value (bel/cdr value) parameters)
            (error 'unknown-assembly-parameter))
      (bel/cons (expand--parameters (bel/car value) parameters)
            (expand--parameters (bel/cdr value) parameters))))

(define-function expand--template (value parameters refs)
  (if (or (bel/atom value) (assembly-function? value)) value
      (identical? (bel/car value) 'cwr/parameter)
        (if (and (list? value) (bel/cdr value))
            (get--parameter-value (bel/cdr value) parameters)
            (error 'unknown-assembly-parameter))
      (identical? (bel/car value) 'cwr/resource)
        (if (and (list? value) (= 2 (length value)) (record/get refs (second value)))
            (record/get refs (second value))
            (error 'unknown-assembly-resource))
      (bel/cons (expand--template (bel/car value) parameters refs)
            (expand--template (bel/cdr value) parameters refs))))
(export assembly-record?)
(export expand--template)
```

### Check the authority supplied by the host

A pack can declare that a coworker needs permission to act. Loading
the pack grants nothing. The host supplies the grants during setup.

First, `assembly-valid?` checks the parameter values before substituting
them into the pack. Then `expanded-assembly-valid?` checks the resulting
coworkers, routes, actions and resources against the setup. Follow
`required_grants` to see why a grant with the right name can still fail.
It must belong to the requested coworker and cover every required
operation. For each route in `execution_grants`, the coworker needs
permission to execute and complete the invocation. Finally, every
action binding must have a corresponding entry.

```rbel code=validate-assembly
(define-function assembly-valid? (pack setup adapters)
  (and (assembly-value? (record/get pack 'parameters) (record/get setup 'parameters))
       (cwr/expanded-assembly-valid?
         (expand--parameters pack (record/get setup 'parameters)) setup adapters)))

(define-function expanded-assembly-valid? (pack setup adapters)
  (bel/with (actors (record/get pack 'coworkers)
         integrations (record/get pack 'integrations)
         defaults (record/get pack 'bindings)
         actions (record/get pack 'actions)
         resources (record/get pack 'resources)
         parameters (record/get setup 'parameters)
         grants (record/get setup 'grants))
    (and (assembly-record? pack) (assembly-record? setup)
         (record/get pack 'ref) (record/get setup 'ref) (record/get setup 'runtime_ref)
         (symbol? (record/get pack 'ref)) (symbol? (record/get setup 'ref))
         (symbol? (record/get setup 'runtime_ref))
         (list? (record/get pack 'capabilities))
         (all? (record/get pack 'capabilities) symbol?)
         (list? actors) actors (not (duplicates actors))
         (all? actors (function (actor) (and actor (symbol? actor))))
         (contains? actors (record/get setup 'owner_ref))
         (list? adapters) (not (duplicates (map adapters first)))
         (all? adapters
               (function (entry)
                 (and (list? entry) (contains? '(3 4) (length entry)) (first entry) (symbol? (first entry))
                      (if (= 4 (length entry))
                          (and (identical? (second entry) 'response) (assembly-function? (second (drop entry 2)))) t)
                      (contains? '(session response action provider) (second entry))
                      (if (identical? 'session (second entry)) (not (third entry))
                          (assembly-function? (third entry))))))
         (list? integrations) (not (duplicates (map integrations first)))
         (all? integrations
               (function (entry)
                 (and (list? entry) (= 4 (length entry)) (first entry) (symbol? (first entry))
                      (contains? actors (second entry))
                      (let adapter (get (third entry) adapters)
                        (and adapter (identical? (second adapter) (second (drop entry 2))))))))
         (assembly-record? defaults) (= (length actors) (length defaults))
         (all? defaults
               (function ((actor integration))
                 (and (contains? actors actor)
                      (or (not integration) (identical? actor (second (get integration integrations)))))))
         (assembly-record? actions)
         (all? actions
               (function ((key contract))
                 (and (list? key) (= 2 (length key))
                      (or (contains? actors (first key))
                          (get (first key) resources))
                      (symbol? (second key))
                      (assembly-record? contract)
                      (contains? (record/get pack 'capabilities) (record/get contract 'capability))
                      (assembly-function? (record/get contract 'input_valid))
                      (assembly-function? (record/get contract 'output_valid)))))
         (assembly-record? (record/get pack 'parameters))
         (assembly-value? (record/get pack 'parameters) parameters)
         (assembly-record? resources)
         (all? resources
               (function ((slot template))
                 (and slot (symbol? slot) (not (contains? actors slot))
                      (assembly-record? template)
                      (get 'data template)
                      (list? (record/get template 'readers))
                      (all? (record/get template 'readers) (function (actor) (contains? actors actor))))))
         (assembly-record? (record/get setup 'resource_refs))
         (all? (record/get setup 'resource_refs) (function ((slot ref)) (and (get slot resources) ref (not (contains? actors ref)))))
         (assembly-record? (record/get setup 'reviews))
         (all? (record/get setup 'reviews)
               (function ((key policy))
                 (bel/with (rule (record/get policy 'rule)
                        template (record/get resources (record/get policy 'slot)))
                   (and (record/get actions key)
                        (not (contains? '(reply_to--message respond_to--message) (second key)))
                        (contains? (record/get template 'readers) (record/get rule 'reviewer_ref))
                        (contains? '(1 2 3) (record/get rule 'minimum))))))
         (assembly-record? (record/get setup 'delegations))
         (all? (record/get setup 'delegations)
               (function ((name policy))
                 (and name (symbol? name) (assembly-record? policy)
                      (= 5 (length policy)) (get 'input policy)
                      (contains? actors (record/get policy 'issuer))
                      (contains? actors (record/get policy 'recipient))
                      (contains? actors (record/get policy 'target))
                      (record/get actions (list (record/get policy 'target) (record/get policy 'action))))))
         (list? grants) (not (duplicates (map grants first)))
         (all? grants
               (function (grant)
                 (and (list? grant) (= 3 (length grant)) (first grant)
                      (contains? actors (second grant)) (list? (third grant))
                      (all? (third grant) (function (operation) (contains? (record/get pack 'capabilities) operation))))))
         (all? (record/get pack 'required_grants)
               (function ((ref actor operations))
                 (let grant (get ref grants)
                   (and (identical? actor (second grant))
                        (all? operations (function (operation) (contains? (third grant) operation)))))))
         (list? (record/get pack 'action_bindings))
         (not (duplicates (record/get pack 'action_bindings)))
         (all? (record/get pack 'action_bindings)
               (function (entry)
                 (and (list? entry) (contains? '(3 4) (length entry))
                      (bel/with (actor (first entry) integration (second entry) action (third entry))
                        (let route (get integration integrations)
                          (and (identical? actor (second route))
                               (or (identical? 'action (second (drop route 2)))
                                   (and (identical? 'response (second (drop route 2)))
                                        (= 4 (length (get (third route) adapters)))))
                               (record/get actions (list actor action))
                               (if (= 4 (length entry))
                                   (assembly-function? (second (drop entry 2))) t)))))))
         (assembly-record? (record/get setup 'execution_grants))
         (all? (record/get setup 'execution_grants)
               (function ((key refs))
                 (let route (get (second key) integrations)
                   (and (identical? (first key) (second route)) (list? refs) refs
                        (all? refs (function (ref) (identical? (first key) (second (get ref grants)))))
                        (all? '(execute--invocation complete--invocation)
                              (function (operation)
                                (any? refs (function (ref) (contains? (third (get ref grants)) operation)))))))))
         (all? (record/get pack 'action_bindings)
               (function (entry)
                 (record/get (record/get setup 'execution_grants)
                            (list (first entry) (second entry))))))))
(export assembly-valid?)
(export expanded-assembly-valid?)
```

After validation, the assembler resolves every resource template and builds the
runtime's configuration. It returns checkpoint zero only after expansion and
reference checks succeed. All intermediate values are local; failed assembly
does not register sessions or publish a partially usable graph.

```rbel code=create-pack-graph
(define-function create--graph (pack owner setup adapters)
  (if (and (get 'owner_ref setup) (not (identical? owner (record/get setup 'owner_ref))))
      (error 'conflicting-graph-owner))
  (bel/with (pack (cwp/compose--pack pack) setup (record/with setup 'owner_ref owner))
    (if (not (safe (assembly-value? (record/get pack 'parameters)
                                      (record/get setup 'parameters))))
        (error 'invalid-graph-parameters))
    (cwr/assemble--graph
      (expand--parameters pack (record/get setup 'parameters)) setup adapters)))

(define-function get--graph-resource-ref (graph slot)
  (or (record/get (record/get (first graph) 'resource_refs) slot)
      (error 'unknown-graph-resource)))

(define-function assemble--graph (pack setup adapters)
  (if (not (safe (assembly-valid? pack setup adapters))) (error 'invalid-graph-configuration))
  (each review (record/get setup 'reviews)
    (let reviewer (record/get (record/get (second review) 'rule) 'reviewer_ref)
      (if (not (any? (record/get setup 'grants)
                    (function ((ref grantee operations))
                      (and (identical? grantee reviewer) (contains? operations 'read-resource)))))
          (error 'reviewer-cannot-read-proposal))))
  (bel/with (integrations (record/get pack 'integrations)
         refs (map (record/get pack 'resources)
                   (function ((slot template))
                     (list slot (or (record/get (record/get setup 'resource_refs) slot)
                                    (list (record/get setup 'ref) 'resource slot))))))
    (if (duplicates (map refs second)) (error 'duplicate-resource-ref))
    (let resources
         (map (record/get pack 'resources)
              (function ((slot template))
                (list (record/get refs slot)
                      (expand--template (record/get template 'data) (record/get setup 'parameters) refs)
                      (copy--data (record/get template 'readers)))))
      (set resources
        (append resources
          (map (record/get pack 'coworker_resources)
               (function ((ref coworker))
                 (list ref (copy--data coworker) (coworker-readers setup ref))))))
      (let configuration
           (list (list 'ref (record/get setup 'ref))
                 (list 'runtime_ref (record/get setup 'runtime_ref))
                 (list 'owner_ref (record/get setup 'owner_ref))
                 (list 'pack_ref (record/get pack 'ref))
                 (list 'assembly_inputs (list pack setup adapters))
                 (list 'resource_refs refs)
                 (list 'bindings (copy--data (record/get pack 'bindings)))
                 (list 'grants (copy--data (record/get setup 'grants)))
                 (list 'reviews (copy--data (record/get setup 'reviews)))
                 (list 'delegations (copy--data (record/get setup 'delegations)))
                 (list 'resources resources)
                 (list 'actions
                   (map (record/get pack 'actions)
                        (function ((key contract))
                          (list (list (or (record/get refs (first key)) (first key)) (second key)) contract))))
                 (list 'manual_integrations
                   (map (filter integrations (function (route) (identical? 'session (second (drop route 2))))) (function ((ref actor adapter mode)) (list actor ref))))
                 (list 'execution_grants (copy--data (record/get setup 'execution_grants)))
                 (list 'software_responses
                   (map (filter integrations (function (route) (contains? '(response provider) (second (drop route 2)))))
                        (function ((ref actor adapter mode))
                          (let handler (third (get adapter adapters))
                            (list (list actor ref)
                              (if (identical? mode 'provider)
                                  (function (session invocation source conversation)
                                    (handler session invocation 'respond_to--message
                                      (list (list 'source_message_ref source)
                                            (list 'conversation_ref conversation))
                                      cwp/respond-to-message-action))
                                  handler))))))
                 (list 'action_handlers
                   (append
                    (apply append (map integrations
                      (function ((ref actor adapter mode))
                      (if (identical? mode 'provider)
                        (map (filter (record/get pack 'actions) (function ((key contract)) (identical? actor (first key))))
                          (function ((key contract))
                          (let handler (third (get adapter adapters))
                            (list (list actor ref (second key))
                              (function (session invocation input)
                                (handler session invocation (second key) input contract))))))))))
                   (map (record/get pack 'action_bindings)
                        (function (entry)
                          (with (actor (first entry) integration (second entry) action (third entry)
                                  registration (get (third (get integration integrations)) adapters)
                                  adapter (if (identical? 'response (second registration))
                                              (second (drop registration 2)) (third registration)))
                            (list (list actor integration action)
                              (if (= 4 (length entry))
                                  (let handler (second (drop entry 2))
                                    (function (session invocation input)
                                      (adapter handler session invocation input)))
                                  adapter))))))))
        (initialize--graph configuration (record/get pack 'entity_schema))))))
(export create--graph)
(export get--graph-resource-ref)
(export assemble--graph)
```

### Follow one calendar request

Chief asks Dan’s calendar for half an hour next week. The request gives
Chief a reference to pending work. Dan’s calendar uses its own session to
run the handler and submit the openings. Chief follows the original
reference to read the result.

```rbel example=calendar-openings
(require "scenarios/office/pack.rbel.md")
=> nil
(with (graph (cwr/create--graph scenarios/office/pack 'randall
               scenarios/office/setup scenarios/office/adapters)
       chief (cwr/open--session graph 'chief)
       request (record/create 'request_id "dan" 'input scenarios/office/availability-query)
       work (cwr/request--invocation chief 'dan 'check--availability request '(check))
       before (record/get (cwr/read--resource chief work) 'state))
  (cwr/run--invocation (cwr/open--session graph 'dan) work '(dan-run))
  (let outcome (cwr/await--outcome chief work)
    (list before (record/get (cwr/read--resource chief work) 'state)
          (record/get (cwr/read--resource chief outcome) 'result))))
=> (pending completed (monday-9 tuesday-10))
```

The [office walkthrough](scenarios/office/graph-walkthrough.rbel.md#find-a-time-dan-and-alice-share)
links both calendar requests to the meeting and finds the shared opening.

## Extend an instance before play

An owner can add coworkers, integrations, actions, and grants after creating a
graph. Resource templates can be replaced to include the new coworkers in the
initial conversation and resource access. This setup operation requires the
owner's session and checkpoint zero; it cannot reset a running adventure.
Validation finishes before the existing graph changes, and existing session
handles continue to refer to that graph. No adapter runs during extension.

```rbel code=extend-pack-graph
(define-function extend--graph (session additions setup-additions adapters)
  (let (actor graph) (resolve--session session)
    (let additions (cwp/compile--coworkers additions)
    (if (not (identical? actor (record/get (first graph) 'owner_ref)))
        (error 'graph-owner-required))
    (if (or (first (third graph)) (rest (second graph)) (not (= 0 (first (get--graph-state graph)))))
        (error 'graph-already-started))
    (if (not (and (assembly-record? additions)
                 (assembly-record? setup-additions)
                 (all? additions
                       (function ((key value))
                         (contains? '(coworkers coworker_resources integrations bindings actions action_bindings
                                    capabilities required_grants resources) key)))
                 (all? setup-additions
                       (function ((key value))
                         (contains? '(grants execution_grants) key)))))
        (error 'invalid-graph-extension))
    (with ((pack setup installed) (record/get (first graph) 'assembly_inputs)
            extended pack
            extended-setup setup)
      (map additions (function ((key value))
             (set extended
               (put key
                 (list (if (identical? key 'resources)
                           (append value
                             (filter (record/get extended key)
                                  (function ((slot template)) (not (get slot value)))))
                           (append (record/get extended key) value))) extended))))
      (map setup-additions
           (function ((key value))
             (set extended-setup
               (put key (list (append (record/get extended-setup key) value)) extended-setup))))
      (let candidate (create--graph extended actor extended-setup (append installed adapters))
        (bel/xar graph (first candidate))
        (bel/xar (rest graph) (second candidate))
        graph)))))
(export extend--graph)
```

## Grade by replying

A host passes the checkpoint of the item being answered. A signed score
(or zero) may stand alone or precede a comma and an explanation. Leave
ordinary replies in the conversation without adding a grade.

```rbel code=grade-reply
(define-function grade--reply (session subject checkpoint text (optional rubric))
  (if (and text (string? text))
    (with (width (if (= (first text) (first "0")) 1 2)
            token (take text width)
            score (record/get '(("+3" 3) ("+2" 2) ("+1" 1) ("0" 0)
                                ("-1" -1) ("-2" -2) ("-3" -3)
                                ("−1" -1) ("−2" -2) ("−3" -3)) token)
            rest (drop text width))
      (if (and score (or (not rest) (= (take rest 2) ", ")))
        (grade--resource session subject score (drop rest 2) rubric checkpoint)))))
(export grade--reply)
```

## Duplicate a coworker on a running graph

Any member can duplicate a coworker and immediately edit the copy. Any
member can edit the instructions, model and default integration of any
coworker, including the original. Each version records who made the change.
Edits preserve grants, review rules and conversation membership. An action
in the roster describes a capability. It grants no access to conversations.

### Discover the roster

Return just the identity and action names. Instructions, handlers and
private configuration stay in the runtime.

```rbel code=roster
(define-function list--coworkers (session)
  (let (actor graph) (resolve--session session)
    (let pack (first (record/get (first graph) 'assembly_inputs))
      (map (record/get pack 'coworkers)
        (function (name)
          (list name (map (filter (record/get pack 'actions)
                            (function ((key contract)) (identical? name (first key))))
                          (function ((key contract)) (second key)))))))))
(export list--coworkers)
```

### Save a complete coworker

A copy starts with all of the current routes, including their settings and
tool selections. The log stores data. Executable validators and handlers
stay installed on the host. Hosts with custom actions register the contract
and optional handler under the action name in setup's `action_code`. Refuse
a copy if those exact functions cannot be recovered.

```rbel code=coworker-data
(define-function current-worker (config name)
  (let pack (first (record/get config 'assembly_inputs))
    (or (record/get (record/get pack 'coworker_resources) name) (error 'unknown-coworker))))

; The adapter asks for the settings of the route actually executing the
; invocation. This includes non-default routes and existing bound sessions.
(define-function session-settings (session)
  (let (actor graph route) (get--session-binding session)
    (let worker (current-worker (first graph) actor)
      (record/create 'integration route
        'instructions (record/get (record/get worker 'integration_instructions) route)
        'preferences (record/get (record/get worker 'integration_preferences) route)))))
(export session-settings)

; Keep the new actor's execution rights, tool capabilities and required
; reviews independent. Conversation readers and pending work are unchanged.
(define-function copy-policy (configuration setup original name)
  (with (source (record/get original 'ref)
         grants (record/get setup 'grants)
         routes (record/get original 'integrations)
         allowed (function (op)
                   (any? grants (function ((_ actor ops))
                     (and (identical? source actor) (contains? ops op)))))
         operations (filter '(execute--invocation complete--invocation read-resource
                               reply_to--message publish-progress) allowed)
         grant (list 'worker name)
         executions nil
         reviews nil)
    (each selection (record/get original 'native_tools)
      (with (tool (second selection)
             contract (record/get (record/get configuration 'actions)
                        (list (record/get tool 'target) (record/get tool 'action)))
             op (record/get contract 'capability))
        (when (and op (allowed op) (not (contains? operations op)))
          (bel/push op operations))))
    (each pair (record/get setup 'reviews)
      (let ((actor action) policy) pair
        (when (identical? actor source)
          (bel/push (list (list name action) policy) reviews))))
    (each entry routes
      (let route (first entry)
        (when (or (record/get (record/get setup 'execution_grants) (list source route))
                  (and (identical? route (record/get original 'default_integration))
                       (all? '(execute--invocation complete--invocation) allowed)))
          (bel/push (list (list name (cwp/copy-route name route)) (list grant)) executions))))
    (record/create 'grants (when operations (list (list grant name operations)))
                   'execution_grants executions 'reviews reviews)))

(define-function install-definition (configuration data)
  (with ((pack setup adapters) (record/get configuration 'assembly_inputs)
         saved (load-definition setup (record/get data 'definition))
         name (record/get saved 'ref)
         fresh (record/get data 'new)
         ; Restore newly installed host bindings for pre-upgrade edits only.
         ; Historical resource reads still return the exact saved declaration.
         upgrade (record/get (record/get setup 'upgrade_coworkers) name)
         worker (if (and upgrade (not fresh)) (upgrade saved) saved)
         additions (cwp/compile--coworkers (record/create 'coworkers (list worker))))
    (when fresh
      (when (contains? (record/get pack 'coworkers) name) (error 'duplicate-coworker))
      (set setup (record/with setup 'copies (bel/cons name (record/get setup 'copies))))
      (each pair (record/get data 'policy)
        (let (key values) pair
          (set setup (record/with setup key (append (record/get setup key) values))))))
    (each pair additions
      (let (key values) pair
        (unless (or (identical? key 'capabilities) (and (not fresh) (identical? key 'coworkers)))
          (let old (record/get pack key)
            (unless fresh
              (set old (filter old (function (entry)
                (not (identical? name
                  (if (identical? key 'integrations) (second entry)
                      (identical? key 'actions) (first (first entry))
                      (first entry))))))))
            (set pack (record/with pack key (append old values)))))))
    (first (assemble--graph pack setup adapters))))
```

### Duplicate, then edit

The default selects the integration to edit. A single edit can switch that
default and set its instructions and model together. A retry returns the
original receipt without taking another copy or overwriting a newer edit.

```rbel code=edit-coworker
(define-function edit-definition (worker changes)
  (unless (and changes (record? changes)
               (all? changes (function ((field value))
                 (if (identical? field 'default_integration) (and value (symbol? value))
                     (and (contains? '(model instructions) field) value (string? value))))))
    (error 'invalid-edit))
  (with (route (or (record/get changes 'default_integration) (record/get worker 'default_integration))
         model (record/get changes 'model)
         instructions (record/get changes 'instructions)
         preferences (record/get worker 'integration_preferences))
    (let integration (get route (record/get worker 'integrations))
      (unless integration (error 'unknown-integration))
      (when (and (identical? 'action (third integration))
                 (get 'respond_to--message (record/get worker 'actions)))
        (error 'invalid-edit)))
    (when instructions
      (set worker (record/with worker 'integration_instructions
                    (record/with (record/get worker 'integration_instructions) route instructions))))
    (when model
      (set worker (record/with worker 'integration_preferences
                    (record/with preferences route
                      (record/with (record/get preferences route) 'model model)))))
    (record/with worker 'default_integration route)))

(define-function save-coworker (session name source changes request-id)
  (let (actor graph) (resolve--session session)
    (unless (and name (symbol? name)) (error 'invalid-coworker))
    (with (state (get--graph-state graph)
           requests (third state)
           operation (if source 'duplicate--coworker 'edit--coworker)
           key (when request-id (create--request-key operation actor request-id))
           input (list name source changes))
      (or (and key (retry--request key input requests))
          (with (configuration (first graph)
                 setup (second (record/get configuration 'assembly_inputs))
                 original (current-worker configuration (or source name))
                 existing (unless source (find (second state) (function (row) (identical? name (first row)))))
                 creator (if source actor (when existing (record/get (first (drop existing 3)) 'created_by)))
                 next (+ 1 (first state)))
            (when (and source (contains? (record/get setup 'reserved_coworker_refs) name))
              (error 'reserved-coworker))
            (with (worker (if source (cwp/duplicate--declaration original name)
                              (edit-definition original changes))
                   data (record/create 'kind 'coworker-version 'created_by creator 'changed_by actor
                          'new (when source t) 'definition (save-definition setup worker)
                          'policy (when source (copy-policy configuration setup original name)))
                   updated (install-definition configuration data)
                   row (list name next (coworker-readers configuration name) data))
              (commit--checkpoint graph next (list row)
                (if key (prepend requests (list key input name)) requests) nil updated)
              name))))))

(define-function duplicate--coworker (session name source (optional request-id nil))
  (unless (and source (symbol? source)) (error 'unknown-coworker))
  (save-coworker session name source nil request-id))
(export duplicate--coworker)

(define-function edit--coworker (session name changes (optional request-id nil))
  (save-coworker session name nil changes request-id))
(export edit--coworker)

; The graph stores the newest records first. Push each saved definition
; onto the front so we install a coworker before applying its later edits.
(define-function restore--coworkers (graph)
  (with (configuration (first graph)
         rows (second (get--graph-state graph))
         definitions nil)
    (while rows
      (let (ref version readers data . metadata) (bel/pop rows)
        (when (and (> version 0) (symbol? ref)
                   (identical? (record/get data 'kind) 'coworker-version))
          (bel/push data definitions))))
    (each data definitions
      (set configuration (install-definition configuration data)))
    (bel/xar graph configuration)
    graph))
(export restore--coworkers)
```
