# CWP document edit walkthrough intent

## Purpose

Demonstrate how a person, an AI coworker, and a deterministic editor complete a document edit under a direct grant. A reviewer can trace the result back to the original request and the authority check.

## Current State

The RBel trace contains scope examples and illustrative invocation and outcome records.

## End State

A reviewer can trace the allowed edit and denied attempt to the original request, designated participant, target, and evaluated grant.

## Constraints

Have the runtime resolve the target and evaluate the existing RBel scope rule before dispatching the editor. Record the caller, designated participant, action, and target on the invocation. Record which grant the runtime evaluated, the verdict, and the resulting outcome. Use disposable files for both attempts.

## Tradeoffs

Prioritize two traceable attempts under one direct grant over adding more participants or delegation paths.

## Judgement Guidance

Use the illustrative traces to identify the evidence a reviewer needs from the runtime.

## Escalation Conditions

Raise any change that would alter who can edit the document or what evidence establishes the authority decision.

## Verification Steps

Run `rbel projects/cwp-launch/examples/document-edit/trace.rbel.md` to print the grant and decisions. The trace records the intended dispatch and outcomes for a future runtime walkthrough.

## Activation / Revalidation

Use this intent for the document-edit walkthrough. Revisit it if runtime evidence exposes a gap in the grant, dispatch, or trace model.

## Appendix

- [Workspace intent](../../../INTENT.protected.rbel.md)
- [RBel document checking intent](../../../archive/rbel-document-checking/INTENT.md)
- [Document-edit trace](../examples/document-edit/trace.rbel.md)
