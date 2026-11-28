# RBel CLI policy

## Running a document

`rbel <file>` evaluates the document's code blocks in order in one Bel environment and prints the results of its top-level expressions. `rbel check <file>` also evaluates example blocks in document order and reports their results.

A document can use the host operations supplied for that run. Describe the operations and the files or resources they can affect in the document before the run instructions. Examples that exercise file effects use fresh disposable files.

When a document illustrates a grant-based dispatch, Bel checks the same grant the trace records before issuing a dispatch instruction or recording a denial. The host carries out the dispatch and reports what happened. Record an edit as applied only after the editor confirms success.

## Check output

Report each example in document order on its own line. Show `✓` for a pass or `✗` for a failure, followed by the example label when available or its file and line, and its elapsed duration.

For a mismatch, show the expected and actual values directly below the result. For an evaluation error, show the diagnostic there.

End with the pass and fail counts and total elapsed duration. Exit nonzero when any example fails.

An example report with one mismatch looks like this.

```text
✓ example.rbel.md:20 (4 ms)
✗ example.rbel.md:26 (3 ms)
  Expected t
  Actual   nil
✓ example.rbel.md:32 (2 ms)
✓ example.rbel.md:38 (2 ms)

3 passed, 1 failed (13 ms total)
```
