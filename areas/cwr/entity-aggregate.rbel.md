# Commit-time authorized counts

The graph opts in at schema installation with
`CWR_AUTHORIZED_AGGREGATES=1`. Each rule names a pinned owner, an exact
public direction and a local boolean predicate. Reject a child definition
that can traverse another relationship. Older child pins invalidate the
fast path for that collection. Ordinary evaluation handles those rows.

The only session-dependent input to the current row and column policies
after operation authorization is the bound actor. Evaluate each owner
reader independently under the assumption that the actor is bound.
Check the actual binding on every lookup. Grants, integrations and
session handles never confer a cached authorization decision.

```rbel code
(namespace cwr)
(require "~@/areas/cwr/entity-expressions.rbel.md")

(define-function compile--aggregates (plan)
  (let rules nil
    (each (kind definition) (first plan)
      (each (name spec) (record/get definition 'derived)
        (let form (record/get spec 'value)
          (when (and (pair? form) (cwr/plan--count form))
            (with ((op field predicate) (second form)
                   link (record/get (record/get (third plan) kind) field)
                   child (when link (cwp/pinned-definition (cwr/compiled--schema plan)
                                      (record/get link 'to))))
              (when (and child (not (cwr/protected? definition)) (record/get link 'inverse-one)
                         (= (record/get link 'from) (cwp/revision-ref definition))
                         (not (any? (cwp/derived-order (cwp/entity-columns child)
                                       (record/get child 'derived))
                                (function (item) (any? (third item) pair?)))))
                (let rule (list link (second form) child)
                  (unless (contains? rules rule) (bel/push rule rules)))))))))
    rules))
(export compile--aggregates)

(define-function aggregate-path (link form owner actor)
  (list 'aggregate (record/get link 'from) form owner actor 'bound))

(define-function aggregate-tree (state kind)
  (record/get (third (drop state 2)) kind))

(define-function aggregate-owner (state ref)
  (when (any? (cwr/aggregate-rules (cwr/entity-plan state))
          (function (rule) (= (second ref) (record/get (first rule) 'source))))
    (cwr/find--entry (aggregate-tree state (second ref)) (list 'aggregate-owner ref))))
(export aggregate-owner)

; An outer pair distinguishes a proven omission from a miss. Track
; the exact immutable value, including omissions, in live projections.
(define-function lookup--aggregate (graph actor ref at dependencies form)
  (with (state (cwr/get--graph-state graph) plan (cwr/entity-plan state)
         kind (second ref))
    (when (and (= at (first state)) (cwr/aggregate-rules plan)
               (record/get (record/get (first graph) 'bindings) actor))
      (let link (record/get (record/get (third plan) kind) (second form))
        (when link
          (with (path (aggregate-path link form ref actor)
                 value (cwr/find--entry (aggregate-tree state kind) path))
            (when (and value (= (third value) 0))
              (cwr/track--dependency dependencies (list 'aggregate kind path value))
              (list (when (= 0 (second value)) (list (first value)))))))))))
(export lookup--aggregate)

; A triple counts true predicates, unavailable inputs and unsupported
; pins. A missing row or a disagreeing backlink is unavailable. Its
; future repair necessarily writes the owner or the child's inverse.
(define-function aggregate-bit (rule owner actor bound entry)
  (with ((link form definition) rule row (first entry))
    (if (or (not row) (not (= owner (record/get (third entry) (record/get link 'inverse-one)))))
        'hidden
        (not (= (cwr/row-pin row) (record/get link 'to))) 'unsupported
        (not (cwr/row-visible? actor row definition link bound)) 'hidden
        (let data (third (rest row))
          (or (cwr/contribution bound actor (second row) nil nil (third form)
                 (list (first row) definition data data)) 'hidden)))))
(export aggregate-bit)

(define-function adjust-total (total bit delta)
  (let (yes hidden unknown) total
    (if (= bit 'hidden) (list yes (+ hidden delta) unknown)
        (= bit 'unsupported) (list yes hidden (+ unknown delta))
        (= bit 1) (list (+ yes delta) hidden unknown)
        total)))

(define-function bound-reader (actor)
  (list (record/create 'bindings (list (list actor t)))))

(define-function store--owner (tree owner entry)
  ; Only unprotected owners qualify. Scalar projection never consumes
  ; the ordered member lists, even when their stored form is append-link.
  (with (row (first entry)
         data (filter (third (rest row))
                (function (pair) (not (get (first pair) (second entry))))))
    (cwr/with-entry tree (list 'aggregate-owner owner)
      (list (append (take row 3) (list data) (drop row 4))))))

; Local predicate and policy evaluation reads only the row audience,
; original data, inverse and definition pin. Equal inputs in an adjacent
; run share the computation for each actor separately. Count every member,
; including absent rows. This cache never escapes one owner rebuild.
(define-function add--run (totals rule owner saved n)
  (each item totals
    (let bit (aggregate-bit rule owner (first item) (second item) saved)
      (bel/xar (rest (rest item)) (adjust-total (third item) bit n)))))

(define-function sum--members (trees rule owner members totals)
  (with (target (record/get (first rule) 'target) prior nil n 0)
    ; Mapping a closure over a high-fanout tree retains a continuation
    ; per member. Consume the spine directly as in the scan evaluator.
    (while members
      (with (child (bel/pop members)
             saved (cwr/find--entry (record/get trees target) (cwr/key-path (third child))))
        (when (and (> n 0)
                   (or (not (= (drop (first prior) 2) (drop (first saved) 2)))
                       (not (= (third prior) (third saved)))))
          (add--run totals rule owner prior n)
          (set n 0))
        (set prior saved n (+ n 1))))
    (when (> n 0) (add--run totals rule owner prior n))))

; A full replacement or changed reader set rechecks the owner. A
; length discrepancy declines the plan to preserve bag semantics.
; An unchanged list or single append can reuse the old totals. Add
; the appended child's *previous* contribution first, then process
; every child replacement in the transaction exactly once.
(define-function refresh--owner (previous trees rule owner)
  (with ((link form definition) rule kind (second owner) tree (record/get trees kind)
         path (cwr/key-path (third owner)) entry (cwr/find--entry tree path)
         old (cwr/find--entry (record/get previous kind) path)
         row (first entry) field (second form) links (record/get (second entry) field)
         members (first links) prior (first (record/get (second old) field))
         eligible (and (= (cwr/row-pin row) (record/get link 'from))
                       (= (length members) (length (third links))))
         readers (unique (third row)) totals nil
         reuse (and eligible old (= readers (unique (third (first old))))
                    (or (= prior members) (and members (= prior (rest members))))))
    (when (= (cwr/row-pin row) (record/get link 'from))
      (set tree (store--owner tree owner entry)))
    (each actor (unique (third (first old)))
      (unless (contains? readers actor)
        (set tree (cwr/with-entry tree (aggregate-path link form owner actor) nil))))
    (each actor readers
      (let saved (and reuse (cwr/find--entry tree (aggregate-path link form owner actor)))
        (unless saved (set reuse nil))
        (bel/push (list actor (bound-reader actor) saved) totals)))
    (when eligible
      (if reuse
          (when (> (length members) (length prior))
            (sum--members previous rule owner (take members 1) totals))
          (do (each item totals (bel/xar (rest (rest item)) '(0 0 0)))
              (sum--members trees rule owner members totals))))
    (each (actor bound total) totals
      (set tree (cwr/with-entry tree (aggregate-path link form owner actor)
                   (when eligible total))))
    (list (record/with trees kind tree) reuse)))
```

## Publish replacements with the entity root

Diff the two endpoint versions once per changed identity. Both the
former and new parent can be affected. A child outside the owner's
membership contributes nothing. A missing or mismatched inverse already
contributes one hidden input, regardless of any other row changes.

```rbel code
(define-function replace--bit (trees rule owner child old new)
  (with ((link form definition) rule kind (second owner) tree (record/get trees kind)
         parent (cwr/find--entry tree (cwr/key-path (third owner)))
         members (second (record/get (second parent) (second form))))
    (when (and parent (cwr/find--entry members (cwr/key-path (third child))))
      (each actor (unique (third (first parent)))
        (with (path (aggregate-path link form owner actor) total (cwr/find--entry tree path))
          (when total
            (with (bound (bound-reader actor)
                   before (aggregate-bit rule owner actor bound old)
                   after (aggregate-bit rule owner actor bound new))
              (unless (= before after)
                (set tree (cwr/with-entry tree path
                            (adjust-total (adjust-total total before -1) after 1)))))))))
    (record/with trees kind tree)))

(define-function update--aggregates (space plan previous trees changes)
  (each rule (cwr/aggregate-rules plan)
    (with ((link form definition) rule source (record/get link 'source)
           target (record/get link 'target) inverse (record/get link 'inverse-one)
           owners nil children nil seen nil rebuilt nil)
      (let pending changes
        (while pending
          (let ref (first (bel/pop pending))
            (when (cwr/indexed-reference? ref space plan)
              (if (= source (second ref))
                  (unless (contains? owners ref) (bel/push ref owners)))
              (when (and previous (= target (second ref)))
                (let path (cwr/key-path (third ref))
                  (unless (cwr/find--entry seen path)
                    (set seen (cwr/with-entry seen path t))
                    (bel/push ref children))))))))
      (each owner owners
        (let (next reused) (refresh--owner previous trees rule owner)
          (set trees next)
          (unless reused (bel/push owner rebuilt))))
      (while children
        (with (child (bel/pop children) path (cwr/key-path (third child))
               old (cwr/find--entry (record/get previous target) path)
               new (cwr/find--entry (record/get trees target) path))
          (each owner (unique (list (record/get (third old) inverse) (record/get (third new) inverse)))
            (when (and (cwr/indexed-reference? owner space plan) (= (second owner) source)
                       (not (contains? rebuilt owner)))
              (set trees (replace--bit trees rule owner child old new))))))))
  trees)
(export update--aggregates)
```
