# Maintaining RBel’s compiler source hashes

RBel compiles selected bundled Bel routines at build time. The compiler
uses audited assumptions about quotation, equality, and bootstrap
macros. Its `REFERENCE_SOURCES` table pins the SHA-256 hashes of three
complete files. Other dependencies have individual form checks. A hash
mismatch produces an empty table of compiled routines, and the build
continues with the interpreter. The runtime separately checks live
bindings and dependency revisions before using compiled code.
[Compiler source checks](../coworkers/rbel-bootstrap/compile_bel.py)

The commit that exposed `get` and `find` changed two fence directives in
`bel.rbel.md` from `runtime` to `bootstrap`. Their function bodies stayed
the same. The whole-file pin still changed, and the checked 256-example
REPL benchmark took 233 ms in a smoke run with the interpreter fallback.
[Checked REPL benchmark](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/rbel-performance/results/repl-latency/runtime/README.md)

## When a pinned file changes

1. Review the source diff against the revision the compiler previously accepted. Check whether changed definitions or loading directives affect the compiler’s assumptions.
2. If those assumptions still hold, compute the new hash from the exact file bytes and update its entry in `REFERENCE_SOURCES`.
3. Generate the compiler output and confirm it contains the expected compiled routine. Run the native checks and the checked REPL benchmark to verify behavior and catch an unexpected fallback.

Run these commands from the repository root to check the hash and generated code for `bel.rbel.md`.

```sh
shasum -a 256 areas/rbel/bel.rbel.md
generated=$(mktemp)
direnv exec . python3 -I coworkers/rbel-bootstrap/compile_bel.py "$generated"
rg -n '^fn rbel_constant_result\(' "$generated"
rm -f "$generated"
```

The generator can exit successfully with an empty table. The search
checks for compiled output directly. The benchmark then checks that the
launcher actually uses it.
