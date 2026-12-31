# Discover component dependencies

Inspect the reader's closure syntax. Only this analyzer's own functions
run. A lexical environment pairs abstract local bindings with the
original closure's captured cells. Preserve that environment when
delaying a render or creating an anonymous function. The caller
passes a row function. Its input type travels with the lookup in the expanded component body.

```rbel code
(namespace i2)
(require "views.rbel.md")

(define-function constant (value) (list 'constant value))
(define-function known (value reason)
  (unless (= (first value) 'constant) (error reason))
  (second value))

(define-function static-closure (value)
  (unless (function? value) (error 'expected-component-function))
  (list 'lambda (first (drop value 3)) (drop value 4) (list nil (third value))))

(define-function binding (slots name)
  (find slots (function (slot) (identical? name (first slot)))))

(define-function local-value (env name)
  (let slot (binding (first env) name)
    (if slot (second slot)
        (let cell (binding (second env) name)
          (unless cell (error (list 'unknown-component-binding name)))
          (let value (rest cell)
            (if (function? value) (static-closure value) (constant value)))))))

(define-function extend-env (env name value)
  (list (prepend (first env) (list name value)) (second env)))
```

## Abstract values

A sequence describes a finite config or child list. A collection
supplies one symbolic row for map, independent of its current size.
An access records its owner, field and enclosing conditions.

```rbel code
(set analyze nil)
(set visit nil)

(define-function sequence-of (values) (list 'sequence values))

(define-function template-value (form env context)
  (if (or (not (pair? form)) (string? form) (number? form)) (constant form)
      (= 'comma (first form)) (analyze (second form) env context)
      (contains? '(bquote comma-at) (first form)) (error 'unsupported-component-template)
      (sequence-of (map form (function (item) (template-value item env context))))))

(define-function select-field (item key fallback context)
  (with (kind (first item) value (second item)
         (aliases log path stack) context)
    (if (= kind 'entity)
        (do
          (bel/xar log (prepend (first log) (list value key path)))
          (if (and (not value) (get key aliases)) (list 'many key)
              (list 'column value key)))
        (= kind 'sequence)
        (let slot (find value
                    (function (entry)
                      (= key (known (first (second entry)) 'dynamic-config-key))))
          (if slot (second (second slot)) fallback))
        (= kind 'constant)
        (if (get key value) (constant (record/get value key)) fallback)
        (= kind 'state)
        (if (= key 'expanded) (list 'expanded value) (error 'unsupported-component-state))
        (and (= kind 'column) (= key 'name))
        (do (when (second log) ((second log) 'participant item)) '(unknown))
        (error (list 'unsupported-component-selection kind key)))))

(define-function body-value (forms env context)
  (let result (constant nil)
    (each form forms (set result (analyze form env context)))
    result))

(define-function apply-static (callee args context)
  (unless (= (first callee) 'lambda) (error (list 'dynamic-component-call (first callee))))
  (with ((kind params body env) callee
         (aliases log path stack) context)
    (when (find stack (function (prior) (identical? prior body)))
      (error 'recursive-component-call))
    (each param params
      (let optional? (and (pair? param) (contains? '(o optional) (first param)))
        (unless (or args optional?) (error 'missing-component-argument))
        (when (and optional? (rest (rest param))) (error 'unsupported-component-default))
        (set env (extend-env env (if optional? (second param) param)
                   (if args (bel/pop args) (constant nil))))))
    (when args (error 'extra-component-argument))
    (body-value body env (list aliases log path (prepend stack body)))))
```

## Conditions

Fold constant registry tests. Retain both results of an unknown
condition, including the path on which each delayed child is used.
A positive owner equality can lower directly to a CWR branch guard.

```rbel code
(define-function compare-values (op left right)
  (if (and (= 'constant (first left)) (= 'constant (first right)))
      (constant (if (= op 'identical?) (identical? (second left) (second right))
                    (= (second left) (second right))))
      (and (= op '=) (= 'column (first left)) (not (second left))
           (= 'constant (first right)) (second right))
      (list 'guard (list (third left) (second right)))
      (and (= 'instance (first left)) (= right '(constant initialize))) (constant nil)
      '(unknown)))

(define-function under (context test)
  (list (first context) (second context) (prepend (third context) test)
        (first (drop context 3))))

(define-function alternatives (forms env context)
  (if (not forms) (constant nil)
      (not (rest forms)) (analyze (first forms) env context)
      (with (test (analyze (first forms) env context)
             tail (rest (rest forms)))
        (if (= 'constant (first test))
            (if (second test) (analyze (second forms) env context)
                (alternatives tail env context))
            (contains? '(instance entity) (first test)) (analyze (second forms) env context)
            (let negative (list 'otherwise test)
              (list 'choice
                (list test (analyze (second forms) env (under context test)))
                (list negative (alternatives tail env (under context negative)))))))))

(define-function map-values (items callback context)
  (sequence-of
    (map (if (= 'many (first items)) (list (list 'entity (second items)))
             (= 'sequence (first items)) (second items)
             (error 'dynamic-component-map))
      (function (item) (apply-static callback (list item) context)))))

(define-function bindings-value (bindings body env context)
  (while bindings
    (let name (bel/pop bindings)
      (unless bindings (error 'invalid-component-bindings))
      (set env (extend-env env name (analyze (bel/pop bindings) env context)))))
  (body-value body env context))
```

## Interpret the supported syntax

Recognize the library operations on symbolic inputs. Unknown helpers
must resolve to inspectable lexical closures. Never invoke a renderer,
macro, callback or arbitrary primitive from the input.

```rbel code
; A single detail host supplies one entry-scoped instance. Accept a
; parent pair (entry, route label), a literal site and the route token.
(define-function detail-key? (key)
  (and (= 'sequence (first key))
       (let parts (second key)
         (and (= 3 (length parts))
              (= 'sequence (first (first parts)))
              (let parent (second (first parts))
                (and (= 2 (length parent)) (= '(entry) (first parent))
                     (= 'constant (first (second parent)))))
              (= 'constant (first (second parts))) (= '(route) (third parts))))))

(define-function inspect-call (op args env context)
  (with (a (first args) b (second args) c (third args))
    (if (or (binding (first env) op) (binding (second env) op))
        (apply-static (local-value env op) args context)
        (= op 'component/input)
        (do (when (second (second context))
              ((second (second context)) (known a 'dynamic-component-type) b))
            b)
        (= op 'record/get)
        (let key (known b 'dynamic-component-field)
          (unless (and key (symbol? key)) (error 'invalid-component-field))
          (select-field a key (or c (constant nil)) context))
        (= op 'list) (sequence-of args)
        (= op 'map) (map-values a b context)
        (= op 'function?)
        (if (contains? '(lambda constant mounted) (first a))
            (constant (contains? '(lambda mounted) (first a)))
            (error 'dynamic-component-choice))
        (contains? '(= identical?) op) (compare-values op a b)
        (= op 'contains?) '(unknown)
        (contains? '(first second third) op)
        (if (= 'instance (first a))
            (if (= op 'second) (list 'state (second a)) (constant (second a)))
            (= 'sequence (first a))
            (or (if (= op 'first) (first (second a))
                    (= op 'second) (second (second a)) (third (second a))) (constant nil))
            (error 'dynamic-component-index))
        (= op 'component/bind)
        (list 'mounted
          (if (detail-key? b) 'detail
              (known b 'dynamic-component-key)) c)
        (= op 'navigation/instances) '(mounts)
        (= op 'navigation/entry) '(entry)
        (= op 'navigation/route) '(route)
        (= op 'component/map-instances)
        (with ((items declaration callback) (drop args 3))
          (unless (= (first items) 'roots) (error 'unsupported-component-instances))
          (apply-static callback (list (list 'mounted 'each declaration) '(entity nil)) context))
        (apply-static (local-value env op) args context))))

(set analyze
  (function (form env context)
    (let slot (binding (first env) form)
      (if slot (second slot)
          (or (not form) (identical? form t) (string? form) (number? form)) (constant form)
          (symbol? form) (local-value env form)
          (let op (first form)
            (if (not (symbol? op)) (error 'dynamic-component-operator)
                (= op 'rbel/source-body) (analyze (third form) env context)
                (= op 'quote) (constant (second form))
                (= op 'bquote) (template-value (second form) env context)
                (= op 'render) (list 'render form env (first (drop context 3)))
                (= op 'function) (list 'lambda (second form) (drop form 2) env)
                (= op 'let) (bindings-value (list (second form) (third form)) (drop form 3) env context)
                (= op 'with) (bindings-value (second form) (drop form 2) env context)
                (= op 'do) (body-value (rest form) env context)
                (= op 'if) (alternatives (rest form) env context)
                (= op 'when) (alternatives (list (second form) (prepend (drop form 2) 'do)) env context)
                (= op 'unless)
                (alternatives (list (second form) nil (prepend (drop form 2) 'do)) env context)
                (= op 'error) (error (list 'component-error-path (second form)))
                (contains? '(set bel/xar bel/xdr apply eval) op)
                (error (list 'unsupported-component-operation op))
                (inspect-call op (map (rest form)
                  (function (arg) (analyze arg env context))) env context)))))))
```

## Force only selected children

A component name first resolves in the lexical environment. An imported
component can also name an exported binding in the loaded namespace.
Inspect that binding only in tag position. A symbol selects a browser
node and a function contributes its body to the plan. Discovery never
invokes the component or loads a resource.

```rbel code
(define-function render-target (name env context)
  (if (and name (symbol? name)
           (not (binding (first env) name)) (not (binding (second env) name))
           (contains? (symbol-to-text name) \/))
      (let cell (get name globe identical?)
        (unless cell (error (list 'unknown-component-binding name)))
        (let value (rest cell)
          (if (function? value) (static-closure value)
              (and value (symbol? value)) (constant value)
              (error 'invalid-static-tag))))
      (analyze name env context)))

(define-function inspect-render (form env context)
  (with (target (render-target (second form) env context)
         config (analyze (third form) env context)
         children (map (drop form 3) (function (child) (list 'child child env)))
         positional (sequence-of children))
    (if (= 'constant (first target))
        (do (unless (and (second target) (symbol? (second target))) (error 'invalid-static-tag))
            (visit positional context))
        (= 'mounted (first target))
        (visit (apply-static (third target)
                 (list config positional (list 'instance (second target))) context) context)
        (visit (apply-static target (if children (list config positional) (list config)) context)
               context))))

(set visit
  (function (value context)
    (with (kind (first value) payload (second value) env (third value))
      (if (= kind 'render) (inspect-render payload env
            (list (first context) (second context) (third context) (first (drop value 3))))
          (= kind 'child) (visit (analyze payload env context) context)
          (= kind 'sequence) (each item payload (visit item context))
          (= kind 'choice)
          (each (test result) (rest value) (visit result (under context test)))
          (contains? '(many entity) kind) (error 'unprojected-component-record)))))

(define-function discover (collections component mode (optional check-input))
  (unless (contains? '(nil detail mounted mapped) mode) (error 'unknown-component-mode))
  (with (log (list nil check-input)
         context (list collections log nil nil)
         root '(entity nil)
         args (if (= mode 'mapped) '((mounts) (roots))
                  mode (list '(mounts) root) (list root)))
    (visit (apply-static (static-closure component) args context) context)
    (reverse (first log))))
(export discover)
```
