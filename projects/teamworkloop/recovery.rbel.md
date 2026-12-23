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
  (cwr/create--graph
    (record/with hello/pack 'capabilities
      (append '(add-reaction remove-reaction) (record/get hello/pack 'capabilities)))
    'you
    (record/with hello/setup 'grants
      (append '((person-react you (add-reaction remove-reaction))
                (assistant-react assistant (add-reaction remove-reaction)))
              (record/get hello/setup 'grants)))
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
```

## React across restarts

Older logs can start with just the ordered list of reaction refs. Once a
writer saves the per-message index, keep reaction writers on this version
or newer. An older writer would update only the ordered list and leave the
index stale. Disable reaction writes before rolling back the host.

The person acknowledges the reply and the assistant acknowledges the
original message. Both can use the same emoji on the same post. On the
second run each removes their own reactions. The third run retries the
original requests and must leave the log unchanged.

```rbel code=reactions
(set assistant (cwr/open--session graph 'assistant))
(define-function react (action who message id emoji)
  (action who message
    (record/create 'request_id id 'audience_ref thread 'reaction (record/create 'emoji emoji))
    (cwr/get--session-grants who)))
(define-function active ()
  (record/get (cwr/read--resource session thread) 'reaction_refs))
(define-function reaction-ref (receipt) (record/get receipt 'reaction_ref))
; This fixture runs replies inline. Check that no response was even admitted.
(define-function responses ()
  (filter (second (cwr/get--graph-state graph))
    (function ((ref version readers data))
      (and (pair? ref) (identical? 'response (second ref))))))
(set prior-responses (responses))
(set post (first refs) reply (second refs) start (checkpoint))
(set like (react cwr/add--reaction session reply "like" "👍")
     eyes (react cwr/add--reaction assistant post "seen" "👀")
     also (react cwr/add--reaction session post "seen" "👀")
     again (react cwr/add--reaction assistant post "duplicate" "👀"))
(unless (and (= (reaction-ref eyes) (reaction-ref again))
             (= 'assistant (record/get (cwr/read--resource session (reaction-ref eyes)) 'author_ref))
             (= 'you (record/get (cwr/read--resource assistant (reaction-ref like)) 'author_ref)))
  (error 'wrong-reaction))
(if (= before 0)
    (unless (and (= (active) (map (list like eyes also) reaction-ref))
                 (= '(assistant you) (map (cwr/list--reactions session post)
                                       (function (data) (record/get data 'author_ref)))))
      (error 'wrong-active-reactions))
    (do
      (unless (= start (checkpoint)) (error 'replayed-add))
      (let removed (react cwr/remove--reaction session post "undo" "👀")
        (unless (= (reaction-ref removed) (reaction-ref also)) (error 'wrong-removal))
        (when (> (checkpoint) start)
          (unless (= (active) (map (list like eyes) reaction-ref)) (error 'removed-other-actor))))
      (when (reaction-ref (react cwr/remove--reaction session post "absent" "👀"))
        (error 'removed-twice))
      (react cwr/remove--reaction assistant post "undo" "👀")
      (react cwr/remove--reaction session reply "undo-like" "👍")
      (when (or (active) (cwr/list--reactions session post)) (error 'reactions-remain))))
(let stable (checkpoint)
  (unless (and (identical? 'request-id-conflict
                 (try problem (react cwr/add--reaction session reply "like" "👀") problem nil))
               (identical? 'permission-denied
                 (try problem
                   (cwr/remove--reaction session reply
                     (record/create 'request_id "denied" 'audience_ref thread
                                    'reaction (record/create 'emoji "👍")) '(coworker-access))
                   problem nil))
               (= stable (checkpoint)))
    (error 'invalid-reaction-accepted)))
(unless (= refs (record/get (cwr/read--resource session thread) 'message_refs))
  (error 'reaction-created-message))
(unless (= prior-responses (responses))
  (error 'reaction-queued-response))
(rbel/write-text (to-text (length refs)) rbel/stdout)
```
