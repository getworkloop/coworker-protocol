# Isolate the traversal changes

The first standalone extraction at 94c7a40c used a helper
from the rejected branch experiment. The Studio build failed
with E0599. The reference build stopped before sampling.
Revision 1df59692 moved the eligibility checks into the bridge.
On the Studio, tree 54424901 gained 37.63% in five wins.
The median moved from 610.985 to 381.075 ms on the complete
checked response. [Control](direct-noise.jsonl) and
[screen](direct-trial.jsonl). Discovery used standard builds
of the 07ff4846 runtime and the standalone change.

On the reference Mac the retry after 37ae742a hit a different
case in the same micro document. Five-character concatenation
was 10.40% slower with 916 ns added against the frozen base.
Stop before the primary. Keep the [blocked report](failed.md)
and all ten [original pairs](failed.jsonl). That decision stands.

## Component comparisons on the reference Mac

Use the pinned native PGO build for each arm. Run the complete
original micro document for ten groups of three alternating
pairs with reversed path assignments. The entries below give
paired slowdown and added ns per operation. The linked files
contain all 30 pairs for the three cases of interest. Check
every sibling and retain the [hashes of the complete inputs
and raw records](provenance.json). Results are diagnostic.

- `base213` is frozen 31fdaf43. `base215` is 07ff4846.
- `verify217b` is the blocked 1df59692 binary.
- `isolscan` adds only base.rs and character_guard.rs to 07ff4846.
- `isolbel` adds only the complementary five runtime files.
- `isolbounded` is the combined patch with a 128-row limit.

| Comparison | Concatenate 5 | Concatenate 25 | Print request ID |
| --- | ---: | ---: | ---: |
| [base213 to base215](base213-base215.jsonl) | +3.84% / +354.5 | +3.57% / +1166.5 | +2.86% / +2312.5 |
| [base215 to verify217b](base215-verify217b.jsonl) | +0.22% / +21.0 | +4.36% / +1458.5 | -0.38% / -313.0 |
| [base213 to verify217b](base213-verify217b.jsonl) | +3.21% / +291.5 | +1.17% / +396.0 | +1.08% / +833.5 |
| [base213 to base213](base213-base213.jsonl) | -0.45% / -41.5 | +1.46% / +478.5 | -2.50% / -1999.5 |
| [base213 to isolscan](base213-isolscan.jsonl) | +1.13% / +103.5 | +1.00% / +334.0 | +0.48% / +374.5 |
| [base213 to isolbel](base213-isolbel.jsonl) | +2.26% / +208.0 | +3.14% / +1021.5 | +3.19% / +2479.0 |
| [base213 to isolbounded](base213-isolbounded.jsonl) | +3.21% / +291.5 | +3.58% / +1188.0 | -2.32% / -1833.0 |

The two individual changes and their initial combination
did not reproduce a material failure. Require a fresh
ordinary precheck before proceeding to full acceptance.

## Public first-row hit

Prepare the [table and checked expression](first-hit.txt) once.
The first row carries a compact value. Time the public lookup
and the identity check. Use 100 calls through 128 rows and
ten calls at 1,000. Each row below uses ten fresh reversed
pairs after five control and five screening pairs. The Studio
measures 1df59692. The reference measures the bounded version.
The table gives microseconds per call and paired changes.
These public calls can take different paths. An independent
eligibility test checks a direct hit at 128 rows, rejection at
129 rows and the public fallback returning the identical row.

| Host | Rows | Main µs | Trial µs | Slowdown | Added ns |
| --- | ---: | ---: | ---: | ---: | ---: |
| [studio](#public-first-row-hit) | 1 | 0.932 | 0.858 | -8.04% | -75.0 |
| [studio](#public-first-row-hit) | 16 | 2.544 | 1.005 | -60.39% | -1542.0 |
| [studio](#public-first-row-hit) | 128 | 13.558 | 1.723 | -87.22% | -11822.0 |
| [studio](#public-first-row-hit) | 1000 | 26.977 | 3.492 | -87.03% | -23479.5 |
| [reference](#public-first-row-hit) | 1 | 0.628 | 0.565 | -8.24% | -50.5 |
| [reference](#public-first-row-hit) | 16 | 1.534 | 0.684 | -55.35% | -846.5 |
| [reference](#public-first-row-hit) | 128 | 7.442 | 1.311 | -82.51% | -6141.0 |
| [reference](#public-first-row-hit) | 1000 | 15.190 | 3.129 | -79.19% | -11989.0 |

Studio [control](studio-control.jsonl), [screen](studio-screen.jsonl)
and [repeat](studio-repeat.jsonl). Reference [control](reference-control.jsonl),
[screen](reference-screen.jsonl) and [repeat](reference-repeat.jsonl).

An initial 100,000-row setup with repeated append was stopped
before a sample. Using a flat quoted tail of 99,999 singleton
rows gave one [control](deep-control.jsonl) and one
[screening pair](deep-screen.jsonl) at ten calls on the Studio.
This is a scaling check only. The private helper still had an
unbounded admission walk, so cap it even when the key matches
the first row. Keep the explicit-predicate path unchanged.

## Remeasure the limited change

The M4 Max passed 32 focused checks including the new boundary
and mutation cases. Five-character concatenation changed by
+3.21% and +291.5 ns compared with the frozen build in
the grouped check. The first-row case with 1,000 rows changed
by -79.19% versus main. On the complete schema-checked response
the limited traversal gained 35.30% with 5 wins out of five,
from 368.328 to 236.685 ms. This is a
[screen](limited-trial.jsonl) with separate [controls](limited-noise.jsonl).
Keep the subsequent full verification independent.
