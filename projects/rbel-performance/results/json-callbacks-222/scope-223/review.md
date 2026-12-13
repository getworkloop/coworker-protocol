# Caller scope and shared list helpers on 5657b32

Reject this head. A callback that finishes through the private list
primitive can have a macro in a later future. It evaluates returned
syntax in the preceding callee's scope. The shortcut returned
`unbound symbol: name` where normal evaluation returned `list`.
Retain the original caller for this case. A closure returning the
symbol `arguments` must also see `(a value)` in this test. A guard
on the projection alone left three older paths broken. On clean #222
the writing, supplied and plain examples all missed `name`. The same
stack check now leaves them with the original evaluator. Test stack
index reuse before and after changing the future in place.

Direct comparisons on #222 also showed missed private lookups in
`append`, `list`, `some` and `reduce`. The fifth revision repaired
the last two. After repairing the other two directly, a generated
reader helper could still miss the same lookups through inlined list
construction. Keep the [original and changed outcomes](private.txt).
For the two calls in each row, false at the first position can mean
the call before the write was deliberately omitted (`cross=true`).
The second position always records the result after a real write.
For a performed call, true means the expected non-nil value or the
original input identity, false means nil.

## Measurements retained

All three repository jobs, 112 preflight checks, the normal native and
Wasm checks, 34 additional expressions and the complete Wasm response
passed. The [M4 Max report](report.md) covers A/A, screening and ten
fresh pairs on AC. Paired gain was 11.615% (11.505 ms) with ten wins.
The schema medians were 99.648 and 88.622 ms. Plain gained 12.18%
and notification 3.83%. The full [suite](suite.txt) had no new
misses. Correctness took 89.01 s against 88.52 s on #222.

The initial precheck and the document repeat against frozen #213 added
187 and 188.5 ns to one first-row lookup. The repeat added 23.83%.
The [caller](callers/base213/repeat-totals.json) saved 380 µs over
8,000 first-row lookups and 336 µs for the last row. Against #222,
the same calls added 92 µs (+4.42%) and 60 µs (+2.45%). No material
regression in 34 repeated callers per reference. Captured fallback
and supplied branch calls saved 208 and 256 µs per 8,000 calls against
#213 and 224 and 196 µs against #222. [Both executable path lengths](locations)
also showed gains for those two closures. These samples are retained
as rejected evidence and cannot certify a replacement head.
