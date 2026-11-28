# CWP document edit walkthrough intent

## Purpose

Demonstrate how a person, an AI coworker, and a deterministic editor complete a document edit under a direct grant. A reviewer can trace the result back to the original request and the authority check.

## Scope

Have the runtime resolve the target and evaluate the existing RBel scope rule before dispatching the editor. Record the caller, designated actor, action, and target on the invocation. Record which grant the runtime evaluated, the verdict, and the resulting outcome. Use disposable files for both attempts. [Authority example](../examples/document-edit/authority.rbel.md) · [Illustrative traces](../examples/document-edit/trace.md)

## Verification

After [RBel document checking](../../rbel-document-checking/INTENT.md) passes the authority example, run both attempts under the same grant. Verify that the allowed attempt returns the Room 3 to Room 4 diff. Verify that the denied attempt records the target mismatch before dispatch and leaves the second file byte-for-byte unchanged.
