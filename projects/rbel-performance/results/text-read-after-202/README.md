# Text reads after PR #202

Pinned merged main `00bfd4d` and rebuilt its native PGO binary. The first five checked samples per workload had medians 2.912 ms for one byte, 1,935.602 ms for 616 bytes, 5,551.065 ms for 2,048 bytes, and 733.885 ms for JSON decode. The 616-byte samples ranged from 1,606 to 2,943 ms. A separate multi-core native test suite and a compiler build overlapped these measurements, so these results are a contention diagnostic, not a clean comparison to earlier runs.

Five baseline-against-baseline pairs of the checked 616-byte read had absolute paired differences of 2.25%, 11.54%, 4.40%, 10.26%, and 3.71%; values fell from about 815 ms to 540 ms across the cohort. One retry under continuing contention had differences of 0.91%, 22.33%, 3.56%, 20.78%, and 1.95%, with reads between 1,342 and 1,788 ms. This is too unstable to evaluate changes with expected single-digit gains. No runtime candidate was tested or retained on this baseline.

When competing CPU-intensive work finishes, rebuild or verify the merged binary, establish a new A/A noise floor, and profile the original checked reads before selecting the next candidate. Raw results and runners are included in this directory.
