# RBel development environment

## Working agreement

The first development checkpoint is simple. Run `coworkers/bin/rbel` from the repository and observe output on stdout. Document scanning comes later.

`coworkers/bin/rbel` gives contributors one repository-local command to build their workflow around as the Rust bootstrap and Bel code evolve. Nix will describe the development toolchain. The repository’s `.envrc` loads the Nix shell and adds `coworkers/bin/` to `PATH`, so contributors can invoke `rbel` directly.

## Why this setup

The proposed goal is for two coworkers starting from the same checkout to use the same toolchain and reproduce the same result. Nix gives us a place to declare and pin the inputs that affect the build. Direnv makes that environment convenient to enter during ordinary development. The checked-in command gives us the same way to exercise RBel from a terminal or a verification script.

## First verification

From a fresh checkout with Nix and direnv available, enter the project environment and run `coworkers/bin/rbel`. Confirm that it exits successfully and writes the expected text to stdout. The exact toolchain and setup commands will follow from the environment we agree to support.
