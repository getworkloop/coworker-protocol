# RBel benchmarks with a target of 10 ms

Run this tier with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 10ms`.
This tier includes a warm, 2 KiB text-file read.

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
