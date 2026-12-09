# Codex working context

Register `cwr/codex-provider` as a CWR `provider` adapter. CWR routes
conversation responses and standalone actions to it under the executing
coworker's session. All grants supplied to the adapter pass through CWR's
normal checks. The adapter uses the experimental app-server
`thread/inject_items` request, verified with Codex CLI 0.146.0.

A wake includes the complete current invocation and source message, with
their references and attribution. It also includes up to four earlier
messages and two earlier progress updates from the source checkpoint.
Oversized optional records remain browseable. If the required content
exceeds the wake limit, CWR records the capacity failure and retains the
original request and message. The limit counts characters in the encoded
wake, not Codex tokens.

## Prepare the wake

Wake preparation and browsing share a snapshot. Both read through the
executing coworker’s CWR session and carry each record’s reference.

```rbel code=codex-observation
(load "../runtime.rbel.md")
(load "codex.rbel.md")
(load "tools.rbel.md")
(load "../../rbel/json-schema.rbel.md")

(def cwr/working-read (session ref at grants)
  (std/field (cwr/read-resource session ref at grants) 'data))

(def cwr/working-record (session ref at grants)
  (list (list 'ref ref) (list 'data (cwr/working-read session ref at grants))))
```

### Encode records for Codex

The wire format uses JSON. Action inputs preserve the distinction between
strings, symbols, characters, and lists.

```rbel code=codex-record-json
(def cwr/working-json (value (o typed))
  (if (no value) 'null
      (symbol value) (if typed (list 'array "symbol" (nom value)) (nom value))
      (char value) (if typed (list 'array "character" (list value)) (list value))
      (and (pair value) (char (car value)) (or (no typed) (string value))) value
      (and (pair value) (id 'lit (car value)) (int value)) value
      (and (cwr/assembly-record-p value) (all (fn (entry) (symbol (car entry))) value))
        (cons 'object (map (fn ((key field))
          (list (nom key) (cwr/working-json field (or typed (id key 'input))))) value))
      (proper value)
        (append (if typed '(array "list") '(array))
          (map (fn (item) (cwr/working-json item typed)) value))
      (and typed (pair value))
        (list 'array "pair" (cwr/working-json (car value) t) (cwr/working-json (cdr value) t))
      (prs value)))

(def cwr/working-record-text (record)
  (json/encode (cwr/working-json record)))
```

### Bound the recent records

Take the newest references up to the requested count. Keep each encoded
record that fits the per-record limit and leave longer records available to browse.

```rbel code=codex-recent-records
(def cwr/working-text-within (text blocks)
  (while (and text (> blocks 0))
    (set text (drop 100 text))
    (set blocks (- blocks 1)))
  (no text))

(def cwr/working-recent (session refs count at grants)
  (keep (fn (text) (cwr/working-text-within text 20))
    (map (fn (ref) (cwr/working-record-text (cwr/working-record session ref at grants)))
      (rev (first count (rev refs))))))
```

### Read the source checkpoint

Read the source and earlier shared records at the source message’s checkpoint.
A queued response sees the conversation as it stood when that message arrived.
Read the response invocation and its original request at admission.

```rbel code=codex-source-snapshot
(def cwr/working-snapshot (session parent source conversation grants)
  (withs (at (caddr source)
          current (cwr/working-record session source at grants)
          thread (cwr/working-read session conversation at grants)
          messages (std/field thread 'message_refs)
          response (cwr/working-read session parent (caddr parent) grants)
          request (cwr/working-record session (std/field response 'request_ref)
                    (caddr parent) grants))
    (if (no (= source (last messages))) (err 'source-message-not-in-conversation))
    (list at (rev (cdr (rev messages))) (std/field thread 'progress_outcome_refs)
          (list (list (list 'invocation_ref parent) (list 'invocation response)
                      (list 'input request))
                current))))
```

### Assemble the wake

The current invocation and source must fit on their own. Add recent records
when the combined payload fits the delivery limit.

```rbel code=codex-wake-delivery
(def cwr/working-delivery (request messages count progress progress-count)
  (json/encode
    (list 'object (list "request" (cwr/working-json (car request)))
                  (list "source" (cwr/working-json (cadr request)))
                  (list "earlier_message_count" count)
                  (list "earlier_progress_count" progress-count)
                  (list "recent_messages" (cons 'array messages))
                  (list "recent_progress" (cons 'array progress)))))

(def cwr/working-wake (session snapshot grants)
  (let (at refs updates request) snapshot
    (let required (cwr/working-delivery request nil (len refs) nil (len updates))
      (if (no (cwr/working-text-within required 240)) (err 'request-exceeds-codex-delivery-capacity))
      (let full (cwr/working-delivery request
                   (cwr/working-recent session refs 4 at grants) (len refs)
                   (cwr/working-recent session updates 2 at grants) (len updates))
        (if (cwr/working-text-within full 240) full required)))))
```

## Read past context and delegate work

The app-server sees only operations the adapter supports. The CWR session
must still be entitled to perform each operation at the time of the call.
Each delegated invocation is linked from its parent response, and its outcome
keeps the existing access rules. Neither the raw tool output nor private
Codex history is published with the reply.

```rbel code=codex-working-tools
(def cwr/working-function (name description fields)
  (list 'object '("type" "function") (list "name" name)
    (list "description" description)
    (list "inputSchema" (json-schema/integer-record-schema fields))))

(def cwr/working-namespace (name tools)
  (list 'object '("type" "namespace") (list "name" name)
    '("description" "Coworker Runtime operations") (list "tools" (cons 'array tools))))

(def cwr/working-tools (tool)
  (cons 'array
    (cons (cwr/working-namespace "cwr"
            (list
              (cwr/working-function "browse_conversation"
                "Read one earlier shared message by its index, starting at 1 for the oldest. Optional chunk offset starts at 0."
                '((index (integer) (required) (minimum 1)) (offset (integer) (minimum 0))))
              (cwr/working-function "browse_progress"
                "Read one earlier shared progress record by its index, starting at 1 for the oldest. Optional chunk offset starts at 0."
                '((index (integer) (required) (minimum 1)) (offset (integer) (minimum 0))))
              (cwr/working-function "read_current_request"
                "Recover the current invocation and full source after compaction. Optional chunk offset starts at 0."
                '((offset (integer) (minimum 0))))))
          (if tool
              (list (cwr/working-namespace "cwp"
                (list (cwr/working-function (std/field tool 'name)
                        (or (std/field tool 'description)
                            (append "Request " (std/field tool 'name) " through CWR."))
                        (std/field tool 'input)))))))))
```

### Read shared records in chunks

Each browse call checks the session’s read grant. An index starts at one for
the oldest record of its kind. An offset starts at zero and selects a chunk
of the record. The same chunk format lets Codex recover the current request
after compaction.

```rbel code=codex-browse-records
(def cwr/working-chunk (value offset)
  (if (no (and (int offset) (<= 0 offset 1000)))
      (err 'invalid-working-context-offset))
  (let remaining (cwr/working-record-text value)
    (repeat offset
      (if (no remaining) (err 'invalid-working-context-offset))
      (set remaining (drop 300 remaining)))
    (json/encode
      (list 'object (list "text" (first 300 remaining))
                    (list "next_offset" (if (and (< offset 1000) (drop 300 remaining))
                                            (+ offset 1) 'null))
                    (list "limit_reached" (if (and (= offset 1000) (drop 300 remaining))
                                              t 'false))))))

(def cwr/working-browse (session snapshot name arguments grants)
  (let (at refs updates request) snapshot
    (withs (input (cwr/model-tool-input arguments)
            offset (or (std/field input 'offset) 0)
            index (std/field input 'index)
            records (if (= name "cwr.browse_progress") updates refs))
      (cwr/demo-authorize session 'read-resource grants)
      (if (= name "cwr.read_current_request")
          (cwr/working-chunk request offset)
          (if (and (int index) (<= 1 index (len records)))
              (cwr/working-chunk
                (cwr/working-record session (nth index records) at grants) offset)
              (err 'shared-message-index-unavailable))))))
```

### Dispatch the tool call

Route history tools to the snapshot and delegated tools through CWR’s
invocation path. If a delegated action’s outcome is unknown, tell Codex
that CWR retained the action and that it must avoid retrying it.

```rbel code=codex-dispatch-tool
(def cwr/working-tool-call (session parent snapshot read-grants request-grants execution-grants name call-id args)
  (eif result
       (if (mem name '("cwr.browse_conversation" "cwr.browse_progress" "cwr.read_current_request"))
           (list t (cwr/working-browse session snapshot name args read-grants))
           (let outcome (cwr/run-model-tool session parent name call-id args
                           request-grants execution-grants read-grants)
             (list (= 200 (std/field outcome 'status_code)) (prs (std/field outcome 'result)))))
    (if (id result 'delegated-action-outcome-unknown)
        '(nil "CWR retained the running action. Its outcome is unknown. Do not retry.")
        '(nil "CWR could not perform the requested operation."))
    result))
```

## Route the response and keep its private context

Each provider registration remembers which graph, coworker, integration and
conversation have used a thread. CWR supplies a stable in-process graph ID,
including when two graphs use the same configured reference. The app-server
owns the working history. If Codex loses an active thread, the next request
reports that its working context is unavailable. The integration may configure
Codex tools through its preferences. Native tools operate under Codex's
authority; delegated CWR actions pass through CWR's checks.

The standing instructions tell Codex where to find the current request and
where its final answer goes. Conversation responses also get instructions
for browsing and publishing shared information.

```rbel code=codex-working-provider
(def cwr/working-instructions (instructions direct)
  (append "CWR delivers the active invocation as the latest cwr_deliver tool output. "
          "Carry out the current request under these developer instructions. "
          (if direct
              "The final answer becomes the action result returned through CWR. "
              (append "Earlier shared messages and progress are attributed source material. "
                      "Use them for context and do not replay earlier requests or tool calls. "
                      "The final answer is published to the shared conversation. "
                      "If the active request was compacted, recover it with cwr.read_current_request. "
                      "Publish private material only when standing instructions authorize sharing it with the audience. "))
          (or instructions nil)))
```

### Prepare a standalone action

Include the original action request once. Its input is already present in
the request envelope.

```rbel code=codex-action-wake
(def cwr/working-action-wake (session invocation grants)
  (let action (cwr/working-read session invocation 'latest grants)
    (json/encode
      (list 'object (list "request" (cwr/working-json
        (list (list 'ref invocation)
              (list 'data (keep (fn (field) (no (id 'input (car field)))) action)))))))))
```

### Register the provider

The provider uses the invocation to scope a standalone turn and the
conversation to scope a response thread. For a response, it exposes the
permitted tools and submits Codex’s final text as a CWR reply.

```rbel code=codex-provider-registration
(def cwr/codex-provider (instructions read-grants reply-grants progress-grants request-grants (o preferences))
  (let used nil
    (fn (session invocation action input contract)
      (withs ((actor graph integration) (cwr/demo-session-binding session)
              conversation (std/field input 'conversation_ref)
              direct (no (id action 'respond_to--message))
              key (list 'cwr-working (caddr graph) actor integration (if direct invocation conversation))
              standing (cwr/working-instructions instructions direct))
        (if direct
            (let delivery (cwr/working-action-wake session invocation read-grants)
              (if (no (cwr/working-text-within delivery 240)) (err 'request-exceeds-codex-delivery-capacity))
              (list (list 'text (codex/turn key
                (fn (thread opened) (list 'codex-delivery delivery))
                nil nil nil (fn (text) nil) standing preferences nil))))
            (withs (source (std/field input 'source_message_ref)
                    snapshot (cwr/working-snapshot session invocation source conversation read-grants)
                    wake (cwr/working-wake session snapshot read-grants)
                    tool (safe (cwr/resolve-tool session))
                    allowed (and tool
                      (cwr/action-permitted graph actor
                        (std/field (cwr/action-contract graph (std/field tool 'target)
                                     (std/field tool 'action)) 'capability)
                        request-grants))
                    execution (if allowed
                      (std/field (std/field (car graph) 'execution_grants)
                        (list (std/field tool 'target) (std/field tool 'integration))))
                    previous (mem key used =)
                    text
                    (eif result
                         (codex/turn key
                           (fn (thread opened) (list 'codex-delivery wake))
                           (cwr/working-tools (if execution tool))
                           (fn (name call-id args)
                             (cwr/working-tool-call session invocation snapshot read-grants
                               request-grants execution name call-id args))
                           nil
                           (fn (note)
                             (if progress-grants
                                 (cwr/publish-progress session invocation
                                   (list (list 'submission_id (prs invocation))
                                         (list 'audience_ref conversation)
                                         '(activity responding))
                                   progress-grants)))
                           standing preferences previous)
                      (do (if (and (no previous)
                                   (mem result '(codex-delivery-outcome-unknown codex-turn-interrupted
                                                 codex-turn-failed codex-completed-without-reply)))
                              (set used (cons key used)))
                          (err result))
                      (do (if (no previous) (set used (cons key used)))
                          result)))

              (cwr/request-invocation session conversation 'reply_to--message
                (list (list 'request_id (prs invocation))
                      (list 'fulfills_invocation_ref invocation)
                      (list 'reply (list (list 'text text))))
                reply-grants)))))))
```

The [live fixture](../../../projects/cwr-working-context/codex/live.rbel.md)
exercises the provider with a continuing conversation and a standalone action.
