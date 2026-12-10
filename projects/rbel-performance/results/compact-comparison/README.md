# Compact equality prototype screen

`equality-prototype.json` records five alternating native pairs on the
0-micro suite against `b7825d6`. The candidate binary predates the fix to
variadic short-circuit behavior and the final test additions. No case met the
screen's repeatable greater-than-10% regression criterion; this is preliminary
evidence, not a performance confirmation of the current source.

The current equality source passed 371 native tests. A focused Wasm callback
and collection test passed. A focused optimization-disabled run was stopped
after more than three minutes without a result; parity remains unverified.
Compact ordering remains unsupported. A separate prototype that replaced
`bin<` made a normal 42 conversion exceed ten seconds and was not retained.
