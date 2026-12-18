# Prepared Dungeon checkpoint read probes

Five samples on the unchanged merged 2eaf829 runtime through direnv. The fixture uses the same loaded graph as the official graph benchmarks and prepares inputs outside the timed region. It verifies the version and checkpoint are zero and the GM inbox is empty. The record checks use identity. The authorized read checks the complete envelope, and preparation separately verifies that it retains the expected field values by identity. All 12 expectations passed in each sample.

| Checkpoint-zero case under lock and err | Median ms | Range ms |
|---|---:|---:|
| Find inbox record | 1.291508 | 1.271000–1.299648 |
| Read inbox record | 1.333865 | 1.323831–1.379694 |
| Authorized read at latest | 7.318413 | 7.219679–7.478092 |
| Authorized read at explicit checkpoint | 7.318217 | 7.310996–7.450806 |
| Record version <= checkpoint | 0.912194 | 0.901373–0.977169 |
| Zero <= checkpoint <= latest | 1.209083 | 1.201765–1.247704 |

The approved read includes authorization, range validation and envelope construction. These measurements do not imply additive self-time for nested calls. The binary comparison without dynamic bindings measured 0.000735 ms on the same prepared zero operands. That is a path difference to investigate and does not estimate the live captured predicate's cost.

The original graph cases continue unchanged. Add the locked find, read, and authorized-read cases to the 1 ms tier. The nonzero checkpoint and exact captured predicate probes are separate diagnostics. No new runtime candidate has been tested.

The initial scratch document loader rejected the invocation document under its source policy. The separate accepted live PTY workflow completed with zero providers. Its original four phases match the uninstrumented control exactly. The added diagnostic phase printed record version 5, requested checkpoint 18 and latest checkpoint 18, and asserted 0 < version < checkpoint and checkpoint = latest. The failed load and exact later submission are both retained.

The separate nonzero cohort passed both expectations in all five samples. Version 5 <= checkpoint 18 took 1.379542 ms (1.369044–1.410592). The range check 0 <= 18 <= 18 took 1.923646 ms (1.906721–1.946210). Both are above 1 ms with the same lock and err bindings. Add both to the 1 ms root suite.

Five samples of the exact prepared captured find predicate, with the source four-field pattern, passed its matching and nonmatching expectations. The matching record took 0.965889 ms (0.961807–0.976363); the nonmatching record took 0.427065 ms (0.421656–0.435428) and short-circuits the checkpoint check. Both use the same checkpoint-zero graph and dynamic bindings. Both meet 1 ms, so keep these as decomposition evidence. Do not subtract the standalone comparison timing to assign self-time.

The unchanged merged runtime passed all 6 official graph cases and all 56 official root cases in a separate preflight through direnv. This is an integration check; the reported component medians come from the five diagnostic samples per case. The original 3 graph and 54 root cases retain their text and order.
