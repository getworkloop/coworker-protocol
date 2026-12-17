# Computed macro operator operand revision regression

These are behavior checks using existing binaries. No builds or performance measurements were run.

Both fixtures construct one private closure whose computed operator rewrites the original argument spine only on its first invocation. That first invocation must use the operands captured before the operator ran. Later invocations must use the rewritten operands. The expected sequence is `(old new)`.

The normal-macro fixture selects canonical `and`. Clean main reports `(old new)`, while the old strict normal-macro cache candidate reports `(old old)`. The static-macro fixture selects canonical `quote`. Both existing binaries report `(old old)`, exposing the underlying static-cache bug on clean main as well.

The final explicit error primitive intentionally reports the result through stderr and exits with status 1. This is the expected diagnostic exit for these fixtures. Empty stdout and raw stderr are preserved separately. `runs.json` records each exact command, executable digest, and exit code.

Run either fixture by passing its absolute path as the sole argument to an RBel binary. The files use private runtime code and local values only. They do not call providers or write application data.

The fix must retain the operand-capture revision across computed-operator evaluation. If that revision changed, the current activation invokes the selected macro on its captured operands without reading or writing an expansion cache. A later quiet activation can cache normally. Transformer-start revision handling remains unchanged.

Captured stdout/stderr and test output keep their original whitespace; directory-local attributes exclude those raw text captures from whitespace lint.
