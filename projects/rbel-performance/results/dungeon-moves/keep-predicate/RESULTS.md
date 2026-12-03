# Exact public rem predicate diagnostic

Disposable git archive of HEAD (revision 78996b2); repository sources unchanged. Runtime was rebuilt from scratch with the repository's cached direnv dev shell. All five measured samples ran serially, without the parent's benchmark process running.

Instrumentation starts when rbel/fast-library receives the actual public rem predicate descriptor, after actual keep has evaluated its argument. Selection matches parameters (_) and body (no (f _ x)) structurally, not a reconstructed wrapper. It saves the current public continuation stack identity, starts Instant, and stops at the first mev call with that identical stack. It reads car of mev's result stack: nil means comparator hit (row removed), non-nil means miss (retained). The saved stack is retained until return, so pointer reuse cannot produce a match. No continuation is added.

Each sample evaluates actual rem under dyn lock t and dyn err (fn (message) 'caught), with the same eight row list and key d. Captured comparator is (let f = (fn (x y) (f (car x) y))); direct is (fn (x y) (= (car x) y)). Each benchmark uses 100 calls, hence 100 removed hits and 700 retained misses. Expectations pass. Every sample reports pending false.

Times are milliseconds per predicate call, means within a sample. Outer rem time is diagnostic only and includes selection/aggregation overhead.

|Sample|Captured hit|Captured miss|Direct hit|Direct miss|
|---|---:|---:|---:|---:|
|1|0.997667|0.999444|0.436208|0.437386|
|2|0.998619|0.992624|0.430377|0.431293|
|3|0.998994|1.000922|0.437310|0.438770|
|4|0.974702|0.983031|0.434637|0.437910|
|5|0.983187|0.985920|0.433139|0.434794|
|Median|0.997667|0.992624|0.434637|0.437386|

The empty start/elapsed timer pair averages 15.03–16.06 ns across these runs (10,000 repetitions after each case). This is ~0.0015–0.0037% of the measured predicate durations. Hooks still execute during the timed predicate, so these are instrumented diagnostic durations, not an uninstrumented wall clock claim. Inclusive outer rem medians: captured 19.956069 ms, direct 15.467172 ms.

Reproduction from repository checkout (trusted direnv environment):

```sh
scratch=$(mktemp -d /tmp/rem-predicate-repro.XXXXXXXX)
git archive 78996b2 | tar -x -C "$scratch"
cp projects/rbel-performance/results/dungeon-moves/keep-predicate/profile.rbel.md "$scratch/profile.rbel.md"
patch -d "$scratch" -p1 < projects/rbel-performance/results/dungeon-moves/keep-predicate/instrumentation.patch
direnv exec . sh "$scratch/coworkers/rbel-bootstrap/build.sh" "$scratch/rbel"
for n in 1 2 3 4 5; do
  "$scratch/rbel" --benchmark "$scratch/profile.rbel.md" > "$scratch/sample-$n.txt" 2>&1
done
```

The scratch .envrc is untrusted, so direnv is intentionally invoked from the original trusted checkout, and invokes the scratch build script by absolute path. Sandbox denied refreshing the original .direnv reload helper; direnv explicitly used its cached dev shell. Build completed successfully.

instrumentation.patch is authoritative. Earlier instrument.py/public_instrument.py files are exploratory scripts and should not be used for reproduction.
