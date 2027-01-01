# CWP document edit walkthrough intent

## Purpose

Demonstrate how a person, an AI coworker, and a deterministic editor complete a document edit under a direct grant. A reviewer can trace the result back to the original request and the authority check.

## Desired outcome

A reviewer can trace the allowed edit and denied attempt to the original request, designated participant, target, and evaluated grant.

## Context

The [illustrative trace](../examples/document-edit/trace.rbel.md) shows the intended decisions. A runtime walkthrough can check them against actual dispatch.

## Constraints

Have the runtime resolve the target and evaluate the existing RBel scope rule before dispatching the editor. Record the caller, designated participant, action, and target on the invocation. Record which grant the runtime evaluated, the verdict, and the resulting outcome. Use disposable files for both attempts.

## Values

Prioritize two traceable attempts under one direct grant over adding more participants or delegation paths.

Use the illustrative traces to identify the evidence a reviewer needs from the runtime.

## Risk Tolerance

Exercise allowed and denied edits on disposable files. A denied request must leave the target unchanged.

## Escalation Conditions

Follow the [CWP escalation conditions](../../../areas/cwp/INTENT.protected.rbel.md#escalation-conditions) before changing who can edit the document or what evidence establishes the authority decision.

## Measures

Run `rbel projects/cwp-launch/examples/document-edit/trace.rbel.md` to print the grant and decisions. The trace records the intended dispatch and outcomes for a future runtime walkthrough.

## Activation

Use this intent for the document-edit walkthrough.

## Revalidation

Revisit it if runtime evidence exposes a gap in the grant, dispatch, or trace model.

## Deactivation

The walkthrough is complete when a reviewer can trace both attempts through the runtime.

## Appendix

- [Workspace intent](../../../INTENT.protected.rbel.md)
- [RBel document checking intent](../../../archive/rbel-document-checking/INTENT.md)
- [Document-edit trace](../examples/document-edit/trace.rbel.md)
