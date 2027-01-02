# Mounted components

A host owns a record keyed by mounted instance. A mount initializes
local booleans once. Dispatch replaces one boolean and unmount drops
the entry. Neither the component’s input record nor a rendered tree
belongs in this state. See the [two disclosures](../cwp/memos/task-components.rbel.md#mount-two-disclosures)
for an executable example.

## Manage instances

The declaration’s initialization branch receives only the input record.
Reject a second mount under the same key. Unmount before reusing it.

```rbel code
(namespace component)

(define-function mount (instances key declaration config)
  (when (get key instances) (error 'already-mounted))
  (let fields (declaration config nil 'initialize)
    (unless (and (record? fields)
                 (all? fields (function (entry) (contains? '(nil t) (second entry)))))
      (error 'expected-boolean-state))
    (record/with instances key fields)))
(export mount)

(define-function unmount (instances key)
  (record/without instances key))
(export unmount)
```

A button carries data. Dispatch checks that the target and field still
exist. The previous record stays available for the render that used it.

```rbel code
(define-function dispatch (instances event)
  (unless (and (list? event) (= (length event) 3) (= (first event) 'toggle))
    (error 'unknown-component-event))
  (with (key (second event) field (third event) fields (record/get instances key))
    (unless (get field fields) (error 'unknown-component-state))
    (record/with instances key
      (record/with fields field (not (record/get fields field))))))
(export dispatch)

(define-function bind (instances key declaration)
  (let instance (get key instances)
    (unless instance (error 'unmounted-component))
    (function (config (optional children))
      (declaration config children instance))))
(export bind)
```

## Declare state before rendering

A state form must be a direct child of the declaration. Treat quoted
data as data. Reject late or nested declarations, duplicate names and
collisions with inputs. The expansion keeps the input
type beside the lookup so i2 can check the entity against its published
definition. At render time the input macro returns the original expression.
A declaration never fetches a field or grants access.
Binding reads ordinary record fields, with positional children supplied
separately. State initializers run only on mount.

```rbel code
(define-macro input (annotation value) value)
(export input)

(define-function state-form? (form)
  (and (pair? form) (identical? (first form) 'state)))

(define-function nested-state? (form (optional depth 0))
  (and (pair? form) (not (string? form))
       (let head (first form)
         (if (identical? head 'bquote) (nested-state? (second form) (+ depth 1))
             (and (> depth 0) (contains? '(comma comma-at) head))
             (nested-state? (second form) (- depth 1))
             (and (= depth 0) (identical? head 'quote)) nil
             (and (= depth 0) (state-form? form)) t
             (any? form (function (part) (nested-state? part depth)))))))

(define-function expand (name inputs body)
  (each entry inputs
    (unless (and (list? entry) (= (length entry) 2) (first entry)
                 (symbol? (first entry)) (second entry))
      (error 'invalid-component-input)))
  (with (states nil expressions nil names (map inputs first)
         config (bel/uvar) body-children (bel/uvar) instance (bel/uvar))
    (each form body
      (if (state-form? form)
          (do
            (when expressions (error 'late-component-state))
            (unless (and (= (length form) 3) (symbol? (second form)) (second form))
              (error 'invalid-component-state))
            (when (nested-state? (third form)) (error 'nested-component-state))
            (set names (prepend names (second form)))
            (set states (prepend states form)))
          (do
            (when (nested-state? form) (error 'nested-component-state))
            (set expressions (prepend expressions form)))))
    (unless expressions (error 'missing-component-body))
    (when (duplicates (prepend names 'toggle)) (error 'duplicate-component-binding))
    (set states (reverse states))
    (let bindings nil
      (each (key annotation) inputs
        (set bindings (append bindings
          (list key `(component/input ',annotation
                     ,(if (= key 'children) body-children `(record/get ,config ',key)))))))
      (let locals nil
        (each (kind key initial) states
          (set locals (append locals (list key `(record/get (second ,instance) ',key)))))
        `(define-function ,name (,config (optional ,body-children) (optional ,instance))
           (with ,bindings
             (if (identical? ,instance 'initialize)
                 (list ,@(map states (function ((kind key initial)) `(list ',key ,initial))))
                 (do
                   ,@(when states (list `(unless ,instance (error 'unmounted-component))))
                   (with (toggle (function (field) (list 'toggle (first ,instance) field))
                          ,@locals)
                     ,@(reverse expressions))))))))))

(define-macro define-component (name inputs . body)
  (expand name inputs body))
(export define-component)
```
