# Project and Task sandbox acceptance

The portable control uses the fixture at `ee524f60` on `4f8c373c`
and the WASM pair built before process scheduling. The fixture retains
[Task](task-entity.rbel.md) and [Task views](task-views.rbel.md) unchanged.
See the [run instructions and safeguards](task-sandbox-parent.rbel.md#reproduce).

## macOS control

Apple M4 Max, arm64, Deno 2.9.8, Python 3.15.2. An allowlist of 23
source files was extracted into an empty directory. The source tarball
SHA-256 was `3541e3ba84fb5a680793bdb2712507605568bbe6bdb235e94b9c210e66de58eb`.
The stack-c build checkout at `6d565438` matched the RBel and bootstrap
sources on `a31ddf52`. The modules had these SHA-256 digests.

| Module | SHA-256 |
| --- | --- |
| Parent | `186dd7abcc9e4c6df132907e2292f9e7da66e3f480f30990c9b2542a59855703` |
| Child | `0fcea7f8d6ddba4cd3cda7fa5d663c6553544512b3043d4c23b13147748c0a8d` |

With both module paths exported, `python3 areas/rbel/integrations/typescript/run-task-acceptance.py`
exited 0.

```text
Checkpoint 3, restricted reviewer page, denied role and direct write
Pending read cancelled, wait and pin released
Late reply ignored across reuse, scoped pack proposal, changed session and revoked commit denied
steps [ "limit", "steps" ] 714 ms
Lee read checkpoint 3 during worker evaluation
time [ "limit", "time" ] 2503 ms
allocate [ "limit", "memory" ] 44 ms
calls [ "limit", "calls" ] 37 ms
Single completion, stale replay denied [null,[["ok",4,0],["ok",3,1]],[["ok",4,null],["ok",3,[[["summary","Build the release"],["status","assigned"],["assignee","sam"]]]]],[["name","Launch"],["backlog",null]]]
Closed graph and subscriptions
outer elapsed 44.0s, sampled peak 265680 KiB
```

An earlier control with a 500 million dispatch backstop printed all
graph assertions but exceeded the outer 210 second wall limit. The
worker deadline settled the caller while the process still used CPU.
The final pressure probes use a 12 million dispatch backstop. The
allocation probe confirms the child doubled its 8 KiB input once
before repeatedly encoding larger pairs. Neither the host allocation
nor the process RSS threshold is a WASM memory limit.

## Integrated Linux run

The scheduler checkout at `618bc0ad` contains the same five fixture
files as `ee524f60`. The runtime lead built the WASM pair from that
source. The test ran on an n2-standard-16 in us-central1-a with
Deno 2.9.8. The following command requests the process scheduler and
a quantum of 65,536 dispatches.

```sh
cd /tmp/runtime-src
export RBEL_WASM=/tmp/wasm-pair/release.wasm
export RBEL_SANDBOX_WASM=/tmp/wasm-pair/release-child.wasm
python3 areas/rbel/integrations/typescript/run-task-acceptance.py --quantum
```

The retrieved output has SHA-256
`88b4c7c15863df3f8c4eeffdb6c4f6fa0df05adbf7004cabd2dcabbb823aa8e5`.
The supervisor printed its final sample after the Deno process exited.
The detached wrapper's shell exit code was not recorded.

```text
wrapper PID 3692
Wed Dec 30 22:10:10 UTC 2026
Linux x86_64
deno 2.9.8 (stable, release, x86_64-unknown-linux-gnu)
v8 15.0.245.2-rusty
typescript 6.0.3
Python 3.11.2
7b50b4e6108f82594b58c0bc552d8a66be115a84b17561f50f68062155e7748b  /tmp/wasm-pair/release.wasm
625e8f0ff9a98b4f636e972ae8e0ab34d10cfd8cc9f7d44aa7f5e0b103e0c0bb  /tmp/wasm-pair/release-child.wasm
426a695e9346d66e430f938e4c0db2cbe192645e8c14fd6817cea9e686229d32  areas/rbel/integrations/typescript/task_acceptance.ts
8823df33ac9c503f060092d92f7bcc10ffbe00845e1b9a2e4f13e96a1cb4c371  areas/rbel/integrations/typescript/sandbox.ts
a6ad1de7236f3058504dc6b54c58bae320fab9dbdb2405c3e3f7b27e696c5cba  areas/rbel/integrations/typescript/mod.ts
74de99709dfe032050625c27f2375314a6c72b45fb522a6282adaa01d8daf379  areas/cwp/memos/task-sandbox-child.rbel.md
d3f7aa18a1c6b509f072b96f5af3f47014d64a8386089f5d58e11df26e7ae126  areas/cwp/memos/task-sandbox-parent.rbel.md
d75575ffc335a35f279053467cf127344d3abda7744c292f500e438d2f1f7ae1  areas/cwp/memos/task-sandbox-pressure.rbel.md
Checkpoint 3, restricted reviewer page, denied role and direct write
Pending read cancelled, wait and pin released
Late reply ignored across reuse, scoped pack proposal, changed session and revoked commit denied
steps [ "limit", "steps" ] 1217 ms
Lee read checkpoint 3 during worker evaluation
time [ "limit", "time" ] 2503 ms
allocate [ "limit", "memory" ] 76 ms
calls [ "limit", "calls" ] 59 ms
Single completion, stale replay denied [null,[["ok",4,0],["ok",3,1]],[["ok",4,null],["ok",3,[[["summary","Build the release"],["status","assigned"],["assignee","sam"]]]]],[["name","Launch"],["backlog",null]]]
Closed graph and subscriptions
outer elapsed 75.5s, sampled peak 229828 KiB
```

The complete event streams between checkpoint 3 and subscription
closure matched after removing timing values. Only Sam's completion
advanced the checkpoint. The count changed from one to zero and Sam's
assigned list lost its only row. Pat's view still omitted the count.
The host and scheduler changed between runs, so these elapsed times
cannot isolate scheduler overhead.

The read cancellation check parks a real authorized CWR result before
delivery. It verifies release of the host's pending reply and copied
version pin, plus reuse of the same runner and admission slot. It does
not interrupt an in-progress database operation or inspect native
allocator internals. The trusted supervisor explicitly pairs the grant
change with cancellation. These results apply to the synthetic fixture.

## Final Linux verification

The runtime lead rebuilt both modules at `38c3b780` and reran the
unchanged fixture with `--quantum`. The archived `verify.sh` uses
`set -eu` and `verify.exit` contains 0. The full event sequence in
`verified-acceptance.log` matched the portable control after excluding
timings and sampled RSS. The retrieved runtime archive had SHA-256
`0746ed69a925853aabbbd0b6732d75dfdafe66019bd2f806ecceeafa678b3bb9`.

```text
Checkpoint 3, restricted reviewer page, denied role and direct write
Pending read cancelled, wait and pin released
Late reply ignored across reuse, scoped pack proposal, changed session and revoked commit denied
steps [ "limit", "steps" ] 1210 ms
Lee read checkpoint 3 during worker evaluation
time [ "limit", "time" ] 2503 ms
allocate [ "limit", "memory" ] 78 ms
calls [ "limit", "calls" ] 59 ms
Single completion, stale replay denied [null,[["ok",4,0],["ok",3,1]],[["ok",4,null],["ok",3,[[["summary","Build the release"],["status","assigned"],["assignee","sam"]]]]],[["name","Launch"],["backlog",null]]]
Closed graph and subscriptions
outer elapsed 76.2s, sampled peak 224108 KiB
```
