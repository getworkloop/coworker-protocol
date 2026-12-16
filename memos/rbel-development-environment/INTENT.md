# RBel development environment memo intent

## Purpose

Explain why we use Nix, direnv, and `coworkers/bin/rbel`, and agree on what a coworker should be able to reproduce from a fresh checkout. Use the first stdout checkpoint to test that agreement.

## Current State

The repository has a pinned Nix flake, a direnv configuration, and a repository-local launcher that prints the Hello World greeting.

## End State

Two coworkers starting from the same checkout can enter the documented development environment and reproduce the same launcher output with the same toolchain.

## Constraints

Use the checked-in toolchain configuration and the repository launcher for the reproducibility check.

## Tradeoffs

Prioritize reproducible setup and the smallest runnable checkpoint while document scanning is still under development.

## Judgement Guidance

Use the environment README for the working agreement. Keep setup instructions grounded in commands a coworker can run from a fresh checkout.

## Escalation Conditions

Raise tooling or platform requirements that would materially change who can reproduce the checkpoint.

## Verification Steps

From a fresh checkout with Nix and direnv available, enter the development environment and run `coworkers/bin/rbel`. Confirm it exits successfully and prints `hi` to stdout.

## Activation / Revalidation

Use this intent when changing development setup. Revisit it when the pinned toolchain, supported platforms, or first verification command changes.

## Appendix

- [Workspace intent](../../INTENT.protected.rbel.md)
- [Development environment agreement](README.md)
- [RBel CLI intent](../../coworkers/rbel-bootstrap/INTENT.md)
