# Prepared checkpoint comparison routes

Three serial direnv samples on the unchanged merged 2eaf829 runtime. All twelve expectations passed in each sample. The prepared public calls and direct bridge use the same lock and returning error-handler frames. The direct bridge returns a singleton success, confirming admission. Inputs and call contexts are prepared outside the timer.

| Timed route | Binary ms | Ternary ms |
|---|---:|---:|
| Prepared public <= | 1.007251 | 1.513393 |
| Direct guarded bridge | 0.974143 | 1.489675 |
| Private whole-le | 0.975074 | 1.501353 |
| Prepared public rest-identity control | 0.276291 | 0.439389 |

Private whole-count took 0.344942 ms for 5 and 0.598490 ms for 18. The existing compiled checked-real-part took 0.001532 and 0.002361 ms on those same canonical operands with 64 steps of fuel. Its setup checks verify the original field identity. These are overlapping inclusive probe timings, so subtraction would not establish self-time.

Ordinary lock and err frames admit the bridge for both tested shapes. On these inputs the remaining numeric-path work is concentrated in value validation. This is evidence for reviewing whether the existing compiled Bel check can safely serve the private integer classifier, including canonical unit denominator, exact original numerator identity, live dependencies and fallback outside the admitted shape. No production optimization has been tested.
