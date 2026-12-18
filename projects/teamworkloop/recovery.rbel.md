# Continue a conversation after a restart

Run this example with the RBel log host from the repository root. Each
process builds a fresh graph from the Hello Assistant pack. A local stand-in
prints a marker on each model call, including any unexpected call during
recovery. The pack supplies the declarations. Only the graph opened below
uses the log.

Use Deno 2.9 or newer. From the repository root in the development shell,
build the host and run the check against temporary logs.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml --config 'profile.dev.package.rbel-host.opt-level=3'
deno run -A projects/teamworkloop/io.ts test_recovery
```

The expected outputs are `model 2`, `model 4` and `4`. Each number counts
messages. The last process verifies both exchanges without a model call.
The test also checks that opening the file with a different revision fails.

A second fixture opens a TeamWorkloop room directly without a worker.
It compares the queue, stops, catalog and each member’s history across
two restarts, completing pending work and adding a post between them.
It checks recorded effects only. An external action interrupted by a crash
still needs reconciliation with its executor.

```rbel code=setup
(namespace nil)
(require "~@/areas/cwr/scenarios/hello-assistant.rbel.md")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(define-function fresh ()
  (cwr/create--graph hello/pack 'you hello/setup
    (bel/cons (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)
      (cwr/create--local-assistant-adapters 'codex-response
        (function (key prompt instructions)
          (rbel/write-text "model " rbel/stdout)
          "hello back")
        'demo "Reply to the question."))))
(set graph (graph-log/open (fresh) "log" "demo-v1"))
(set session (cwr/open--session graph 'you))
(define-function checkpoint () (first (cwr/get--graph-state graph)))
(set before (checkpoint))
```

Create the conversation once. The first commit in this pack gives the
conversation its stable reference. Keep a second reader at the initial
position to check that a stale append fails before changing its graph.

```rbel code=conversation
(set thread '(hello-graph conversation 1))
(define-function create-thread (g)
  (cwr/create--conversation (cwr/open--session g 'you)
                            (cwr/get--graph-resource-ref g 'conversations)))
(when (= before 0)
  (let other (graph-log/open (fresh) "log" "demo-v1")
    (unless (= thread (create-thread graph)) (error 'wrong-thread))
    (when (safe (create-thread other)) (error 'stale-write-accepted))
    (unless (= 0 (first (cwr/get--graph-state other))) (error 'stale-state-changed))))
```

Repeat the first send and request in every process using the same IDs.
The second process adds a follow-up. The third only verifies the history.

```rbel code=turns
(define-function turn (key text)
  (with (post (cwr/send--message session thread
                 (list (list 'send_id key) (list 'text text)) '(coworker-access))
          source (record/get post 'message_ref)
          work (cwr/request--invocation session 'assistant 'respond_to--message
                 (list (list 'request_id key) (list 'source_message_ref source))
                 '(coworker-access))
          outcome (cwr/read--resource session (cwr/await--outcome session work))
          reply (record/get (record/get outcome 'result) 'reply_message_ref)
          answer (cwr/read--resource session reply))
    (unless (and (identical? 'you (record/get (cwr/read--resource session source) 'author_ref))
                 (identical? 'assistant (record/get answer 'author_ref))
                 (= source (record/get answer 'reply_to_message_ref))
                 (= work (record/get answer 'fulfilled_invocation_ref))
                 (= "hello back" (record/get answer 'text)))
      (error 'broken-reply))
    (list source reply)))
(set refs (turn "one" "first"))
(when (> before 0)
  (unless (= before (checkpoint)) (error 'repeated-work))
  (set refs (append refs (turn "two" "second"))))
(unless (= refs (record/get (cwr/read--resource session thread) 'message_refs))
  (error 'unexpected-history))
(rbel/write-text (to-text (length refs)) rbel/stdout)
```
