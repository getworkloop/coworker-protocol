# RBel in Python: tactical Intent

## Purpose

Provide a reusable Python host for the RBel VM and use it to embed the Coworker Runtime ([[CWR]]).

## Desired outcome

A Python program can bind host callbacks, handle missing services and use both CWR model adapters.

## Context

The [integration intent](python-integration.strategic.intent.md) covers Python and Rust hosts. The standalone Rust host provides a second way to check the same adapters.

## Constraints

Keep provider-specific model operations in CWR and expose only the services the host supplies.

## Values

When two adapters need similar behavior, favor a shared host callback if it also works for a Python program that never calls a model.

## Risk Tolerance

Use local callbacks to explore failure cases. Keep real provider calls within the host’s granted services and limits.

## Escalation Conditions

Follow the [integration intent](python-integration.strategic.intent.md#escalation-conditions) if an adapter appears to require a change to the VM or the boundary between RBel and CWR.

## Measures

- Test callback success, missing bindings, and host errors.
- Exercise the Python CWR interface and both adapters, including real model calls.
- Verify the standalone Rust host against each adapter.
- Record runtime and provider limitations.

## Activation

Use this intent for the Python embedding and its CWR callbacks.

## Revalidation

Recheck when the host interface or either model adapter changes.

## Deactivation

This assignment ends when both adapters and the callback failure cases have been checked and limitations recorded.

## Appendix

[Python host](rbel_host.py) · [Embedding tests](test_embedding.py)
