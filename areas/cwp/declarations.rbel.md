# Coworker declarations

A coworker names its actions and integrations. Before a pack can use them,
we check that names are unambiguous and each binding points to an action
and integration on that coworker.

Coworker declarations use named fields with one value per name. These helpers
check record structure, distinct names, and executable function values.

```rbel code=declaration-values
(namespace cwp)

(def names? (value)
  (and (proper value) (all (fn (name) (and name (symbol name))) value)
       (no (dups value))))

(def function? (value)
  (and (pair value) (id 'lit (car value)) (pair (cdr value)) (mem (cadr value) '(clo prim))))
(export names?)
(export function?)
```

## Actions

A contract names the capability a caller needs and supplies both validators.
We check these functions when the coworker is declared and again when the
pack combines actions from several coworkers.

```rbel code=action-contract
(def contract-valid? (contract)
  (and (record? contract)
       (let capability (record/get contract 'capability)
         (and capability (symbol capability)))
       (function? (record/get contract 'input_valid))
       (function? (record/get contract 'output_valid))))

(def actions-valid? (actions)
  (and (record? actions)
       (all (fn ((name contract))
              (and name (symbol name) (contract-valid? contract)))
            actions)))
(export contract-valid?)
(export actions-valid?)
```

## Integrations

Each entry gives a local name, an adapter and a mode. A coworker with
integrations chooses one of them as its default.

```rbel code=integration-list
(def integrations-valid? (integrations default)
  (and (proper integrations)
       (all (fn (entry)
              (and (proper entry) (= 3 (len entry))
                   (all (fn (name) (and name (symbol name))) entry)
                   (mem (caddr entry) '(session response action provider))))
            integrations)
       (no (dups (map integrations first)))
       (if integrations (get default integrations) (no default))))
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
(def bindings-valid? (bindings integrations actions)
  (and (proper bindings)
       (all (fn (entry)
              (and (proper entry) (mem (len entry) '(2 3))
                   (let integration (get (car entry) integrations)
                     (and integration (mem (caddr integration) '(action response))))
                   (get (cadr entry) actions)
                   (if (= 3 (len entry)) (function? (caddr entry)) t)))
            bindings)
       (no (dups (map bindings (fn (entry) (list (car entry) (cadr entry))))))))
(export bindings-valid?)
```

## Named provider integrations

An author can name the adapter and supply configuration and instructions.
Each field occurs at most once. An instruction override must be a string.

```rbel code=provider-fields
(def provider-fields-valid? (fields)
  (and (get 'adapter fields)
       (all (fn (field) (and (pair field) (mem (car field) '(adapter config instructions))))
            fields)
       (no (dups (map fields first)))
       (let override (get 'instructions fields)
         (if override (and (= 2 (len override)) (string (cadr override))) t))))
```

Keep each provider's preferences and instructions under its integration name.
This gives every integration the same three fields for routing.

```rbel code=normalize-providers
(def normalize--coworker (declaration)
  (withs (original (record/get declaration 'integrations)
          named (keep (fn (entry) (and (pair (cdr entry)) (pair (cadr entry)))) original))
    (if (no named) declaration
        (no (all (fn (entry) (provider-fields-valid? (cdr entry))) named))
          (err 'invalid-integration-declaration)
        (with (routes (map original (fn (entry)
                             (if (mem entry named)
                                 (list (car entry) (record/get (cdr entry) 'adapter) 'provider)
                                 entry)))
               preferences (map named (fn (entry) (list (car entry) (cdr (get 'config (cdr entry))))))
               instructions (map named (fn (entry) (list (car entry) (record/get (cdr entry) 'instructions)))))
          (put 'integrations (list routes)
            (put 'integration_preferences (list preferences)
              (put 'integration_instructions (list instructions) declaration)))))))
(export normalize--coworker)
```
