# The Coworker Protocol

## CWP Adapter

An adapter connects a coworker to the system that carries its messages or
performs its actions. The host resolves the named adapter to an implementation.

- A **communication adapter** carries messages between CWR and a surface such
  as Slack or Gmail.
- An **execution adapter** performs an action CWR assigned to a coworker.
  It can hand the work to a person, software, or an AI provider.

For example, a Slack adapter can deliver a player's message to CWR. CWR can
select Codex to run the game master's response action, then deliver the reply
through Slack. The game master keeps the same identity throughout.

## CWP Integration

An integration is a configured connection between a coworker and an adapter.
It identifies the coworker, names the adapter, and describes how the
connection is used. The host associates the coworker with the authenticated
identity for that connection. Grants govern what the coworker may do.

See [the Codex wiring walkthrough](text-adventuring/live-roller-tool.rbel.md#wire-an-execution-adapter)
for the pack declaration, host registration, and graph setup.

## CWP Coworker

A coworker is a person, AI, or deterministic software participant that can
receive action requests and request further work. Its identity is independent
of its execution integration. The same action contract governs its inputs
and results when that integration changes.

`cwp/define-coworker` declares a coworker's identity, actions, integrations,
and default integration. Actions are keyed by their action names. Each
integration names its ref, host adapter, and execution mode; its owner is the
coworker containing it. An action binding connects an integration and action to
an optional software handler.

Coworker declarations use named fields with one value per name. These helpers
check record structure, distinct names, and executable function values.

```rbel code=declaration-values
(def cwp/record-p (value)
  (and (proper value)
       (all (fn (entry) (and (proper entry) (= 2 (len entry)))) value)
       (no (dups (map car value)))))

(def cwp/names-p (value)
  (and (proper value) (all (fn (name) (and name (symbol name))) value)
       (no (dups value))))

(def cwp/function-p (value)
  (and (pair value) (id 'lit (car value)) (mem (cadr value) '(clo prim))))
```

```rbel code=coworker-declaration
(def cwp/coworker-valid-p (declaration)
  (and (cwp/record-p declaration)
       (let ref (std/field declaration 'ref) (and ref (symbol ref)))
       (cwp/record-p (std/field declaration 'actions))
       (all (fn ((name contract))
              (and name (symbol name) (cwp/record-p contract)
                   (let capability (std/field contract 'capability)
                     (and capability (symbol capability)))
                   (cwp/function-p (std/field contract 'input_valid))
                   (cwp/function-p (std/field contract 'output_valid))))
            (std/field declaration 'actions))
       (proper (std/field declaration 'integrations))
       (all (fn (entry)
              (and (proper entry) (= 3 (len entry))
                   (all (fn (name) (and name (symbol name))) entry)
                   (mem (caddr entry) '(session response action))))
            (std/field declaration 'integrations))
       (no (dups (map car (std/field declaration 'integrations))))
       (get (std/field declaration 'default_integration) (std/field declaration 'integrations))
       (proper (std/field declaration 'action_bindings))
       (all (fn (entry)
              (and (proper entry) (mem (len entry) '(2 3))
                   (let integration (get (car entry) (std/field declaration 'integrations))
                     (and integration (id 'action (caddr integration))))
                   (get (cadr entry) (std/field declaration 'actions))
                   (if (= 3 (len entry)) (cwp/function-p (caddr entry)) t)))
            (std/field declaration 'action_bindings))
       (no (dups (map (fn (entry) (list (car entry) (cadr entry)))
                      (std/field declaration 'action_bindings))))))

(def cwp/define-coworker (declaration)
  (if (cwp/coworker-valid-p declaration) declaration
      (err 'invalid-coworker-declaration)))
```
