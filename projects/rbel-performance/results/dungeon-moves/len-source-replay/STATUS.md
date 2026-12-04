# Original-source len replay screen

Current branch is based on merged dca1e8a, runtime equivalent to the supplied frozen /tmp/rbel-core-fix-18d5eb1/rbel. Candidate binary/tests and evidence are beside this file. Production change is only len membership in FUNCTIONS and SUPPORT; all other source changes are eleven focused semantic tests in library.rs. Protected PG/RBel documents are unchanged. No Rust length algorithm or native len plan.

All eleven focused tests pass, including same-evaluator actual-public-zero and alias identity, nonzero freshness vs target-removed reference, transitive helper rebind guards, nonlocal raw error payload parity, dynamic and lexical helper shadowing, queued-worker binding order, cyclic spine repaired by queued worker and cyclic element in finite spine. Initial failed test runs are preserved: returning error handlers looped on improper inputs in the frozen baseline too, so error tests correctly use nonlocal handlers; private fu scheduling harness was corrected to runtime_form with the actual public len descriptor. No production fix was needed for these fixture corrections.

Five alternating AB/BA official primary pairs pass all original expectations: median baseline56.879150ms, candidate8.155933ms,85.660944% reduction. This clears10% improvement and still misses1ms. Exact official expression, prepared8-symbol input,10-call batching and canonical8 expected result are preserved in primary.rbel.md. Three alternating controls also pass: empty0.412295→0.137595ms;32items229.889058→31.882479ms;32dynamic234.734817→31.966563ms.

CPUslot released after controls. Full188 native tests, Wasm, allbench and realfive have NOT run pending parent checkpoint decision. No commits or experiment-log edits.
