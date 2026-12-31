# Compile component demand

[Static discovery](discovery.rbel.md) returns possible field accesses
with their activation conditions. Lower them to pinned CWR plans.
No input records, mount snapshots or graph handles enter compilation.

A collection binding names a published relationship and can restrict
membership with a visible equality test. A second equality test on the
owner gates the entire branch. Neither test supplies the row selection.
The host controls windows by logical field name.

```rbel code
(namespace i2)
(require "views.rbel.md")
(require "~@/areas/cwr/demand.rbel.md")
(require "discovery.rbel.md")

(define-function demand-keys (accesses alias definition)
  (let keys (unique (map (filter accesses (function ((owner key path)) (= owner alias))) second))
    (each key keys
      (unless (or (get key (cwp/entity-columns definition))
                  (get key (record/get definition 'derived))
                  (contains? '(available pending) key))
        (error (list 'unknown-component-field alias key))))
    (filter keys (function (key) (!= key 'pending)))))

(define-function validate-predicate (definition alias predicate)
  (when predicate
    (unless (and (list? predicate) (= 2 (length predicate))
                 (or (get (first predicate) (cwp/entity-columns definition))
                     (get (first predicate) (record/get definition 'derived))))
      (error (list 'invalid-component-predicate alias predicate)))))

```

## Check the type at each use

The declaration describes the input. Only body reads contribute columns.
Resolve each logical collection through the published relationship and
compare the resulting revision with the type named by the component.
The participant label comes from the authorized local link. It never
loads a profile.

```rbel code
(define-function collection-link (schema pin name)
  (let links (filter (record/get schema 'relationships)
               (function (link) (and (= pin (record/get link 'from))
                                     (= name (record/get link 'ordered-many)))))
    (when (= 1 (length links)) (first links))))

(define-function check-inputs (schema scope pin collections)
  (define-function target (alias)
    (if alias
        (record/get (collection-link schema pin (first (record/get collections alias))) 'to)
        pin))
  (define-function resolve (name)
    (record/get (cwp/resolve--entity-name schema scope name) 'definition_ref))
  (function (type value)
    (with (kind (first value) alias (second value)
           container (when (pair? type) (first type))
           name (if container (second type) type))
      (if (= type 'participant)
          (with (definition (cwp/pinned-definition schema (target alias))
                 column (record/get (cwp/entity-columns definition) (third value))
                 ref (if (cwp/optional-field? column) (second column) column))
            (unless (and (pair? ref) (= 'ref (first ref))
                         (record/get (cwp/pinned-definition schema (second ref)) 'participant))
              (error (list 'invalid-participant-label alias (third value)))))
          (and (symbol? name) (starts-with? (symbol-to-text name) "~"))
          (if (= container 'component)
              (unless (= kind 'lambda) (error 'expected-row-component))
              (unless (and (= kind (if (= container 'many) 'many 'entity))
                           (= (resolve name) (target alias)))
                (error (list 'component-type-mismatch name))))))))

(define-function compile-layout (schema scope entity collections component mode)
  (with (pin (record/get (cwp/resolve--entity-name schema scope entity) 'definition_ref)
         owner (cwp/pinned-definition schema pin)
         accesses (i2/discover collections component mode
                    (check-inputs schema scope pin collections))
         branches nil gates nil)
    (when (duplicates (map collections first)) (error 'duplicate-component-collection))
    ; A detail lease is gated as a whole by navigation. Other root
    ; projections cannot be switched by a local expansion in this ABI.
    (each (source key path) accesses
      (when (and (not source) (not (get key collections)))
        (each test path
          (when (and (or (= 'expanded (first test))
                         (and (= 'otherwise (first test)) (= 'expanded (first (second test)))))
                     (not (and (= mode 'detail) (= test '(expanded detail)))))
            (error (list 'unsupported-disclosure-field key))))))
    (each (alias (name predicate guard)) collections
      (let paths (unique (map (filter accesses
                    (function ((source key path)) (and (not source) (= key alias)))) third))
        (when paths
          (unless (= 1 (length paths)) (error (list 'ambiguous-collection-gates alias)))
          (each test (first paths)
            (if (= 'expanded (first test))
                (bel/push (list alias (second test)) gates)
                (= 'guard (first test))
                (if (and guard (!= guard (second test))) (error (list 'conflicting-owner-guards alias))
                    (set guard (second test)))
                (error (list 'unsupported-collection-condition alias test))))
          (with (link (collection-link schema pin name)
                 child (cwp/pinned-definition schema (record/get link 'to))
                 fields (demand-keys accesses alias child))
            (unless (and link child fields)
              (error (list 'invalid-component-collection alias)))
            (validate-predicate owner alias guard)
            (validate-predicate child alias predicate)
            (bel/push (list alias (cwp/revision-ref link) fields predicate guard) branches)))))
    (list (list pin (demand-keys (filter accesses
                       (function ((alias key path)) (or alias (not (get key collections))))) nil owner)
                (reverse branches))
          gates)))

(define-function compile--demand (schema scope entity collections component (optional mode))
  (let layout (compile-layout schema scope entity collections component mode)
    (when (second layout) (error 'expected-disclosure-layout))
    (first layout)))
(export compile--demand)
```

## Compile disclosure gates

Retain independent expansion keys alongside the possible plan.
The host schedules branches only after dispatch and deferral.

```rbel code
(define-function compile--disclosures (schema scope entity collections component)
  (compile-layout schema scope entity collections component 'mounted))
(export compile--disclosures)

(define-function active--windows (layout mounts window deferred)
  (map (filter (third (first layout))
         (function (branch)
           (and (not (contains? deferred (first branch)))
                (all? (second layout)
                  (function ((alias key))
                    (or (!= alias (first branch))
                        (record/get (record/get mounts key) 'expanded)))))))
       (function (branch) (list (first branch) window))))
(export active--windows)

; Return a continuation for deferred branches. The host can paint
; immediately and schedule that function on a subsequent turn.
(define-function mount--demand (group layout receive)
  (with (epoch 0 lease nil
         activate (function (windows)
                    (if (or windows (second (first layout)))
                        (do (unless lease (set lease (group receive)))
                            (lease windows))
                        (do (when lease (lease 'release) (set lease nil))
                            (receive 'ok nil nil)))))
    (function (mounts (optional window) (optional deferred))
      (if (contains? '(revision revisions) mounts) (when lease (lease mounts))
          (do (set epoch (+ epoch 1))
              (if (= mounts 'release)
                  (when lease (lease 'release) (set lease nil))
                  (let token epoch
                    (activate (active--windows layout mounts window deferred))
                    (when deferred
                      (function ()
                        (when (= epoch token)
                          (set epoch (+ epoch 1))
                          (activate (active--windows layout mounts window nil))))))))))))
(export mount--demand)
```

## Reconcile a mapped disclosure

Analyze a symbolic mapped owner. The host reconciles actual keys
before drawing and retains the lease on moves.

```rbel code
(define-function compile--mapped (schema scope entity collections component)
  (with ((plan gates) (compile-layout schema scope entity collections component 'mapped))
    (unless (all? gates (function ((alias key)) (= key 'each)))
      (error 'unsupported-mapped-gate))
    (list plan (map gates first))))
(export compile--mapped)

(define-function mapped--demand (scope layout)
  (with ((plan conditional) layout live nil
         attach
         (function (key)
           (with (id (drop (symbol-to-text (third key)) 6)
                  latest nil
                  lease (scope plan id (function (status at value) (set latest value))))
             (list key lease (function ()
               (let revision (lease 'revision)
                 (when revision (record/with latest 'revision_ref revision))))))))
    (function (keys (optional instances) (optional window))
      (if (= keys 'read)
          (filter (map live (function ((key lease read)) (read))) (function (row) row))
          (do
            (when (duplicates keys) (error 'ambiguous-component-key))
            (each (key lease read) live
              (unless (contains? keys key) (lease 'release)))
            (let old live
              (set live nil)
              (try reason
                (each key keys
                  (with (slot (or (get key old) (attach key))
                         expanded (record/get (record/get instances key) 'expanded))
                    (bel/push slot live)
                    ((second slot)
                      (map (filter (third plan)
                             (function (branch)
                               (or expanded (not (contains? conditional (first branch))))))
                           (function (branch) (list (first branch) window))))))
                (do (each (key lease read) (append old live) (lease 'release))
                    (set live nil)
                    (error reason))
                (set live (reverse live))))
            nil)))))
(export mapped--demand)
```

## Navigation

Keep one runtime outside the history. Pass the destination history
and the ordered instance keys after each transition. A mapped route
always needs its labels. A single disclosure needs its row only while
open. Returning to an entry reacquires the grant before any delivery.
Discard the active handles before attempting a new activation.

```rbel code
(require "~@/areas/cwp/navigation.rbel.md")

(define-function navigation--demand (scope routes)
  (with (current nil many nil single nil value nil
         release (function ()
                   (when many (many nil))
                   (when single (single 'release))
                   (set many nil single nil value nil current nil)))
    (function (history (optional keys) (optional window))
      (if (not history) (release)
          (try reason
            (with (entry (navigation/entry history) instances (navigation/instances history)
                   (kind plan id) (record/get routes (navigation/route history)))
              (unless (= current entry) (release) (set current entry))
              (if (= kind 'mapped)
                  (do (unless many (set many (mapped--demand scope plan)))
                      (many keys instances window))
                  (= kind 'single)
                  (if (not (record/get (second (first instances)) 'expanded))
                      (release)
                      (do (unless single
                            (set single (scope plan id (function (status at row) (set value row)))))
                          (single nil)))
                  (error 'unknown-route)))
            (do (release) (unless (= reason 'permission-denied) (error reason)) nil)
            (if many (many 'read) value))))))
(export navigation--demand)
```
