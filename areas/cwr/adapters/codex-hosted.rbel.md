# Codex in TeamWorkloop conversations

A team can work with Codex in the conversation it already shares.
Anyone in the room can mention `@assistant`, see the answer and follow
up. The [TeamWorkloop host](../../../projects/teamworkloop/io.ts) runs
Codex for the room.

This adapter gives Codex the messages it missed, lets it look up
earlier decisions and brings its reply back to the conversation.
Keeping conversations separate matters more than reusing a thread.
If Codex resumes the wrong thread, the adapter stops before sending
any messages.

## One shared place to ask

People can ask questions without setting up individual Codex sessions.
The host runs this adapter in a worker assigned to one coworker in
one conversation.

When delivery resumes, first check for a saved answer, then reuse the
saved thread if its tools still fit the request. Start a replacement
only when the host requests an upgrade.

## Keep provider data separate from host commands

Suppose a tool result contains the word `read`. The host should never
mistake that text for a request to read another line. Only `emit` writes
commands to the host. RBel puts the function first, so the call
`(emit "write" line)` passes two arguments to `emit`.

To send a line to Codex, `outbound` wraps it in a
`write` command. To receive a line, `inbound` asks the host to `read`
and returns the line to the [app server adapter](codex-app-server.rbel.md).
The adapter asks the host to decode the JSON-RPC envelope. Inside it,
message text and discovery results are RBel data.

```rbel code
(namespace codex-app-server)
(require "~@/areas/cwr/adapters/codex-model.rbel.md")
(define-function emit values
  (rbel/write-text (rbel/capability "write-call" values) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))
(define-function outbound (line) (emit "write" line))
(define-function inbound (deadline)
  (emit "read")
  (or (rbel/read-line rbel/stdin) (error 'transport-closed)))
(codex-app-server/use-transport outbound inbound)
```

## Which earlier decisions can Codex use?

To find a decision, Codex can search for a phrase and then browse from
the conversation and message numbers in a result. The host supplies the
active request. [CWR](../discovery.rbel.md) decides which posts everyone
in that conversation can read.

New threads get the four read tools. The host
can also enable personal actions. Resuming a thread restores its original tools.
The worker combines tool definitions as RBel records. The app server
adapter encodes the complete request when it writes to Codex.

```rbel code
(define-function create--read-tool (name description fields required)
  (record/create "name" name "description" description
    "inputSchema" (record/create "type" "object" "additionalProperties" nil
                                 "properties" fields "required" required)))

(define-function create--hosted-tools (actions)
  (with (room '("conversation_id" (("type" "integer") ("minimum" 1)))
         offset '("offset" (("type" "integer") ("minimum" 1)))
         message '("message_id" (("type" "integer") ("minimum" 1))))
    (append (when actions (codex-app-server/action-tools))
      (list
        (create--read-tool "cwr_list_conversations"
          "List readable conversations. Pass next fields to continue." (list room) nil)
        (create--read-tool "cwr_navigate_conversation"
          "Inspect the current conversation or supply conversation_id. Results are direct branches, including empty ones. Pass next fields to continue. Browse the visible origin using parent_conversation_id as conversation_id and source_message_id as message_id."
          (list room '("branch_id" (("type" "integer") ("minimum" 1)))) nil)
        (create--read-tool "cwr_search_conversations"
          "Find a case-sensitive literal in earlier titles and messages. Repeat query with next fields until next is null."
          (list '("query" (("type" "string") ("minLength" 1) ("maxLength" 128))) room message offset)
          '("query"))
        (create--read-tool "cwr_browse_conversation"
          "Read message excerpts from a conversation starting at message_id if supplied. Pass next fields to continue."
          (list room message offset) '("conversation_id"))))))
```

The worker checks the tool name and fields before forwarding the request.
Only search accepts a query. A list can resume at a conversation, while
search and browse can also resume inside a message.

Codex reads each page as an RBel record. An empty `results` list can
still have a `next` position. For example, this search continues partway
through a long post.

```text
(("results" ()) ("next" (("conversation_id" 6) ("message_id" 9) ("offset" 384))))
```

A page with `("next" null)` ends the search. If the host rejects a
lookup, it sends the worker `null` in place of a page. The worker reports
a failed tool call to Codex.

```rbel code
(define-function valid-read-field? (field name)
  (let (key value) field
    (if (= key "query")
        (and (= name "cwr_search_conversations") (string? value) value (<= (length value) 128))
        (and (or (= key "conversation_id")
                 (and (= name "cwr_navigate_conversation") (= key "branch_id"))
                 (and (contains? '("cwr_search_conversations" "cwr_browse_conversation") name)
                      (contains? '("message_id" "offset") key)))
             (integer? value)))))

(define-function read--conversations (call name args)
  (unless (and (contains? '("cwr_list_conversations" "cwr_search_conversations"
                            "cwr_browse_conversation" "cwr_navigate_conversation") name)
               (all? args (function (field) (valid-read-field? field name))))
    (error 'invalid-read))
  (emit "discover" name call)
  (let line (or (rbel/read-line rbel/stdin) (error 'transport-closed))
    (unless (or (= line "null") (= line (append "null" (list \lf))))
      (record/create 'status_code 200 'complete t 'output_text line))))
```

## Keeping conversations separate

A new conversation needs a thread ID. After a restart the worker asks
Codex to resume the saved thread and checks the returned ID before
sending any messages. A different ID stops the delivery.

```rbel code
(define-function connect-thread (saved instructions cwd writable model actions)
  (let method (if saved "thread/resume" "thread/start")
    (codex-app-server/operation-request method
      (append (list (list "developerInstructions" instructions)
                    (list "cwd" cwd) '("approvalPolicy" "never")
                    (list "sandbox" (if writable "workspace-write" "read-only")))
        (when writable
          '(("config" (("sandbox_workspace_write.exclude_slash_tmp" t)
                       ("sandbox_workspace_write.exclude_tmpdir_env_var" t)))))
        (when model (list (list "model" model)))
        (if saved (list (list "threadId" saved))
            (list '("ephemeral" nil) (list "dynamicTools" (create--hosted-tools (identical? actions t)))))))
    (let id (record/get (record/get (codex-app-server/operation-result method) "thread") "id")
      (unless (and id (string? id) (or (not saved) (= id saved))) (error 'wrong-codex-thread))
      id)))
```

## What Codex sees in a post

People can refer to an image in an earlier post or attach one to a
new question. The host supplies the file name, media type, size and
hash. The worker selects supported images and gives the host their
hashes so it can supply the authorized image data.

The host supplies earlier messages separately from the current request.
Both carry the author and text. History uses `input_text` and the current
request uses `text`.

A resumed thread already holds its own replies. A replacement thread needs
the assistant’s earlier answers too. Keep their original role so a quoted
request in an answer cannot become a new user message.

```rbel code
; The parent substitutes only authorized image handles before writing to
; the provider. Large base64 strings never pass through the interpreter.
(define-function supported-image? (file)
  (contains? '("image/png" "image/jpeg" "image/gif" "image/webp") (second file)))

(define-function create--image (file history)
  (record/create "type" (if history "input_image" "image")
    (if history "image_url" "url") (record/create "attachment" (first (drop file 3)))))
```

```rbel example=image-handle
(create--image '("plan.png" "image/png" "42" "hash") t)
=> (("type" "input_image") ("image_url" (("attachment" "hash"))))
```

To keep track of who said what, the worker puts the author and text
together before any images. Only the current turn carries invocation data.
A schedule has a requester, even when nobody is online at delivery.
Titles are member text and confer no authority.

```rbel code
(define-function content (row history (optional invocation))
  (let (author text quote ref source time files) row
    (let images (filter (when (pair? files) files) supported-image?)
      (prepend
        (map images (function (file) (create--image file history)))
        (record/create "type" (if history "input_text" "text")
          "text" (rbel/capability "write-value"
            (append (record/create
                      (if (= (record/get invocation "trigger") "schedule") "requester" "author")
                      author "text" text)
                    (when invocation (record/create "invocation" invocation)))))))))
```

## Who said what in earlier messages?

Codex accepts earlier assistant replies as `output_text`. A replacement
can replay 32 posts at a time because failure discards the new thread.
Keep ordinary history in one request so a retry cannot repeat a batch
that succeeded before the cursor advanced.

```rbel code
(define-function create--history-item (row actor)
  (if (= actor (first row))
      (record/create "type" "message" "role" "assistant"
        "content" (list (record/create "type" "output_text" "text" (second row))))
      (record/create "type" "message" "role" "user" "content" (content row t))))

(define-function inject-history (thread rows upgrade actor)
  (unless upgrade
    (set rows (filter rows (function (row) (not (= actor (first row)))))))
  (while rows
    (let batch (if upgrade (take rows 32) rows)
      (codex-app-server/operation-request "thread/inject_items"
        (record/create "threadId" thread
          "items" (map batch (function (row) (create--history-item row actor)))))
      (codex-app-server/operation-result "thread/inject_items"))
    (set rows (when upgrade (drop rows 32)))))
```

## Show progress without exposing tool output

Codex can report the same handoff twice, once when the coworker starts
and again when the spawn request completes. `delegated` returns the
coworker’s thread ID in either case. Waiting for a reply or following
up with that coworker leaves the handoff count unchanged.

```rbel code
(define-function delegated (item done)
  (let kind (record/get item "type")
    (if (and (= kind "subAgentActivity") (= (record/get item "kind") "started"))
        (record/get item "agentThreadId")
        (and done (= kind "collabAgentToolCall") (= (record/get item "tool") "spawnAgent")
             (= (record/get item "status") "completed"))
        (let receivers (record/get item "receiverThreadIds")
          (when (and (pair? receivers)
                     (all? receivers (function (id) (and id (string? id)))))
            (first receivers))))))
```

The reporter remembers each private thread ID for one turn so the room
sees one handoff. It also gives each activity a local number. For example,
if command 3 exits with code 1, the room sees command 3 change from
running to failed, with exit code 1. The command line, output and
provider ID stay private.

```rbel code
(define-function activity-state (status code done)
  (if (not done) "running"
      (contains? '("cancelled" "canceled" "interrupted") status) "stopped"
      (or (contains? '("failed" "declined" "error") status)
          (and (integer? code) (not (= code 0)))) "failed"
      "completed"))
```

```rbel example=command-status
(activity-state "completed" 1 t)
=> "failed"

(activity-state "interrupted" 1 t)
=> "stopped"
```

```rbel code
(define-function activity-reporter ()
  (bel/with (ids nil agents nil)
    (function (item done)
      (let agent (delegated item done)
        (when (and (string? agent) agent (not (contains? agents agent)))
          (set agents (prepend agents agent))
          (let n (+ 1 (length ids))
            (set ids (prepend ids (list n n)))
            (emit "progress" "Delegated to a coworker"
              (list n "coworker" "Delegated to a coworker" "completed" 'null)))))
      (with (kind (record/get item "type") id (record/get item "id")
             category (get kind '(("commandExecution" "command" "Command")
                 ("fileChange" "file" "File change") ("mcpToolCall" "tool" "Tool call")
                 ("webSearch" "search" "Web search") ("imageView" "image" "Image review")
                 ("imageGeneration" "generation" "Image generation")
                 ("collabAgentToolCall" "delegation" "Agent task") ("contextCompaction" "compaction" "Context compaction")))
             label (third category)
             status (record/get item "status")
             code (when (and done (= kind "commandExecution")) (record/get item "exitCode")))
        (when (and label id (string? id))
          (unless (get id ids)
            (set ids (prepend ids (list id (+ 1 (length ids))))))
          (let state (activity-state status code done)
            (emit "progress" (append label " " state)
              (list (second (get id ids)) (second category) label state
                    (if (integer? code) code 'null)))))))))
```

## Follow the active turn

When Codex returns a turn ID, the worker gives the host an interrupt
request for that thread and turn. The host can send it while the worker
waits. The worker checks both IDs before reporting an item.

Completed commentary goes to the room as written. The activity report
above applies to tool events, so the assistant must keep private details
out of commentary itself.

```rbel code
(define-function observe-turn (thread)
  (bel/with (turn nil report (activity-reporter))
    (function (event)
      (with (params (record/get event "params") item (record/get params "item")
             method (record/get event "method") done (= method "item/completed"))
        (if (= (record/get event "id") "turn/start")
            (do (set turn (record/get (record/get (record/get event "result") "turn") "id"))
                (when turn (emit "interrupt" (codex-app-server/encode--operation "turn/interrupt"
                  (record/create "threadId" thread "turnId" turn)))))
            (and turn (= (record/get params "threadId") thread)
                 (= (record/get params "turnId") turn)
                 (or done (= method "item/started")))
            (if (and done (= (record/get item "type") "agentMessage")
                     (= (record/get item "phase") "commentary"))
                (emit "progress" (record/get item "text"))
                (report item done)))))))
```

## Ask for a reply

The host passes coworker instructions through unchanged. On a successful
chat turn it publishes the final assistant message. Discovery and optional
personal actions return their own results while the turn is in progress.
Commentary stays in progress updates. Older text threads have no tools.

After checking the thread and turn, the worker gives the host the tool
name and call ID. The [host](../../../projects/teamworkloop/worker_transport.ts)
checks the original Codex request for an object of arguments and an absent
or null namespace. A list of pairs can look like a record in RBel, but
Codex must send an object. Reading action input from that same request
also keeps empty objects, empty lists, false and null distinct.

```rbel code
(define-function perform--action (call name actions)
  (unless (identical? actions t) (error 'unsupported-operation))
  (emit "action" name call)
  (let (status result) (rbel/capability "read-value" (rbel/read-line rbel/stdin))
    (record/create 'status_code status 'result result)))

(define-function respond (thread protocol current actions invocation)
  (codex-app-server/operation-request "turn/start"
    (record/create "threadId" thread "input" (content current nil invocation)))
  (let watch (observe-turn thread)
    (if (= protocol "text") (codex-app-server/await-text thread "turn/start" watch)
        (codex-app-server/await-chat thread
          (function (call name args)
            (if (contains? '("cwr_list_actions" "cwr_invoke_action") name)
                (perform--action call name actions)
                (read--conversations call name args)))
          watch))))
```

## Resume from the last saved message

A delivery with `source` set to zero updates the thread without asking
for a reply. For a new request, the worker adds any missed history
first, then sends the current message and saves the answer with its
source ID.

If the host retries that same request after saving the answer, the
[checkpoint check](codex-model.rbel.md) returns the saved answer without
starting another turn. A crash before the save can repeat work. The
[assistant test](../../../projects/teamworkloop/test_assistant.rbel.md)
uses a stand-in for Codex to exercise a restart.

When a mention needs a new tool set, check for a cached reply first.
Start a fresh thread and replay the history the host supplied in batches.
Save only the finished answer. A failed replay leaves the previous
checkpoint available for the next attempt.

```rbel code
(set active-thread nil)
(define-function ensure--thread (fields saved protocol upgrade)
  (unless active-thread
    (codex-app-server/initialize t)
    (set active-thread (connect-thread saved (record/get fields "instructions")
      (record/get fields "cwd") (identical? (record/get fields "writable") t)
      (record/get fields "model") (record/get fields "actions")))
    (when (and upgrade (= active-thread (first (record/get fields "checkpoint"))))
      (error 'wrong-codex-thread))
    (unless (or saved upgrade) (emit "save" active-thread 0 protocol)))
  (when (and saved (not (= active-thread saved))) (error 'wrong-codex-thread)))
```

## Messages between mentions

People can keep talking between mentions. The host uses the saved
position to supply the posts the coworker missed. The third part of
each message reference gives its number in the conversation.

Include the parent only at the start of history, when replacing a thread
or when the parent has attachments. Advance the saved message number
only after ordinary replay succeeds.

```rbel code
(define-function message-number (row)
  (let (author text quote ref source time files) row (third ref)))

(define-function replay--history (fields through protocol upgrade)
  (with (messages (record/get fields "messages") parent (record/get fields "parent")
         rows (when (pair? messages) messages)
         include-parent (and (= through 0) (pair? parent)
                             (or upgrade (pair? (first (drop parent 6))))))
    (inject-history active-thread (if include-parent (prepend rows parent) rows)
                    upgrade (or (record/get fields "actor") "assistant"))
    (when (and rows (not upgrade))
      (let last-id (message-number (first (reverse rows)))
        (emit "save" active-thread last-id protocol)))))
```

```rbel example=history-position
(message-number '("member" "Hello" null ("room" "message" 8) null 0 nil))
=> 8
```

The host sends one RBel record per delivery. The worker checks its
`checkpoint` before replaying history or starting a turn. A cached reply
skips the callback. A history update ends before `respond`.

```rbel code
(define-function serve-delivery (fields)
  (with (state (record/get fields "checkpoint")
         room (record/get fields "room") source (record/get fields "source")
         current (record/get fields "current")
         actions (record/get fields "actions")
         upgrade (identical? (record/get fields "upgrade") t))
    (codex-app-server/with-checkpoint (function (id) (when (pair? state) state)) room source
      (function (saved protocol through)
        (when upgrade
          (unless (and saved (not active-thread) (not (= source 0))) (error 'invalid-upgrade))
          (set saved nil protocol "cwr" through 0))
        (ensure--thread fields saved protocol upgrade)
        (replay--history fields through protocol upgrade)
        (if (= source 0) ""
            (let answer (respond active-thread protocol current actions (record/get fields "invocation"))
              (unless (and answer (string? answer)) (error 'missing-reply))
              (emit "save" active-thread source protocol answer)
              answer))))))
```

## Retry a delivery

Suppose message 42 asks for a reply. The worker saves the answer with
source 42 before it emits the result. If the host misses that result
and sends 42 again with the saved checkpoint, it gets the same answer.
After [building the host](../../../projects/teamworkloop/README.md#start-the-host),
run `deno run -A projects/teamworkloop/test_checkpoint.ts` from the
repository root. The [test](../../../projects/teamworkloop/test_checkpoint.ts)
retries a delivery and checks that the stand-in for Codex receives no
new events.

`bel/whilet` binds each input line to `line` and stops at end of input.

```rbel code
(bel/whilet line (rbel/read-line rbel/stdin)
  (emit "result" (serve-delivery (rbel/capability "read-value" line))))
```
