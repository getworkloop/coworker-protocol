# Hosted Codex conversations

When someone mentions `@assistant`, the [TeamWorkloop host](../../../projects/teamworkloop/io.ts)
asks this worker to deliver the conversation’s missed messages and return
a reply. Each worker serves one coworker in one conversation.

The worker checks for a saved answer before starting a turn. If it needs
a new answer, keeping conversations separate takes priority over reusing
a Codex thread. A thread ID mismatch stops delivery before any messages
reach Codex. Only the host can request a replacement thread.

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

## Describe a conversation tool

Suppose someone asks, “What did we decide about the release?” Codex can
search for “release” and read the surrounding messages. The host supplies
the active request. [CWR](../discovery.rbel.md) decides which messages
everyone in the requesting conversation can read.

Each tool declares the fields it accepts and which ones the caller must
supply. The [app server adapter](codex-app-server.rbel.md) encodes these
records when the worker starts a thread.

```rbel code
(define-function create--conversation-tool (name description fields required)
  (record/create "name" name "description" description
    "inputSchema" (record/create "type" "object" "additionalProperties" nil
                                 "properties" fields "required" required)))
```

### Find a conversation or message

Every new thread gets six read tools. Navigation follows a branch to
its origin, even if someone renamed the branch. Search and browse can
resume partway through a message.

```rbel code
(set conversation-field '("conversation_id" (("type" "integer") ("minimum" 1)))
     message-field '("message_id" (("type" "integer") ("minimum" 1))))

(define-function create--discovery-tools ()
  (with (room conversation-field message message-field
         branch '("branch_id" (("type" "integer") ("minimum" 1)))
         offset '("offset" (("type" "integer") ("minimum" 1)))
         query '("query" (("type" "string") ("minLength" 1) ("maxLength" 128))))
    (list
      (create--conversation-tool "cwr_list_conversations"
        "List readable conversations. Pass next fields to continue."
        (list room) nil)
      (create--conversation-tool "cwr_read_intent"
        (append "Discover what this conversation is trying to achieve, who benefits, and which constraints "
                "and tradeoffs matter. Start at the active conversation or conversation_id. Set ancestors to "
                "a count (default 0) or all for the full chain. Results include the starting conversation, rootmost first.")
        (list room '("ancestors" (("anyOf" ((("type" "integer") ("minimum" 0))
                                            (("type" "string") ("enum" ("all"))))) ("default" 0)))) nil)
      (create--conversation-tool "cwr_navigate_conversation"
        (append "Inspect the current conversation or supply conversation_id. "
                "Results are direct branches, including empty ones. Pass next "
                "fields to continue. Browse the visible origin using "
                "parent_conversation_id as conversation_id and source_message_id as "
                "message_id.")
        (list room branch) nil)
      (create--conversation-tool "cwr_search_conversations"
        (append "Find a case-sensitive literal in earlier titles and messages. "
                "Repeat query with next fields until next is null.")
        (list query room message offset) '("query"))
      (create--conversation-tool "cwr_browse_conversation"
        (append "Read message excerpts from a conversation starting at message_id "
                "if supplied. Cite message_ref when present. Pass next fields to continue.")
        (list room message offset) '("conversation_id"))
      (create--conversation-tool "cwr_resolve_ref"
        (append "Read a copied cwp:// conversation or message link in this graph. "
                "Cite the returned conversation_ref or message_ref. Use the numeric "
                "IDs with cwr_browse_conversation for more context.")
        '(("ref" (("type" "string") ("minLength" 1)))) '("ref")))))
```

### Request work in a branch

With [coordination](../../../projects/teamworkloop/coordination.rbel.md)
enabled, a coworker can check its permissions, create a branch and post
a message. Creating a branch leaves it empty. To ask for work there,
send a separate message beginning with a mention.

```rbel code
(define-function create--coordination-tools ()
  (with (room conversation-field message message-field
         body '("text" (("type" "string")))
         key '("request_id" (("type" "string"))))
    (list
      (create--conversation-tool "cwr_permissions"
        (append "List effective coordination grants for a readable "
                "conversation. Invoke requires a participating responder in a "
                "descendant.")
        (list room) '("conversation_id"))
      (create--conversation-tool "cwr_send_message"
        (append "Post as yourself (up to 4096 characters). Your final answer is "
                "posted automatically and returned to the requester. Do not send it "
                "separately. For work in a descendant branch, text must begin with "
                "the mention and a space, for example @assistant Check build. A "
                "later mention only posts a note. Only a reply_message_id confirms "
                "a reply. For a new task in the current conversation, create a "
                "branch first and send the request there. Reuse request_id for "
                "retries only (1-64 letters, digits, _ or -). Send only authorized "
                "context. Set return_on to post to get the source message_id "
                "immediately and keep working. Otherwise wait for the reply.")
        (list room body key '("return_on" (("type" "string") ("enum" ("post"))))) '("conversation_id" "text" "request_id"))
      (create--conversation-tool "cwr_stop_invocation"
        (append "Stop visible pending work in a descendant and its visible delegates. Use the "
                "conversation_id and source message_id. "
                "Reuse request_id for retries only (1-64 letters, digits, _ or -). "
                "Stopping suppresses the reply. Earlier effects remain.")
        (list room message key) '("conversation_id" "message_id" "request_id"))
      (create--conversation-tool "cwr_create_branch"
        (append "Create an empty branch from a visible message. Use a short public "
                "title for text (one line, at most 80 characters). This sends no "
                "message. Use cwr_send_message with the returned conversation_id to "
                "request work. Reuse request_id for retries only (1-64 letters, "
                "digits, _ or -).")
        (list room message body key) '("conversation_id" "message_id" "text" "request_id"))
      (create--conversation-tool "cwr_rename_branch"
        "Rename an open descendant branch. Use a public title in text (one line, up to 80 UTF-16 units). Reuse request_id only for retries."
        (list room body key) '("conversation_id" "text" "request_id"))
      (create--conversation-tool "cwr_archive_branch"
        "Archive an idle descendant branch. History stays visible. Reuse request_id only for retries."
        (list room key) '("conversation_id" "request_id"))
      (create--conversation-tool "cwr_restore_branch"
        "Reopen an archived descendant branch by conversation_id from navigation. Reuse request_id only for retries."
        (list room key) '("conversation_id" "request_id")))))
```

### Choose tools for a new thread

The host enables personal actions and coordination independently.
Resuming a thread restores the tools it received at creation.

```rbel code
(define-function create--hosted-tools (actions coordination)
  (append (when actions (codex-app-server/action-tools))
          (when coordination (create--coordination-tools))
          (create--discovery-tools)))
```

```rbel example=hosted-tools
(length (create--hosted-tools nil nil))
=> 6

(length (create--hosted-tools nil t))
=> 13
```

## Route a tool call

For UUID deliveries the [transport](../../../projects/teamworkloop/hosted_refs.ts)
projects the advertised schemas at thread start and validates the original
JSON fields before calling the host. The private discovery pipe keeps the
same operations. Only search accepts a query. The worker checks each read field before
asking the host for a page. The
[coordination reader](../../../projects/teamworkloop/coordination-input.rbel.md)
validates tool arguments and reads the operator’s grants. The store
checks those grants before acting.

```rbel code
(define-function valid-read-field? (field name)
  (let (key value) field
    (if (and (= name "cwr_read_intent") (= key "ancestors"))
        (or (= value "all") (and (integer? value) (>= value 0)))
        (= key "query")
        (and (= name "cwr_search_conversations") (string? value) value (<= (length value) 128))
        (and (or (= key "conversation_id")
                 (and (= name "cwr_navigate_conversation") (= key "branch_id"))
                 (and (contains? '("cwr_search_conversations" "cwr_browse_conversation") name)
                      (contains? '("message_id" "offset") key)))
             (integer? value)))))
```

```rbel example=search-fields
(valid-read-field? '("query" "release") "cwr_search_conversations")
=> t

(valid-read-field? '("query" "release") "cwr_browse_conversation")
=> nil
```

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
(define-function call--conversation-tool (call name args uuid)
  (if (contains? '("cwr_permissions" "cwr_send_message" "cwr_stop_invocation" "cwr_create_branch"
                   "cwr_rename_branch" "cwr_archive_branch" "cwr_restore_branch") name)
      (emit "coordinate" name call)
      (and uuid (contains? '("cwr_create_intent" "cwr_link_intent" "cwr_trace_intent") name))
      (emit "discover" name call)
      (if (= name "cwr_resolve_ref")
          (and (= (length args) 1) (string? (record/get args "ref")) (record/get args "ref"))
          (and (contains? '("cwr_list_conversations" "cwr_read_intent" "cwr_search_conversations"
                            "cwr_browse_conversation" "cwr_navigate_conversation") name)
               (or uuid (all? args (function (field) (valid-read-field? field name))))))
      (emit "discover" name call)
      (error 'invalid-read))
  (let line (or (rbel/read-line rbel/stdin) (error 'transport-closed))
    (unless (or (= line "null") (= line (append "null" (list \lf))))
      (record/create 'status_code 200 'complete t 'output_text line))))
```

## Start or resume a thread

A new conversation needs a thread ID. After a restart the worker asks
Codex to resume the saved thread and checks the returned ID before
sending any messages. A different ID stops the delivery.

```rbel code
(define-function connect--thread (saved instructions cwd writable model actions coordination)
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
            (list '("ephemeral" nil)
                  (list "dynamicTools"
                    (create--hosted-tools (identical? actions t)
                                          (identical? coordination t)))))))
    (let id (record/get (record/get (codex-app-server/operation-result method) "thread") "id")
      (unless (and id (string? id) (or (not saved) (= id saved))) (error 'wrong-codex-thread))
      id)))
```

## Prepare a post for Codex

The host supplies each attachment’s name, media type, size and hash.
For a supported image, the worker returns its hash to the host. The
host substitutes the authorized image data just before sending the
request, so the interpreter never has to copy the full image.

```rbel code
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

The worker puts the author and text before any images. Codex expects
`input_text` for history and `text` for the current request. Only the
current request includes the invocation. For a scheduled request, the
worker names the person who scheduled it as `requester`. A conversation
title comes from a member and grants no authority.

```rbel code
(define-function create--content (row history (optional invocation))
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

## Replay earlier messages

A resumed thread already contains the coworker’s own replies. A
replacement needs them too. Mark those replies as `output_text` so a
request quoted in an answer stays part of the assistant’s message.

```rbel code
(define-function create--history-item (row actor)
  (if (= actor (first row))
      (record/create "type" "message" "role" "assistant"
        "content" (list (record/create "type" "output_text" "text" (second row))))
      (record/create "type" "message" "role" "user" "content" (create--content row t))))
```

```rbel example=earlier-reply
(record/get (create--history-item '("assistant" "Build passed") "assistant") "role")
=> "assistant"
```

A replacement can replay 32 posts at a time because a failed replay
discards the new thread. The worker sends ordinary history in one request
so a retry cannot repeat a batch that succeeded before the cursor advanced.

```rbel code
(define-function inject--history (thread rows upgrade actor)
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
and again when the spawn request completes. `delegated-thread-id` returns the
coworker’s thread ID in either case. Waiting for a reply or following
up with that coworker leaves the handoff count unchanged.

```rbel code
(define-function delegated-thread-id (item done)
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

A command can finish with a nonzero exit code even when Codex marks
the operation complete. The room should see that command as failed.
An interruption takes precedence over the exit code.

```rbel code
(define-function activity-state (status code done)
  (if (not done) "running"
      (contains? '("cancelled" "canceled" "interrupted") status) "stopped"
      (or (contains? '("failed" "declined" "error") status)
          (and (integer? code) (not (= code 0)))) "failed"
      "completed"))
```

```rbel example=command-status
(activity-state "completed" 0 t)
=> "completed"

(activity-state "completed" 1 t)
=> "failed"

(activity-state "interrupted" 1 t)
=> "stopped"
```

The reporter assigns each activity a local number. If command 3 exits
with code 1, the room sees command 3 change from running to failed.
The command line, output and provider ID stay private. Only the activity
types listed here receive a public label.

```rbel code
(set activity-labels
  '(("commandExecution" "command" "Command")
    ("fileChange" "file" "File change")
    ("mcpToolCall" "tool" "Tool call")
    ("webSearch" "search" "Web search")
    ("imageView" "image" "Image review")
    ("imageGeneration" "generation" "Image generation")
    ("collabAgentToolCall" "delegation" "Agent task")
    ("contextCompaction" "compaction" "Context compaction")))
```

Each turn gets its own reporter. It remembers the private thread IDs of
coworkers it has already counted, so the room sees each handoff once.

```rbel code
(define-function create--activity-reporter ()
  (bel/with (ids nil agents nil)
    (function (item done)
      (let agent (delegated-thread-id item done)
        (when (and (string? agent) agent (not (contains? agents agent)))
          (set agents (prepend agents agent))
          (let n (+ 1 (length ids))
            (set ids (prepend ids (list n n)))
            (emit "progress" "Delegated to a coworker"
              (list n "coworker" "Delegated to a coworker" "completed" 'null)))))
      (with (kind (record/get item "type") id (record/get item "id")
             category (get kind activity-labels)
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
(define-function create--turn-observer (thread)
  (bel/with (turn nil report (create--activity-reporter))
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

## Answer a mention

During a turn, Codex can read conversations and use any coworker actions
or coordination tools the host enabled. Older text threads have no tools.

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
    ; Discovery returns many nested contracts. Use the private data writer
    ; for the payload, preserving the usual outcome envelope for Codex.
    (record/create 'status_code status 'result result
      'output_text (append "((status_code " (to-text status) ") (result "
                           (rbel/capability "write-value" result) "))"))))
```

The worker sends the current post to Codex and routes each tool call
while waiting for the answer. The host publishes the final message as
the reply and shows commentary separately as progress. If the turn succeeds
without a final message, save a short notice as the reply so redelivery
does not repeat the work.

```rbel code
; Only a matching terminal event can supply a reason. Provider error
; messages may contain private input. Never send them to the room.
(define-function report--failure (turn)
  (let info (record/get (record/get turn "error") "codexErrorInfo")
    (emit "failure"
      (if (= (record/get turn "status") "interrupted") "interrupted"
          (= info "unauthorized") "authentication"
          (= info "usageLimitExceeded") "usage_limit"
          (= info "contextWindowExceeded") "context_limit"
          (= info "serverOverloaded") "overloaded"
          "turn_failed"))))

(define-function respond (thread protocol current actions invocation uuid)
  (codex-app-server/operation-request "turn/start"
    (record/create "threadId" thread "input" (create--content current nil invocation)))
  (with (watch (create--turn-observer thread) notice "Completed without a text reply.")
    (if (= protocol "text") (codex-app-server/await-text thread "turn/start" watch nil report--failure notice)
        (codex-app-server/await-chat thread
          (function (call name args)
            (if (contains? '("cwr_list_actions" "cwr_invoke_action") name)
                (perform--action call name actions)
                (call--conversation-tool call name args uuid)))
          watch report--failure notice))))
```

## Resume from the last saved message

A delivery with `source` set to zero updates the thread without asking
for a reply. For a new request, the worker adds any missed history
first, then sends the current message and saves the answer with its
source ID.

On a retry, [`with-checkpoint`](codex-model.rbel.md) returns the saved
answer without starting another turn. A crash before the save can repeat
work. The [assistant test](../../../projects/teamworkloop/test_assistant.rbel.md)
uses a stand-in for Codex to exercise a restart.

When a mention needs new tools and has no saved answer, the worker
starts a fresh thread and replays the history in batches. It saves the
new thread only after the reply succeeds. If replay fails, the next
attempt can use the previous checkpoint.

```rbel code
(set active-thread nil)
(define-function ensure--thread (fields saved protocol upgrade)
  (unless active-thread
    (codex-app-server/initialize t)
    (set active-thread (connect--thread saved (record/get fields "instructions")
      (record/get fields "cwd") (identical? (record/get fields "writable") t)
      (record/get fields "model") (record/get fields "actions")
      (record/get fields "coordination")))
    (when (and upgrade (= active-thread (first (record/get fields "checkpoint"))))
      (error 'wrong-codex-thread))
    (unless (or saved upgrade) (emit "save" active-thread 0 protocol)))
  (when (and saved (not (= active-thread saved))) (error 'wrong-codex-thread)))
```

## Catch up between mentions

People can keep talking between mentions. The host uses the saved
position to supply the posts the coworker missed. The third part of
each message reference gives its number in the conversation.

At the start of history, include the parent post if the thread is a
replacement or the parent has attachments. Advance the saved message
number only after ordinary replay succeeds.

```rbel code
(define-function message-number (row)
  (let (author text quote ref source time files) row (third ref)))

(define-function replay--history (fields through protocol upgrade)
  (with (messages (record/get fields "messages") parent (record/get fields "parent")
         rows (when (pair? messages) messages)
         include-parent (and (= through 0) (pair? parent)
                             (or upgrade (pair? (first (drop parent 6))))))
    (inject--history active-thread (if include-parent (prepend rows parent) rows)
                    upgrade (or (record/get fields "actor") "assistant"))
    (when (and rows (not upgrade))
      (let last-id (message-number (first (reverse rows)))
        (emit "save" active-thread last-id protocol)))))
```

```rbel example=history-position
(message-number '("member" "Hello" null ("room" "message" 8) null 0 nil))
=> 8
```

## Deliver a request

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
            (let answer (respond active-thread protocol current actions
                                 (record/get fields "invocation") (identical? t (record/get fields "uuid")))
              (unless (and answer (string? answer)) (error 'missing-reply))
              (emit "save" active-thread source protocol answer)
              answer))))))
```

## Retry a delivery

Suppose message 42 asks for a reply. The worker saves the answer with
source 42 before it emits the result. If the host misses that result
and sends 42 again with the saved checkpoint, it gets the same answer.
In this example, starting another turn would raise an error.

```rbel example=retry-saved-answer
(codex-app-server/with-checkpoint
  (function (room) '("thread-7" 42 "cwr" "Build passed"))
  7 42
  (function (thread protocol through) (error 'unexpected-turn)))
=> "Build passed"
```

After [building the host](../../../projects/teamworkloop/README.md#start-the-host),
run `deno run -A projects/teamworkloop/test_checkpoint.ts` from the
repository root. The [test](../../../projects/teamworkloop/test_checkpoint.ts)
retries a delivery and checks that the stand-in for Codex receives no
new events.

## Run the worker

The host sends one delivery per line. `bel/whilet` binds each input line
to `line` and stops at end of input.

```rbel code
(bel/whilet line (rbel/read-line rbel/stdin)
  (emit "result" (serve-delivery (rbel/capability "read-value" line))))
```
