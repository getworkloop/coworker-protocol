# Evaluator execution checks

The reference inventory distinguishes the private evaluator from the public
library. These checks use the restored evaluator's runtime bindings; a public
binding with the same name is not evidence for a private helper. The tests
below exercise a working path and selected failures. They are not exhaustive
proofs of every input, scheduling interleaving, or interpreter branch.

| Private definitions | Checked path |
| --- | --- |
| `all`, `some`, `reduce`, `cons`, `append`, `snoc`, `list`, `map`, `=` | `eval::evaluator_foundation_and_future_frames_return_reference_values` calls the actual runtime bindings and checks returned values, including negative predicates and unequal trees. |
| `bel`, `literal`, `variable`, `ev`, `vref`, `lookup`, `binding`, `inwhere` | `eval::evaluator_helpers_are_reached_with_checked_results` wraps each selected live binding and checks both invocation and the result of the private `bel`; the foundation check also distinguishes literal from variable values and checks dynamic lookup precedence. `bel` itself is invoked in each wrapper case. |
| `mev`, `sched`, `future-frame`, `fu`, `evmark` | The live-binding test checks `mev` and `sched`, including a scheduled thread. The foundation test checks future-frame identity and the `fut` and `bind` marker paths in `evmark`. `tests::fu_preserves_the_frame_marker_and_lexical_capture` checks `fu`; the scheduling runtime block in `areas/rbel/tests.rbel.md` checks queued threads and `lock`. |
| `form`, `if2`, `dyn2`, `evcall`, `evcall2`, `applym`, `applyf`, `applylit`, `applyprim` | The foundation test registers and invokes a new evaluator form. The live-binding test checks branches, dynamic binding, ordinary and macro calls, and primitive dispatch with asserted results. |
| `okenv`, `okstack`, `okparms`, `oktoparm`, `applyclo`, `pass`, `typecheck`, `destructure` | The live-binding test checks closure application, optional and destructured arguments, typed arguments, and selected invalid-argument cases. The foundation test checks valid and malformed environments, stacks, and optional patterns. The runtime blocks in `areas/rbel/tests.rbel.md` check live replacement of validators and binding handlers and scheduling during destructuring. |
| `sigerr`, `applycont`, `protected` | The live-binding test checks a handled arity error, successful and invalid continuation calls, and cleanup through a nonlocal exit. |
| `bquote` | The foundation test checks expansion with an interpolated value. |

The seven reference special-form registrations (`quote`, `if`, `where`,
`dyn`, `after`, `ccc`, and `thread`) are checked for presence in
`eval::restored_image_has_reference_evaluator_bindings`. Their behavior is
exercised by `tests::bel_language_examples` and the focused nested-evaluator,
custom-location, and scheduling checks in `check-library.py` and
`areas/rbel/tests.rbel.md`.

The live-binding test resets its marker after installing each forwarding
wrapper, then requires the private helper to be reached and the result to
match. This deliberately exercises live dispatch, which can take a slower path
than an unmodified optimized evaluator. The other tests and the native and Wasm
reference checks cover ordinary execution. `literal` and `variable` have both
private and public installations; the private bindings are exercised here.
