# Stdout Checker intent

## Purpose

Give the RBel Hello World project a repeatable way to tell whether `coworkers/bin/rbel` produces the expected stdout and exits successfully.

## Current State

The repository launcher currently prints `hi` followed by a newline. The checker is planned.

## End State

From the repository root, the checker runs `coworkers/bin/rbel` without arguments in the project development environment. It passes when stdout is exactly `hi` followed by one newline and the exit status is `0`. For any other result, it fails and reports what differed.

## Constraints

The checker may run the repository launcher and capture its output and exit status. It leaves source and configuration edits to the caller. Capture stdout separately from stderr.

## Tradeoffs

Prefer an exact stdout comparison so extra output and missing newlines are visible. Use the current greeting as the expected output until the project adopts a new one.

## Judgement Guidance

Report a launch failure or nonzero exit status directly. Include stderr when it helps explain a failure.

## Escalation Conditions

Ask the project owner to confirm any intentional change to the launcher invocation or expected output.

## Verification Steps

1. Verify that the launcher’s current output and zero exit status pass.
2. Verify with a controlled fixture that different stdout fails with an expected-versus-actual diagnostic.
3. Verify with a controlled fixture that matching stdout and a nonzero exit status still fail.

## Activation / Revalidation

Use this check for the initial stdout checkpoint. Revisit it when the no-argument launcher becomes interactive or the project changes the expected greeting.

## Appendix

- [RBel Hello World project intent](../../INTENT.md)
