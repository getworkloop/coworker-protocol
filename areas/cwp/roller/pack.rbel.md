# Roller pack

Roller supplies one coworker with a repeatable `roll--die` action. A caller
provides the number of sides and can provide a seed for a repeatable result.
Without a seed, Roller chooses a random die value.

Use this pack wherever a coworker needs a repeatable dice roll. The host
installs `cwr/adapters/software/run--action` to execute the handler selected by Roller's
integration. Instance setup chooses the graph owner and supplies the grants
for requesting rolls and executing them.

## Dice contract and software handler

For seeded rolls, Roller computes `1 + (seed modulo sides)`. A 20-sided die
with seed 7 returns 8.
The [software implementation](coworker-roller-software.rbel.md) checks the inputs
and result and supplies the handler that performs the roll.

```rbel code=load-roller-action
(namespace roller)
(require "~@/areas/cwp/cwp.rbel.md")
(require "coworker-roller-software.rbel.md")
```

## Pack declaration

The `coworker` resource declares its `roll--die` action and the
`coworker/integration/software` integration. Its capabilities identify
the operations used to request a roll, execute it, submit the result, and read
the recorded outcome.
The runtime checks the caller's and executor's grants for those operations.
`roller/roll-action` supplies the dice behavior in the coworker's action binding.
`cwp/define--pack` checks the declaration and returns the value stored in
`roller/pack`.

```rbel code=roller-coworker
(set coworker
  (cwp/define--coworker
    (list '(ref coworker)
          (list 'actions (list (list 'roll--die roller/roll-contract)))
          '(integrations ((coworker/integration/software cwr/adapters/software action)))
          '(default_integration coworker/integration/software)
          (list 'action_bindings
            (list (list 'coworker/integration/software 'roll--die roller/roll-action))))))
(export coworker)
```

The pack includes the coworker resource and names the capabilities needed to
read and execute its work.

```rbel code=roller-pack
(set pack
  (cwp/define--pack
    (list '(ref roller-pack)
          (list 'coworkers (list coworker))
          '(parameters nil) '(resources nil)
          '(capabilities (read-resource roll--die execute--invocation complete--invocation)))))
(export pack)
```

Include `roller/pack` under a name such as `roller` to create
`roller/coworker` and its integration. Use `roller/pack` to assemble a standalone
Roller graph and `roller/roll-contract` to refer to its action contract. The [Roller walkthrough](../text-adventuring/invocation-roller.rbel.md)
follows a roll from its request through execution to the recorded outcome.
