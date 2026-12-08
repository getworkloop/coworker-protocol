# Larger RBel text-file read benchmark

Run both file-read cases with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh read-text`.

## Larger text file read

Read a 2048-byte ASCII fixture with `std/io/read-text` in an initialized
evaluator. The timer includes opening, reading, constructing the complete
string, and closing the file. The fixture already exists, and the runner
checks the full returned string before timing. Repeated samples generally use
the OS file cache; this is not a cold-storage measurement.

```rbel id=read-text-large-2048 example
(std/io/read-text "areas/rbel/benchmark-fixtures/read-text-large.txt")
=> "Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 0123456789.
Text file benchmark with ordinary ASCII words, spaces, and numbers 012345"
```
