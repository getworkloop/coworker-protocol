# JSON string reader rebinding fix

On merged main `d9940f9a`, a custom escape handler can replace either string
reader during a read. The optimized path had checked bindings only at entry and
could subsequently pass an extra argument to a replacement. Prepare and reuse the
control table only when the escape handler is also the original function. With
a custom escape handler, use the ordinary one-argument calls throughout.

Both examples in `regression.rbel.md` passed: one replaces the character reader
inside the escape handler, and the other replaces the control-character reader.
The 16 previously recorded JSON correctness probes passed as well
(`correctness.txt`). A native runtime built from the same main runtime sources
loaded the candidate document before each check.

The initial five pairs in `pairs.txt` used an older runtime-equivalent executable
and separate document trees before the startup-image certificate update; retain
them as provisional evidence. The final five alternating pairs in
`cert-pairs.txt` used optimized native executables built separately from clean
main `d9940f9a` and the fix, each with a matching startup-image certificate.
The baseline median was 329.106 ms (317.530–517.797); the fix median was
323.840 ms (320.699–328.946), with a median paired change of -1.6%. All
complete decoded values passed. Other builds were active, so these are focused
measurements rather than an isolated performance comparison.

The final certified build also passed both new regression probes, the 16
existing JSON checks, nine native printer tests, and the printer and checked
REPL benchmark examples. The compiler output reports
`CANONICAL_PRS_IMAGE_SOURCES: bool = true`.

Run the focused checks with:

```sh
direnv exec . ./coworkers/bin/rbel --benchmark projects/rbel-performance/results/json-binding-fix-2026-12-10/regression.rbel.md
direnv exec . ./coworkers/bin/rbel --benchmark areas/rbel/benchmark-json-decode.rbel.md
```
