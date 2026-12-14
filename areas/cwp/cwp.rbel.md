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
an optional software handler. Named provider integrations may supply `instructions`
to replace the coworker instructions for that integration. An omitted override
uses the coworker instructions.

Coworker declarations use named fields with one value per name. These helpers
check record structure, distinct names, and executable function values.

```rbel code=coworker-declaration
(load "declarations.rbel.md")

(def cwp/coworker-valid? (declaration)
  (and (cwp/record? declaration)
       (let ref (record/get declaration 'ref) (and ref (symbol ref)))
       (with (actions (record/get declaration 'actions)
              integrations (record/get declaration 'integrations))
         (and (cwp/actions-valid? actions)
              (cwp/integrations-valid? integrations (record/get declaration 'default_integration))
              (cwp/bindings-valid? (record/get declaration 'action_bindings) integrations actions)))))

(def cwp/define-coworker (declaration)
  (let normalized (cwp/normalize-coworker declaration)
    (if (cwp/coworker-valid? normalized) normalized
        (err 'invalid-coworker-declaration))))
```

## Shared response contract

This contract describes the existing response request and reply references.
Adapter-provided action discovery is not implemented yet.

```rbel code=respond-to-message-contract
(set cwp/respond-to-message-action
  (list '(capability respond_to--message)
        (list 'input_valid (fn (input) (record/get input 'source_message_ref)))
        (list 'output_valid (fn (input output) (record/get output 'reply_message_ref)))))
```

## CWP Pack

A pack bundles reusable declarations and resource templates. Runtime setup
supplies parameters, grants, and installed adapters to create a graph. Packs
can include other packs under distinct namespaces.

`cwp/define-pack` accepts a declaration and returns its pack value. It checks
field shapes, unique names, and action validators. The runtime uses that value
with instance setup and installed adapters to create a graph.

A declaration uses a list of named fields. Each field has one value, and each
name appears once. Name lists contain distinct, nonempty symbols.

```rbel code=pack-constructor
(load "pack-composition.rbel.md")

(def cwp/define-pack (declaration)
  (let combined (cwp/compose-pack declaration)
    (if (no (and (cwp/pack-authoring-valid? declaration)
                 (cwp/compiled-pack-valid? combined)
                 (cwp/unique-grants-and-bindings? combined)))
        (err 'invalid-pack-declaration))
    declaration))
```
