# Track a conversation budget

A budget is an optional target for one conversation. It measures RBel
evaluator dispatches in that conversation and its descendants. Work
continues when the target is missing, zero or exceeded.

## Create and read a budget

During a response to a room member, use `cwr_list_actions` to discover
the Assistant's budget actions. Pass the returned action reference or
the full address to `cwr_invoke_action`. To set a target of 1,000 steps
in the active conversation, send this request.

```json
{"address":"@assistant--create--budget","input":{"amount":1000}}
```

The amount must be a nonnegative safe integer. The host takes the
conversation and requesting member from the active turn. A caller cannot
supply a scope, creator, usage or unit. Creating a budget needs no
metered program, Wasm path or configuration file.

Each conversation can have one budget. Repeating the same amount
returns the current totals without writing another budget. A different
amount returns 409 and preserves the original target. An invalid amount
or extra field returns 400. Updating and deleting targets are outside
this first version.

To read the current totals, send an empty input object.

```json
{"address":"@assistant--read--budget","input":{}}
```

For example, two reads of 656 steps apiece in different branches give
their parent this result.

```json
{"unit":"rbel_wasm_dispatch","used":1312,"amount":1000,"remaining":-312}
```

The parent counts each measurement once, including work measured before
the budget was created. If a branch has no target, it returns just
`unit` and `used`. It does not inherit its parent's amount. A sibling's
work affects their shared parent and stays out of the branch total.
There is no reset period or rollover.

## What gets counted

The [graph](budget.rbel.md) stores each budget as a typed entity keyed by
the room's conversation ID. The owner keeps the underlying records private.
The two member-facing actions return aggregate values. They cannot read
another conversation's individual measurements.

The first meter is [the title reader](title-budget.rbel.md). A successful
read, an exhausted sandbox or a failed run with a valid terminal reading
contributes its measured steps. When the host saves that reading it also
appends a usage entity in the same graph commit. Duplicate reports,
replayed responses and startup recovery cannot add another measurement
for that operation. A missing reading leaves the operation pending.
The totals include only known usage. They reserve no steps.

Only `@assistant--read--budgeted_title` currently reports usage. Chat,
model tokens, arbitrary actions, machine time and payments are outside
this meter. Program access and the sandbox's per-run safety limits still
apply independently.

## Enable the optional reader

In a fresh disposable Assistant room the operator can enable this
meter by setting `TEAMWORKLOOP_TITLE_WASM` to an absolute path to the
metered child and placing `title-budget.json` in the room's private
state directory before startup. Keep both inputs under operator control.
The program grant is separate from the budgets.

```json
{
  "issuer": "randall",
  "decision": "title-reader-week-1",
  "valid_from": 1798761600000,
  "expires_at": 1799366400000,
  "program_scope": 1
}
```

The issuer is the room's first member. The scope is an existing
conversation ID. This example authorizes the reader in conversation 1
and its descendants for January 1 through January 7, 2027 UTC. Times
are Unix milliseconds with an exclusive end. The graph pins the grant
and build. Keep them fixed across restarts. Use a fresh graph for this
version. It has no migration for the earlier enforcement experiment.

```json
{"address":"@assistant--read--budgeted_title","input":{"request_id":"read-1","max_steps":10000}}
```

The worker runs one fixed program with the current title and no external
capabilities. The request ID uses 1–64 ASCII letters, digits, underscores
or hyphens. The sandbox maximum is 1 to 1,000,000,000 steps. The same ID
and maximum in the same response return the existing receipt. Changing
the maximum under that ID returns 409. A fresh response may reuse the ID.

## Verify with disposable rooms

From the repository root, install the [host dependencies](README.md#start-the-host)
and the Rust `wasm32-wasip1` target, then run the following commands.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml \
  --target-dir projects/rbel-log/target --config 'profile.dev.package.rbel-host.opt-level=3'
python3 -B projects/teamworkloop/test_title_budget.py -v
export RBEL_SANDBOX_WASM="$(mktemp -d)/child.wasm"
sh areas/rbel/integrations/typescript/build-sandbox.sh
export TEAMWORKLOOP_TITLE_WASM="$RBEL_SANDBOX_WASM"
deno run --no-lock -A projects/teamworkloop/test_budget_worker.ts
python3 -B experiments/conversation-budgets/interrupt.py "$PWD" "$(mktemp -d)/receipts"
```

The [store tests](test_title_budget.py) race two writers, exercise
permissions and reopen a graph with pending work. The [Desktop test](test_budget_worker.ts)
uses a [scripted provider](test_budget_provider.ts), the real worker and
an independent read of the log. The [interruption test](../../experiments/conversation-budgets/interrupt.py)
counts launches in temporary copies of the host. It checks recovery after
a saved reading or settlement, a lost reading and an exhausted sandbox.
See [why usage is independent of budgets](../../memos/posts/2027-01-01-measuring-before-setting-a-budget.md).
