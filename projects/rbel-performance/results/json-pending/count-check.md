# Supplemental large count check

The compiled public first operation with count 600 returns (a b)
on a two-element list and reports expected a pair on a dotted
list. Native baseline 1c0f33b3, candidate 8d4993c5 and the candidate
Wasm build matched on the result and the caught error as recorded
in the [acceptance comparison](README.md).

On the Studio, extra direct CLI checks with RBEL_AOT_DISABLE=1
did not complete in 24 seconds. The same two calls were still
incomplete at 120 seconds on a separate attempt. To isolate input
reading, use the following temporary test at the end of
coworkers/rbel-bootstrap/base.rs on each revision. Build the test
executable with the repository script, --test and the pinned
development environment, and use the filter prepared_six_hundred
with --nocapture. Both compiled test binaries passed. Both binaries
with RBEL_AOT_DISABLE=1 reached the first list evaluation and did
not finish in 150 seconds. This optional interpreted comparison
is inconclusive. No timed or interrupted output from this probe
is included in the benchmark results.

```rust
#[cfg(all(test, rbel_startup_images))]
#[test]
fn prepared_six_hundred_obeys_public_first_and_pair_errors() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    e.protect_bundled_compiler();
    let unit = || list([symbol("t")]);
    let count = list([symbol("lit"), symbol("num"),
        list([symbol("+"), list((0..600).map(|_| symbol("t"))), unit()]),
        list([symbol("+"), Value::Nil, unit()])]);
    assert_eq!(aot::whole_length(&count, 4096), Some(600));
    let form = |rows| list([symbol("first"), count.clone(), list([symbol("quote"), rows])]);
    eprintln!("Checking prepared proper list");
    let actual = e.evaluate_bel(form(list([symbol("a"),symbol("b")]))).unwrap();
    crate::assert_value(&actual, "(a b)");
    eprintln!("Checking prepared dotted list");
    let error = e.evaluate_bel(form(Value::pair(symbol("a"),symbol("b")))).err().unwrap();
    assert!(error.contains("expected a pair"), "unexpected error {error}");
}
```
