<!-- benchmark-host-text: benchmark-fixtures/host-text-review.md -->

# Rust host text delivery

Run with `rbel --benchmark areas/rbel/benchmark-host-text.rbel.md`. The Rust
host passes the review fixture through one warm RBel evaluator as a single
value and as UTF-8 chunks. The benchmark reports first-chunk and total stream
time for each paired sample. [Method and baseline](../../areas/performance/projects/rbel-performance/results/host-text-2026-12-08/README.md)
