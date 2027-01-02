# Read a title with a graph budget

The assistant's optional `read--budgeted_title` action returns the title
of the current conversation, the RBel dispatches used and the
spendable balance at settlement. It runs in a fresh bounded Wasm child
with a single text argument and no external capabilities.

Only this action draws on the budget. Normal chat, delegated messages,
model calls and other actions keep their existing behavior. A step counts
an RBel evaluator dispatch. It says nothing about elapsed time, CPU cost,
model tokens or payments.

## Try it in a disposable room

Use a clean checkout with the [usual build dependencies](README.md#start-the-host),
Rust's `wasm32-wasip1` target and Deno. Run these commands from the root.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml
export RBEL_SANDBOX_WASM="$(mktemp -d)/child.wasm"
sh areas/rbel/integrations/typescript/build-sandbox.sh
export TEAMWORKLOOP_TITLE_WASM="$RBEL_SANDBOX_WASM"
deno run --no-lock -A projects/teamworkloop/test_budget_worker.ts
python3 -B projects/teamworkloop/test_title_budget.py -v
```

The [Desktop test](test_budget_worker.ts) creates a temporary room, connects
two clients and asks a [scripted provider](test_budget_provider.ts) to
call the action through the normal worker. The [store test](test_title_budget.py)
races independent writers, checks each permission, stops a response and
checks recovery from measured and unmeasured claims.

## Approve one scope

A trusted operator sets `TEAMWORKLOOP_TITLE_WASM` to the absolute path
of the metered sandbox and places `title-budget.json` in the assistant
room's state directory before starting its host. Keep both inputs under
operator control. Neither the program nor this policy comes from chat.
Without both inputs the host does not offer the action.

For example, suppose the graph already has root 1, child 4 and branches
6 and 8 under 4. These are local store IDs. Substitute the actual IDs in
the room's directory. This sample decision lasts from January 1 through
January 7, 2027 UTC. Timestamps are Unix milliseconds with an exclusive end.

```json
{
  "issuer": "randall",
  "decision": "title-reader-week-1",
  "valid_from": 1798761600000,
  "expires_at": 1799366400000,
  "program_scope": 4,
  "spend_scope": 4,
  "limits": [[1, 100000], [4, 70000], [6, 50000], [8, 40000]]
}
```

The issuer must be the room's first member. The decision is an operator's
approval label, with no interactive sign-off flow. The first opted-in
startup adds private Budget, Grant and Charge types to the graph. The
assistant needs permission both to run the reader and to draw on the
budget in its current conversation. Each grant covers its named scope
and descendants. Every ancestor, including the current conversation,
must have a ceiling. The smallest remaining amount controls admission.

The graph pins the decision, limits and build. Keep the original Wasm file
for subsequent starts. A changed configuration or build fails closed.
This version assumes fixed parents and one decision. Disable the action
by removing the opt-in at the next restart. Existing records stay in
the graph. Recovery of saved readings happens when the same configuration
is active again.

## Invoke and retry

Use `cwr_list_actions` on an active assistant turn, then call
`cwr_invoke_action` with the returned action reference or this address.

```json
{
  "address": "@assistant--read--budgeted_title",
  "input": {"request_id": "read-1", "max_steps": 10000}
}
```

A request ID has 1–64 ASCII letters, digits, underscores or hyphens.
The maximum is a positive integer of at most one billion. A different
amount under the same key and response conflicts. A fresh response
can reuse that key. An authorized retry returns the saved result,
including any earlier denial. The spendable figure is a snapshot.

| State | Meaning |
| --- | --- |
| `settled` | The child returned the approved title. The receipt gives the title, steps spent and steps released. |
| `exhausted` | The step limit stopped the child. It consumed the maximum. |
| `failed` | A terminal reading exists but there is no usable title. The meter determines the charge. |
| `denied` | The requested maximum exceeded the available budget. No child started. |
| `pending` | Another attempt claimed this operation. Its maximum remains reserved until a reading is settled. |

The [store](title-budget.rbel.md) commits a single claim before the
[host](chat.rbel.md#record-a-title-reading-before-returning-the-receipt)
starts the [reader](title_budget.ts). A stop can suppress delivery while
usage still settles. The host records the reading in one edit and settles
it in the next. If the host restarts between those edits it settles the
recorded amount before starting the next worker. If no reading reached
the graph, the hold remains for review. The current implementation has no
automatic release or operator adjustment for that case.

See [why the host records usage separately](../../memos/posts/2027-01-01-recovering-a-title-charge.md).
