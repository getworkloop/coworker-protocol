# Original private whole-count legs — prepared only

Source revision: merged 2eaf829. The source/ directory is a disposable git archive of that revision. Intended existing binary: /tmp/rbel-len-source-replay/rbel, runtime equivalent to that main. No benchmark, test or build has been run for this fixture. The parent must release the serial CPU slot before running it. No tracked file or runtime change was made.

The original definition being decomposed is:

```bel
(def rbel/whole-count (n)
  (let u (cadr (caddr n))
    (and (rbel/finite-spine u u) (proper u) (all [id _ t] u)
         (= n (litnum (list '+ u i1))) (list u))))
```

prepare.py generates legs.rbel.md and its archive-relative copy under source/areas/rbel. There are sixteen cases: eight operations for each original input 5 and 18. All use the existing timing=closure harness, calls=100. The callable and all data are prepared before the clock; the complete expected boolean or value is checked once outside timing before the operation batch. No globals are rebound or mutated.

For each canonical n:

1. Original rbel/whole-count(n), expecting the one-element list containing its unary count.
2. Original numerator extraction `(cadr (caddr n))`, expecting the full unary list.
3. Original `(rbel/finite-spine u u)`, passing the SAME unary spine as both arguments, expecting t.
4. Original `(proper u)`, expecting t.
5. Original `(all [id _ t] u)`, constructing the callback inside each timed invocation, expecting t.
6. The same all call with its original `[id _ t]` callback prepared before the clock, expecting t.
7. Original reconstruction `(litnum (list '+ u i1))` inside each timed invocation, expecting the complete canonical number.
8. Private structural `=` on the actual input and an already prepared reconstruction from that exact input's u, expecting t.

The n/u lexical captures are preserved. The inline callback is created in that n/u scope. In the prepared control, the callback is created before its own binding is added, so the callback also captures the original n/u scope rather than a different empty environment. A zero-argument timed closure avoids repeating numerator extraction in the individual leg probes. The extraction and original composite controls keep that difference explicit.

For the equality probe, the reconstruction uses the actual input's extracted numerator, existing private i1, and litnum's original default srzero. Preparation requires that input and reconstructed outer objects are distinct, the numerator is shared, the reconstructed denominator is i1, and its imaginary part is srzero. These assertions occur outside timing. This avoids the misleading alternative of comparing independently allocated, structurally equal numerator lists or comparing a number with itself.

All expected numbers and lists use complete canonical forms, avoiding the Rust benchmark reader's numeric-shorthand issue. The existing reader explicitly expands the bracket callback syntax into its normal fn form. No operand or expected-result normalization occurs inside the clock.

The individual checks do not conditionally skip after earlier checks; each receives the same independently prepared valid input. The composite preserves the original short-circuit order and return shape. These are inclusive operation timings with different entry wrappers, not exact additive self-times. No cached-number assumption or replacement validator has been proposed or implemented.

After CPU-slot authorization, from a trusted checkout:

```sh
direnv exec . sh -c 'cd /tmp/rbel-whole-count-legs/source && exec python3 /tmp/rbel-whole-count-legs/run.py'
```

run.py will write metadata, three complete stdout/stderr samples, samples.json and summary.tsv. It stops on the first failed expectation and retains that failure. The runner has NOT been executed. Its metadata and timings therefore do not yet exist; no behavioral or performance claim is made.

## Executed diagnostic

Three serial samples completed through the documented direnv command; all 16 expected results passed per sample. No fixture corrections. See metadata.json, sample-{1,2,3}.stdout.txt/stderr.txt, samples.json and summary.tsv. The direnv wrapper reported sandbox-denied refresh of its helper then explicitly used the cached dev shell; the benchmark runner succeeded. Equality dominates: input 5 equality median 0.321903ms (0.321144–0.328303), composite 0.341534ms; input 18 equality 0.565710ms (0.564897–0.569403), composite 0.593957ms. These inclusive probes have different entry wrappers and are not additive self-times. Both callback controls are effectively equal; no callback-construction bottleneck is demonstrated. No production change or optimization selected.
