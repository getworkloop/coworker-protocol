# RBel CI

Continuous Integration ([[CI]]) is how we ensure that as we make changes to RBel don't break users downstream. Our priorities are pretty simple:

1. Make sure things that ship aren't broken.
2. Make sure CI doesn't get in the way of shipping.

## Environment

We define our environment using Nix primarily so we can maintain a locked, trusted build environment irrespective of where our code runs. We use our familiar RBel to build up the Nixfile here, rather than maintain it on its own.

### Inputs

Nixpkgs provides the packages in our environment. The Rust overlay provides
the Rust toolchain and uses the same Nixpkgs input as the rest of the flake.
Nix records the resolved revisions in `flake.lock`.

```rbel code=flake-inputs
(set ci/inputs
  '((nixpkgs
      ((url "github:NixOS/nixpkgs/nixos-unstable")))
    (rust-overlay
      ((url "github:oxalica/rust-overlay")
       (inputs ((nixpkgs ((follows nixpkgs)))))))))
```

Each input has a URL. The overlay's Nixpkgs input follows the one named
`nixpkgs` above.

```rbel example id=flake-inputs
(std/field (std/field ci/inputs 'nixpkgs) 'url)
=> "github:NixOS/nixpkgs/nixos-unstable"

(std/field (std/field ci/inputs 'rust-overlay) 'url)
=> "github:oxalica/rust-overlay"

(withs (overlay (std/field ci/inputs 'rust-overlay)
        inputs (std/field overlay 'inputs)
        nixpkgs (std/field inputs 'nixpkgs))
  (std/field nixpkgs 'follows))
=> nixpkgs
```

### Tools

The development environment already uses Rust, Wasmtime, Python, and ripgrep.
We start with the same tools for CI.

```rbel code=environment-tools
(set ci/tools '(rust wasmtime python3 ripgrep))
```

## Checks

## Jobs

## Workflow

## Merge requirements
