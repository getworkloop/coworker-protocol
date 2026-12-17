# Coworker declarations

A coworker names its actions and integrations. Before a pack can use them,
we check that names are unambiguous and each binding points to an action
and integration on that coworker.

Coworker declarations use named fields with one value per name. These helpers
check record structure, distinct names, and executable function values.

```rbel code=declaration-values
(namespace cwp)

(define-function names? (value)
  (and (list? value) (all? value (function (name) (and name (symbol? name))))
       (not (duplicates value))))

(define-function function? (value)
  (and (pair? value) (identical? 'lit (first value)) (pair? (rest value)) (bel/mem (second value) '(clo prim))))
(export names?)
(export function?)
```

## Actions

A contract names the capability a caller needs and supplies both validators.
We check these functions when the coworker is declared and again when the
pack combines actions from several coworkers.

```rbel code=action-contract
(define-function contract-valid? (contract)
  (and (record? contract)
       (let capability (record/get contract 'capability)
         (and capability (symbol? capability)))
       (function? (record/get contract 'input_valid))
       (function? (record/get contract 'output_valid))))

(define-function actions-valid? (actions)
  (and (record? actions)
       (all? actions
             (function ((name contract))
               (and name (symbol? name) (contract-valid? contract))))))
(export contract-valid?)
(export actions-valid?)
```

## Integrations

Each entry gives a local name, an adapter and a mode. A coworker with
integrations chooses one of them as its default.

```rbel code=integration-list
(define-function integrations-valid? (integrations default)
  (and (list? integrations)
       (all? integrations
             (function (entry)
               (and (list? entry) (= 3 (length entry))
                    (all? entry (function (name) (and name (symbol? name))))
                    (contains? '(session response action provider) (third entry)))))
       (not (duplicates (map integrations first)))
       (if integrations (get default integrations) (not default))))
(export integrations-valid?)
```

The default must name a connection that Roller actually has.

```rbel example=missing-default
(cwp/integrations-valid? '((by-hand rbel-session session)) 'automatic)
=> nil
```

## Action bindings

A binding pairs an integration with an action and may supply a handler.
Two handlers for the same pair would leave the choice ambiguous.

```rbel code=action-bindings
(define-function bindings-valid? (bindings integrations actions)
  (and (list? bindings)
       (all? bindings
             (function (entry)
               (and (list? entry) (contains? '(2 3) (length entry))
                    (let integration (get (first entry) integrations)
                      (and integration (contains? '(action response) (third integration))))
                    (get (second entry) actions)
                    (if (= 3 (length entry)) (function? (third entry)) t))))
       (not (duplicates (map bindings (function (entry) (list (first entry) (second entry))))))))
(export bindings-valid?)
```

## Named provider integrations

An author can name the adapter and supply configuration and instructions.
Each field occurs at most once. An instruction override must be a string.

```rbel code=provider-fields
(define-function provider-fields-valid? (fields)
  (and (get 'adapter fields)
       (all? fields (function (field) (and (pair? field) (contains? '(adapter config instructions) (first field)))))
       (not (duplicates (map fields first)))
       (let override (get 'instructions fields)
         (if override (and (= 2 (length override)) (string? (second override))) t))))
```

Keep each provider's preferences and instructions under its integration name.
This gives every integration the same three fields for routing.

```rbel code=normalize-providers
(define-function normalize--coworker (declaration)
  (with (original (record/get declaration 'integrations)
          named (filter original (function (entry) (and (pair? (rest entry)) (pair? (second entry))))))
    (if (not named) declaration
        (not (all? named (function (entry) (provider-fields-valid? (rest entry)))))
          (error 'invalid-integration-declaration)
        (bel/with (routes (map original (function (entry)
                             (if (contains? named entry)
                                 (list (first entry) (record/get (rest entry) 'adapter) 'provider)
                                 entry)))
               preferences (map named (function (entry) (list (first entry) (rest (get 'config (rest entry))))))
               instructions (map named (function (entry) (list (first entry) (record/get (rest entry) 'instructions)))))
          (put 'integrations (list routes)
            (put 'integration_preferences (list preferences)
              (put 'integration_instructions (list instructions) declaration)))))))
(export normalize--coworker)
```
