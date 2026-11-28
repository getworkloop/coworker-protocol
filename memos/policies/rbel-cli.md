# RBel CLI policy

## Check output

Report each example in document order on its own line. Show `✓` for a pass or `✗` for a failure, followed by the example label when available or its file and line, and its elapsed duration.

For a mismatch, show the expected and actual values directly below the result. For an evaluation error, show the diagnostic there.

End with the pass and fail counts and total elapsed duration. Exit nonzero when any example fails.

An example report with one mismatch looks like this.

```text
✓ edit-scope.rbel.md:20 (4 ms)
✗ edit-scope.rbel.md:26 (3 ms)
  Expected t
  Actual   nil
✓ edit-scope.rbel.md:32 (2 ms)
✓ edit-scope.rbel.md:38 (2 ms)

3 passed, 1 failed (13 ms total)
```
