# Load the pack intent

## Purpose

Let standalone CWR obtain the coworker definitions it needs from TeamWorkspace’s entry point.

## Current State

RBel evaluates the entry point and returns coworker and subpack tables. The Chief of Staff names a provisional adapter binding.

## End State

CWR opens `MAIN.rbel.md`, finds Randall and the Chief of Staff, and resolves the Chief of Staff’s adapter binding against the host’s available adapters.

## Constraints

Use the existing RBel document evaluator and the declared pack fields. Follow the parent intent’s scope.

## Tradeoffs

Support the fields the first conversation needs and defer broader pack loading behavior.

## Judgement Guidance

Report missing coworkers and unresolved adapter bindings before attempting a turn.

## Escalation Conditions

Raise changes that would alter the pack contract or require access beyond the granted source scope.

## Verification Steps

Open the real TeamWorkspace entry point and verify both coworker identities and the resolved adapter. Check that an unavailable adapter produces a clear diagnostic.

## Activation / Revalidation

Use this intent for pack loading in standalone CWR. Revisit it if the pack or adapter binding contract changes.

## Appendix

- [Parent intent](../INTENT.md)
- [TeamWorkspace pack](../../../MAIN.rbel.md)
