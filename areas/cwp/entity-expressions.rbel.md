# Entity expressions

A mutation can read its inputs, the session actor and the previous row.
The schema supplies each direct relationship as a reference kind in the
row environment. Optional relationships may be absent.
A derived field can read the row and declared relationships. Check both against the declared
kinds before publishing a definition. No symbol in a declaration names
an executable function.

```rbel code
(namespace cwp)

(define-function tagged? (kind tag)
  (and (pair? kind) (identical? (first kind) tag)))

(define-function required-kind (kind)
  (if (tagged? kind 'optional) (second kind) kind))

(define-function participant-kind? (kind check)
  (and (tagged? kind 'ref) (or (not check) (check kind))))
```

A literal keeps its value until the other operand or destination gives
it a type. This catches misspelled enum members on either side of an
equality. Only a required value can fill a required field.

```rbel code
(define-function fits? (source target check)
  (with (kind (required-kind target) value (when (pair? source) (second source)))
    (and target source
      (if (tagged? source 'constant)
          (if (and (tagged? target 'optional) (not value)) t
              (tagged? kind 'enum) (contains? (rest kind) value)
              (= kind 'boolean) (or (not value) (identical? value t))
              (= kind 'symbol) (and value (symbol? value))
              (= kind 'integer) (integer? value)
              (= kind 'text) (string? value))
          (= source 'actor) (participant-kind? kind check)
          (or (= source target) (= source kind))))))

(define-function invalid ()
  (error 'invalid-entity-expression))
```

The checker visits every branch, even when the first test in an `and`
would fail at runtime. A dependency collector marks a derived expression
and records every field it reads.

```rbel code
(define-function expression-kind (form fields inputs check collect)
  (if (identical? form 'actor) (if collect (invalid) 'actor)
      (and form (symbol? form))
      (do (when collect (collect form)) (or (record/get fields form) (invalid)))
      (and (pair? form) (list? form))
      (with (op (first form) args (rest form) count (length args)
             arg (first args)
             infer (function (item) (expression-kind item fields inputs check collect)))
        (if (and (= op 'constant) (= count 1)) form
            (and collect (= op 'count) (= count 1)
                 (tagged? arg 'filter) (list? arg) (= 3 (length arg))
                 (second arg) (symbol? (second arg)) (third arg) (symbol? (third arg)))
            (do (collect form) 'integer)
            (and (= op 'input) (not collect) (= count 1) arg (symbol? arg))
            (or (record/get inputs arg) (invalid))
            (and (contains? '(= !=) op) (= count 2))
            (with (left (infer arg) right (infer (second args)))
              (unless (or (fits? left right check) (fits? right left check)) (invalid))
              'boolean)
            (and (= op 'and) (>= count 2))
            (do (each item args (unless (fits? (infer item) 'boolean check) (invalid)))
                'boolean)
            (and (= op 'participant?) (not collect) (= count 1)
                 (participant-kind? (required-kind (infer arg)) check)) 'boolean
            (and (= op 'can-append?) (not collect) (= count 3)
                 (identical? arg 'actor) (tagged? (infer (second args)) 'ref)
                 (third args) (symbol? (third args))) 'boolean
            (invalid)))
      (invalid)))

(define-function check--expression (form fields inputs expected (optional check))
  (unless (fits? (expression-kind form fields inputs check nil) expected check)
    (invalid))
  t)
(export check--expression)
```

## Order the derived fields

Start with all declared names so a field may depend on one declared
later. Each pass removes every field whose dependencies are ready.
If none can move, the remaining graph contains a cycle.

```rbel code
(define-function derived-order (fields derived)
  (unless (record? derived) (invalid))
  (let kinds fields
    (each (name spec) derived
      (unless (and name (symbol? name) (not (= name 'actor)) (not (get name kinds))
                   (record? spec) (= 2 (length spec)) (get 'value spec)
                   (contains? '(boolean integer) (record/get spec 'type)))
        (invalid))
      (set kinds (record/with kinds name (record/get spec 'type))))
    (with (pending (map derived
            (function ((key spec))
              (with (deps nil form (record/get spec 'value)
                     collect (function (name) (bel/push name deps)))
                (unless (fits? (expression-kind form kinds nil nil collect)
                               (record/get spec 'type) nil)
                  (invalid))
                (list key form deps))))
           ready (map fields first) order nil)
      (while pending
        (let waiting nil
          (each item pending
            (if (all? (third item) (function (key) (or (pair? key) (contains? ready key))))
                (do (bel/push (first item) ready) (bel/push item order))
                (bel/push item waiting)))
          (when (= (length waiting) (length pending)) (error 'cyclic-derived-field))
          (set pending (reverse waiting))))
      (reverse order))))
(export derived-order)

```

## Follow dependencies across types

A count names a public collection and a boolean field at its other
endpoint. Follow the exact endpoint pin. A direct relationship without
an inverse cannot supply a collection. Track each field with its type
revision so a cycle spanning multiple definitions fails at publication.

```rbel code
(define-function check--dependencies (schema definition order key path)
  (with (pin (cwp/revision-ref definition) node (list pin key)
         item (get key order))
    (when (contains? path node) (error 'cyclic-derived-field))
    (when item
      (let next (prepend path node)
        (each dep (third item)
          (if (pair? dep)
              (with ((op field predicate) (second dep)
                     link (find (record/get schema 'relationships)
                            (function (candidate)
                              (and (= pin (record/get candidate 'from))
                                   (= field (record/get candidate 'ordered-many)))))
                     child (and link (cwp/pinned-definition schema (record/get link 'to)))
                     fields (when child (cwp/entity-columns child))
                     derived (record/get child 'derived)
                     spec (record/get derived predicate))
                (unless (and child (= 'boolean (if spec (record/get spec 'type)
                                                   (record/get fields predicate))))
                  (invalid))
                (when spec
                  (check--dependencies schema child (derived-order fields derived) predicate next)))
              (when (get dep order)
                (check--dependencies schema definition order dep next))))))))

(define-function check--derived (fields derived (optional schema) (optional definition))
  (let order (derived-order fields derived)
    (each item order
      (when (any? (third item) pair?)
        (unless (and schema definition) (invalid))
        (check--dependencies schema definition order (first item) nil))))
  t)
(export check--derived)
```
