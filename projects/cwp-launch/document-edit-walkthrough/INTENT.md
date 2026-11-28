# CWP document edit walkthrough intent

## Purpose

Demonstrate how a person, an AI coworker, and a deterministic editor complete a document edit under a direct grant. A reviewer can trace the result back to the original request and the authority check.

## Current State

The edit-scope document provides executable checks. The walkthrough fixture runs the two target cases against temporary files and emits records for the request, grant, invocations, authority decisions, and outcomes.

## End State

A reviewer can trace the allowed edit and denied attempt to the original request, designated actor, target, and evaluated grant.

## Constraints

Have the runtime resolve the target and evaluate the existing RBel scope rule before dispatching the editor. Record the caller, designated actor, action, and target on the invocation. Record which grant the runtime evaluated, the verdict, and the resulting outcome. Use disposable files for both attempts.

## Tradeoffs

Prioritize two traceable attempts under one direct grant over adding more actors or delegation paths.

## Judgement Guidance

Use the illustrative traces to identify the evidence a reviewer needs from the runtime.

## Escalation Conditions

Raise any change that would alter who can edit the document or what evidence establishes the authority decision.

## Verification Steps

After [RBel document checking](../../rbel-document-checking/INTENT.md) passes the edit-scope example, run `python3 projects/cwp-launch/examples/document-edit/walkthrough.py` from the repository development shell. Verify that the allowed attempt returns the Room 3 to Room 4 diff. Verify that the denied attempt records the target mismatch before dispatch and leaves the second file byte-for-byte unchanged.

## Activation / Revalidation

Use this intent for the document-edit walkthrough. Revisit it if runtime evidence exposes a gap in the grant, dispatch, or trace model.

## Appendix

- [Workspace intent](../../../INTENT.md)
- [RBel document checking intent](../../rbel-document-checking/INTENT.md)
- [Authority example](../examples/document-edit/edit-scope.rbel.md)
- [Illustrative traces](../examples/document-edit/trace.md)
