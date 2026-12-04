# Prepared one-layer public withs experiment

Status: source and focused tests prepared only. NOT BUILT OR RUN. No timing, baseline figure, publication, branch mutation, or tracked worktree edit. CPU remains reserved for predicate_timer. Base is the actual origin/main 2eaf829f5fdbd2675e62767e5400e5f902635aa9 (see design-metadata.json for authoritative full hash). The archive does not contain append PR68.

## Narrow runtime change

Two runtime files: areas/rbel/bootstrap-io.bel and coworkers/rbel-bootstrap/library.rs. Protected PG sources remain byte-identical. No new Rust runtime algorithm or macro cache is added.

Snapshot the exact existing public withs alongside existing canonical macro snapshots. Add withs to Library DEPENDENCIES, which both checks its live identity/dependency closure and contributes reachable values to protect_snapshot's existing final graph walk. Add one canonical-expansion branch and include that snapshot in the existing applym gate. No scheduling/location guard is weakened; car m must be nil, args proper, existing full dependency/source guards valid, and ordinary_stack must pass (it already allows lock/err).

When there is no macro argument, decline. When bindings are nil, emit a new do expression whose body spine is freshly copied, preserving operand objects. When bindings are a pair and their first cdr is nil or a pair, emit exactly one let wrapping a recursive withs. This admits the existing odd singleton behavior: missing initializer becomes nil. The recursive withs keeps the original cddr object. It does not traverse or validate the remaining bindings early. Atomic payloads or first dotted tails decline before initializer/body effects. Body spine copying uses the existing two-pass tail-recursive helper and shared operand objects.

This mirrors PG withs one layer at a time. Generated let/do/withs names remain ordinary live names in the caller environment. Rebinding/shadowing, helper/source mutation, dynamic bindings other than the existing standard slots, queued processes, and location-sensitive evaluation retain the original fallback semantics. Later initializers run only after prior binding evaluation, including helper replacements made by earlier initializers.

## Prepared focused checks (unexecuted)

- Existing canonical reference toggle now also clears the new snapshot; existing root-rebinding guard test now includes withs.
- Proper sequential bindings, nil body/bindings, odd singleton, ordinary lock/err, lexical recursive withs/let/do, dynamic withs, and a global withs replacement performed by an earlier initializer.
- Atomic/first-dotted/later-dotted binding payloads compare exact nonlocal error results against the reference and check whether the first initializer effect occurred.
- Cyclic remaining binding payload with an immediate first-initializer nonlocal escape, in candidate/reference modes. No eager remaining-payload walk is permitted.
- Direct non-fallback-only proof checks canonical-expansion admission with concrete ordinary lock/err stack frames, exact generated one-layer shape, and actual applym with nil queued processes. It asserts the expander returns a non-nil answer; parity alone is insufficient. Malformed/missing prefix shapes must return nil.
- Fresh generated body spines, original operand identity, remaining binding object identity, and mutation of one generated body spine leaving source/repeated expansion unaffected.

These are prepared tests, not passing-test claims. Any fixture expectation discovered to be wrong must first be checked against unmodified reference; retain discovery output rather than silently weakening a semantic assertion.

## Predefined measurement plan (not executed)

Primary: exact official loaded-two-writes-withs-dynamic in areas/rbel/benchmark.rbel.md (three sequential bindings, effectful writes/read, dynamic lock/err, calls=100 and expected (gm ready) unchanged). Secondary: exact official pure-loaded-withs-dynamic (calls=100, same wrappers and expected (gm gm gm)). No numeric figures are selected by this preparation. After focused correctness and component screens, both original real moves, all source/output/parity checks, and the existing regression protocol remain required. No measurements may overlap CPU builds/tests or predicate_timer's reserved work.

candidate.patch includes the two files' complete scratch diff and focused tests relative to origin/main. The full archive remains scratch. Production admission, build, and timing require the parent's next direction.
