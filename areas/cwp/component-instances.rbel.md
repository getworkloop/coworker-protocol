# Reconcile mounted components over CWP entities

A host names the parent instance and each declaration site once. Within
that scope the entity address supplies identity. A revision changes
the inputs to a render without changing the key of the mounted instance.
The [project disclosures](memos/task-components.rbel.md#follow-a-project-through-reordering)
exercise these operations on a list.

## Derive keys before rendering children

Parse the CWP address on the source item, before a component receives
its projected inputs. A path identifies a field and cannot stand for
an entity. Require agreement when both address forms are supplied.
An explicit stable key can distinguish repeated appearances of the
same entity, or identify a local item with no entity address.

```rbel code
(namespace component)
(require "entity.rbel.md")

(define-function instance-key (parent site item (optional explicit))
  (with (revision (record/get item 'revision_ref)
         owner (record/get item 'entity_ref)
         address (or revision owner)
         parsed (when address (cwp/parse--entity-ref address))
         entity (record/get parsed 'entity_ref)
         extra (when explicit (explicit item)))
    (when (or (record/get parsed 'path)
              (and owner (!= owner entity))
              (and revision (!= revision (record/get parsed 'revision_ref))))
      (error 'invalid-component-identity))
    (when (and explicit (not extra)) (error 'missing-component-key))
    (unless (or entity extra) (error 'missing-component-key))
    (list parent site (if extra (list entity extra) entity))))
(export instance-key)

(define-function keyed-items (parent site items explicit)
  (let pairs (map items (function (item)
                          (list (instance-key parent site item explicit) item)))
    (when (duplicates (map pairs first)) (error 'ambiguous-component-key))
    pairs))
```

## Keep state only for surviving keys

Reconcile one site at a time. Preserve unrelated instances, retain
existing local fields by identity, initialize additions and drop
departures. Pass an empty collection to unmount an entire site.

```rbel code
(define-function reconcile (instances parent site items declaration inputs (optional explicit))
  (with (pairs (keyed-items parent site items explicit)
         result (filter instances
                  (function ((key fields))
                    (not (and (pair? key) (= (first key) parent) (= (second key) site))))))
    (each (key item) pairs
      (let prior (get key instances)
        (set result
          (if prior (prepend result prior)
              (component/mount result key declaration (inputs item))))))
    result))
(export reconcile)

(define-function map-instances (instances parent site items declaration draw (optional explicit))
  (map (keyed-items parent site items explicit)
    (function ((key item))
      (draw (component/bind instances key declaration) item))))
(export map-instances)
```

## Invalidate dependencies separately

A host can compare revision, authorization version and local inputs
between renders. Keep these tokens outside component state. The caller
supplies the current authorization version and relevant local inputs
for each item. Missing revision information prevents reuse. Removing
an item invalidates its previous dependencies too. The returned keys
identify work to revisit, without granting permission to access it.

```rbel code
(define-function dependencies (parent site items authorization local (optional explicit))
  (map (keyed-items parent site items explicit)
    (function ((key item))
      (list key (list (record/get item 'revision_ref)
                      (authorization item) (local key item))))))
(export dependencies)

(define-function invalidated (before after)
  (filter (unique (append (map before first) (map after first)))
    (function (key)
      (let current (record/get after key)
        (or (not (first current)) (!= current (record/get before key)))))))
(export invalidated)
```
