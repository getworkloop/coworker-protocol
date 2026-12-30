# Read conversations and messages at one checkpoint

Open a read view for a session, use it for multiple lookups and discard it
after the query. A new commit requires a fresh view. The indexes are private
to this reader and can be rebuilt from [CWR records](runtime.rbel.md).
The [examples](test-entity-index.rbel.md) use actual message sends.

```rbel code
(namespace cwr)
(require "~cwr")
(require "~@/areas/cwp/discussion.rbel.md")
```

## Find a local key

Each declared kind has a decimal prefix tree. A node has a value slot
and a list of at most ten children. Only the builder creates children.
A lookup follows the digits of the ordinal without walking earlier
versions or comparing message bodies.

```rbel code
(define-function index-node (root ordinal create)
  (let digits (to-text ordinal)
    (while (and root digits)
      (with (digit (first digits) child (get digit (second root)))
        (when (and create (not child))
          (set child (list digit (list nil nil)))
          (bel/xar (rest root) (prepend (second root) child)))
        (set root (and child (second child)) digits (rest digits))))
    root))

(define-function index-key? (space ref)
  (and (list? ref) (= 3 (length ref)) (= space (first ref))
       (symbol? (second ref)) (integer? (third ref)) (>= (third ref) 0)))

(define-function lookup-slot (roots space ref create)
  (when (index-key? space ref)
    (let root (record/get roots (second ref))
      (when root (index-node root (third ref) create)))))
```

## Select a version before checking access

Rows arrive newest first. Mark an unreadable head as occupied so that an
older, readable version cannot reappear. A visible slot holds the selected
row and two private adjacency slots. Only the declared kinds participate.

```rbel code
(define-function visible-entry (slot)
  (when (and slot (pair? (first slot))) (first slot)))

(define-function index-heads (roots space actor checkpoint rows)
  (let entries nil
    (while rows
      (with (row (first rows) slot (lookup-slot roots space (first row) t))
        (when (and slot (not (first slot)) (<= (second row) checkpoint))
          (if (contains? (third row) actor)
              (let entry (list row nil nil)
                (bel/xar slot entry)
                (set entries (prepend entries entry)))
              (bel/xar slot 'denied))))
      (set rows (rest rows)))
    entries))
```

## Derive both directions

Join only the selected endpoints. Skip dangling, inconsistent, foreign and
invisible links. The inverse slot also prevents a duplicate assertion
from changing the order of the first occurrence.

```rbel code
(define-function index-links (roots space edge entries)
  (with (source (first (record/get edge 'from))
         target (first (record/get edge 'to))
         forward (record/get edge 'ordered-many)
         inverse (record/get edge 'inverse-one))
    (while entries
      (with (entry (first entries) row (first entry) ref (first row))
        (when (identical? source (second ref))
          (let keys (record/get (third (rest row)) forward)
            (let linked nil
              (while keys
                (with (key (first keys)
                       hit (visible-entry (lookup-slot roots space key nil)))
                  (when (and hit (identical? target (second key)) (not (third hit))
                             (= ref (record/get (third (rest (first hit))) inverse)))
                    (bel/xar (rest (rest hit)) ref)
                    (set linked (prepend linked key))))
                (set keys (rest keys)))
              (bel/xar (rest entry) (reverse linked))))))
      (set entries (rest entries)))))
```

## Open a session view

Call the returned function with `read`, `outgoing` or `incoming` and a
resource key. A missing or denied key yields nil. Reads return only
declared scalar fields. Links are addressed separately. This is an
internal API for trusted RBel callers, not a serializable client handle.

```rbel code
(define-function open--discussion-index (session grants)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         config (first graph) space (record/get config 'ref)
         state (cwr/get--graph-state graph) checkpoint (first state)
         types (cwp/discussion-types) edge (cwp/contains-messages)
         roots (map types (function ((kind definition)) (list kind (list nil nil)))))
    (each endpoint (list (record/get edge 'from) (record/get edge 'to))
      (unless (= endpoint (record/get (record/get types (first endpoint)) 'pin))
        (error 'unknown-entity-type)))
    (index-links roots space edge (index-heads roots space actor checkpoint (second state)))
    (function (operation ref)
      (unless (and (identical? state (cwr/get--graph-state graph)) (identical? config (first graph)))
        (error 'stale-entity-index))
      (let entry (visible-entry (lookup-slot roots space ref nil))
        (when entry
          (let (row outgoing incoming) entry
            (if (identical? operation 'outgoing) outgoing
                (identical? operation 'incoming) incoming
                (identical? operation 'read)
                (let definition (record/get types (second ref))
                  (record/create 'checkpoint_ref checkpoint 'version_ref (second row)
                    'type (record/get definition 'pin)
                    'data (cwp/project--entity-fields definition (third (rest row)))))
                (error 'unknown-index-operation))))))))
(export open--discussion-index)
```
