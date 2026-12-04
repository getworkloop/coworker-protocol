# Compiler lookup budget and cyclic global bindings

The indexed lookup investigation exercised a deliberately malformed internal environment. The test replaced the live globe with a one-cell cyclic binding list, then looked up a missing symbol with the original shared 512-cell fuel. The focused candidate suite stalled in this fixture.

A separate test binary built from merged `2eaf829` reproduced the stall with the original generated lookup. The original lookup and a direct call to format the budget symbol each exceeded a ten-second watchdog. Running the original lookup with the evaluator's existing formatting guard returned `public-plan-lookup-budget` within the watchdog. This isolates the stall to formatting after the bounded lookup abort. [Probe code](baseline-corrupt-globe-tests.rs) · [Raw statuses and output](baseline-corrupt-probes/summary.json)

The compiler's private budget failures fall back to the evaluator through an internal result. Frozen candidate `695e192` emits that result directly for the static budget tags in the speculative public and region planners. This keeps ordinary Bel error formatting on the existing path. The generated diff shows changes to the three internal budget branches and a test-only helper table. [Generated diff](fix/generated.diff)

The exact cyclic-current-globe lookup with the normal formatter configuration passed in the candidate. Three more focused tests covered normal lookup behavior, nested region budget propagation and exactly-once ordinary and compiled error formatting. One correctness replay completed with all four submitted source and rendered-output phases matching the clean control and zero provider calls. [Focused checks](fix/focused/) · [Original workflow replay](fix/workflow.json)

## Full verification

Frozen `695e192` passed all 192 native tests and all nine selected Wasm groups. Five alternating benchmark pairs passed all 640 expectations across the 64 official document cases. Every previously met latency target stayed met. Integer sort initially measured 2.333 → 2.583 µs with overlapping ranges. A single separate pair of the full root document increased only that case's scratch call count to 10,000. It measured 1.868 → 1.809 µs and passed all 108 expectations. [Original benchmark samples](confirmation/document-confirmation/) · [Longer sort diagnostic](confirmation/sort-diagnostic/)

One excluded priming pair and five measured PTY pairs completed without provider calls. All twelve runs matched the original source and rendered output exactly. Native startup was 21 → 21 ms, adventure load 18,814 → 18,741 ms, bell 249 → 248 ms, and exit 275 → 275 ms. All ranges overlapped. These results verify the correctness fix with the existing latency guardrails. [Raw PTY pairs](confirmation/real-confirmation/) · [Independent audit](confirmation/independent-audit.json)
