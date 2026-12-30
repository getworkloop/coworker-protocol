# Trusted side of the task sandbox check

Only this evaluator holds the disposable graph. Start from the same three
checkpoints as [Task](task-entity.rbel.md). Keep both live results for
comparison with one-shot reads by a second session.

```rbel code
(namespace gate)
(require "task-views.rbel.md")
(set graph (planning/create--graph))
(set lee (cwr/open--session graph 'lee))
(set sam (cwr/open--session graph 'sam))
(set pat (cwr/open--session graph 'pat))
(set config (first graph))
(set assigned (task-views/compile '~assigned-work))
(set page (task-views/compile '~project-page))
(set id (third planning/project))
(planning/write--project lee 'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000040 "Launch" nil)
(cwr/mutate--entity lee planning/item 'draft
  (record/create 'project planning/project 'summary "Build the release" 'reviewer 'pat)
  '(manage)
  'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000041
  'cwp://01940000-0000-7000-8000-000000000032@01940000-0000-7000-8000-000000000042)
(cwr/mutate--entity lee planning/item 'assign '((to sam)) '(manage)
  'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000043)
(set before (cwr/get--graph-state graph))
(set counts nil)
(set rows nil)
(set stop-page (i2/subscribe--view lee '(manage) page
  (function (status at value)
    (bel/push (list status at (record/get value 'remaining-count)) counts)) id))
(set stop-list (i2/subscribe--view sam '(work) assigned
  (function (status at value) (bel/push (list status at value) rows))))
(define-function health ()
  (list (first (cwr/get--graph-state graph))
        (record/get (i2/read--view lee '(manage) page id) 'remaining-count)))
(export health)
(define-function audit ()
  (list (identical? before (cwr/get--graph-state graph)) counts rows
        (i2/read--view pat '(review) page id)))
(export audit)
```

The only read accepts the exact compiled view with server-side actor
binding. In this single-item graph require a singleton and pin its
identity and current version. A proposal carries no actor or authority.

```rbel code
(set current sam)
(set generation 0)
(define-function check ()
  (let (actor instance) (cwr/authorize--operation current 'read-resource '(work))
    (unless (and (identical? current sam) (identical? instance graph) (= actor 'sam))
      (error 'wrong-session))))
(define-function ticket ()
  (list 'complete planning/item
    (record/get (cwr/read--resource-version current planning/item 'latest '(work)) 'version_ref)
    (first (cwr/get--graph-state graph)) generation))
(define-function scoped ()
  (with (rows (i2/read--view current '(work) assigned)
         by-id (list 'entity-query '(id uuid) (third (first assigned)))
         item (cwr/execute--entity-query current '(work) by-id
                (record/create 'id (third planning/item))))
    (unless (and (= (length rows) 1) (= (first rows) item)) (error 'scope))
    rows))
(define-function query (wire)
  (try reason
    (do (check)
        (unless (= assigned (rbel/capability 'read-datum wire)) (error 'scope))
        (let result (scoped)
          (rbel/capability 'write-datum (list result (ticket)))))
    "denied" reason))
(export query)
(define-function stage (wire)
  (try reason
    (do (check)
        (if (= (ticket) (rbel/capability 'read-datum wire)) "pending" "denied"))
    "denied" reason))
(export stage)
(define-function complete (who grants)
  (cwr/mutate--entity who planning/item 'complete nil grants
    'cwp://01940000-0000-7000-8000-000000000031@01940000-0000-7000-8000-000000000044))
(define-function commit (wire)
  (try reason
    (do (check)
        (cwr/authorize--operation current 'complete '(work))
        (unless (= (ticket) (rbel/capability 'read-datum wire)) (error 'stale))
        (scoped)
        (complete current '(work))
        "committed")
    (symbol-to-text reason) reason))
(export commit)
(define-function withdraw ()
  (set generation (+ generation 1))
  (bel/xar graph (record/with config 'grants '((manage lee (read-resource))
                                              (review pat (read-resource write-entities complete)))))
  nil)
(export withdraw)
(define-function restore () (bel/xar graph config) (set current sam) nil)
(export restore)
(define-function switch () (set current (cwr/open--session graph 'sam)) nil)
(export switch)
(define-function hidden (address)
  (try reason (cwr/read--entity-path pat address '(review)) reason 'unexpected))
(define-function adversary ()
  (list (try reason (complete pat '(review)) reason 'unexpected)
        (try reason (cwr/write--entities sam
                       (list (list planning/item '((status done)) '(sam))) '(work))
             reason 'unexpected)
        (hidden 'cwp://01940000-0000-7000-8000-000000000031/summary)
        (hidden 'cwp://01940000-0000-7000-8000-000000000031/project/name)
        (hidden 'cwp://01940000-0000-7000-8000-000000000031/data)
        (cwr/execute--entity-query pat '(review) planning/query planning/filters)))
(export adversary)
(define-function finish () (stop-list) (stop-page) nil)
(export finish)
```

## Reproduce

Use the ordinary and imported-memory WASM builds from the same checkout.
Run from the root on macOS or Linux with Python, Deno with JSPI, and Rust
with the wasm32-wasip1 target for local builds.

```sh
export RBEL_WASM="$PWD/tmp/task-parent.wasm"
export RBEL_SANDBOX_WASM="$PWD/tmp/task-child.wasm"
ts=areas/rbel/integrations/typescript
sh "$ts/build-wasm.sh"
sh "$ts/build-sandbox.sh"
deno check "$ts/task_acceptance.ts"
python3 "$ts/run-task-acceptance.py"
```

Pass `--quantum` to the Python command to require a process-enabled
module and request 65,536 dispatches per turn. The baseline accepts the
older module. The [driver](../../rbel/integrations/typescript/task_acceptance.ts)
registers only the [applicant](task-sandbox-child.rbel.md) and its source
dependencies for each fresh launch. Its two grants share ten calls,
1 KiB per request and reply, and a 64-byte final reply. The trusted
launcher uses [sandbox/run](../../rbel/sandbox.rbel.md). The graph owner
is a separate evaluator so it can serve queries during a suspended launch.

Withdraw changes the disposable graph configuration as in CWR's live
query tests. The supervisor also aborts the launch. Reinstatement cannot
resurrect proposals because withdrawal advances the generation. One
in-flight reply holds an encoded projection and version in the host.
The wait owns this pin until delivery or abort. The test reuses one
admission slot and one reply slot, then delivers the old completion.
This checks the fixture's pending transport, not a native storage wait.
The final write runs synchronously inside one call to the parent, under
the existing CWR policy. The only new checkpoint must be 4.

## Limits of this check

The [pressure probes](task-sandbox-pressure.rbel.md) run known code in
fresh workers. A dispatch budget covers loading and evaluation. A timer
limits how long the parent waits for a worker. A worker can continue
inside a synchronous WASM call after the deadline, so the wall probe
also has finite fuel. The 32 MiB pressure ceiling applies to imported
linear memory. The pack gets 256 MiB. Neither includes the JavaScript
heap or host work. The call counter limits callback admissions. A
blocking or malicious host callback could still stall the supervisor.

The outer Python process watches Deno including its worker threads.
It samples RSS every 200 ms with a 1 GiB threshold, sets a 180 second
CPU soft limit and 185 second hard limit, and kills the process after
210 seconds elapsed. Sampling can miss spikes. No external services,
subprocess grants or production graphs are involved. These fixture
checks do not establish general safety for untrusted code.
