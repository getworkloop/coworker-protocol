# Codex adapter

The Codex execution adapter runs turns through the app-server.
`codex-app-server/turn` takes a conversation key and a prompt. It starts the app-server
on demand and reuses one healthy child. A conversation keeps its Codex thread
while its tool declarations stay the same. Threads belong to the child that
created them. `codex-app-server/shutdown` releases the child and its threads.

The caller controls the conversation key, prompts, tool execution, and progress.
The adapter registers the provided tool declarations with Codex and invokes the
caller's callback with the qualified name, call ID, and decoded JSON arguments.
The callback returns a success flag and result text. An optional output schema
controls the model's final output format, and the caller interprets that output.

## Hold the process state

The app-server exchanges JSON objects over its standard input and output.
Loading the adapter initializes the process and thread bindings. Reloading
keeps the existing child and its threads.

```rbel code=codex-process
(if (no (get 'codex-app-server/server globe id))
    (do (set codex-app-server/server nil)
        (set codex-app-server/healthy nil)
        (set codex-app-server/in-callback nil)
        (set codex-app-server/cwd nil)
        (set codex-app-server/threads nil)
        (set codex-app-server/request-id nil)))

```

Shutdown stops and waits for the child, closes its streams, and clears the
threads. A protocol failure uses the same cleanup before raising an error.

```rbel code=codex-shutdown
(def codex-app-server/shutdown ()
  (if codex-app-server/in-callback (err 'codex-callback-cannot-stop-server))
  (if codex-app-server/server
      (let (process read-output write-input errors) codex-app-server/server
        (set codex-app-server/server nil)
        (subprocess/kill process t)
        (subprocess/wait process)
        (cls write-input)
        (cls read-output)))
  (set codex-app-server/healthy nil)
  (set codex-app-server/threads nil)
  nil)

(def codex-app-server/fail (reason)
  (codex-app-server/shutdown)
  (err reason))

(def codex-app-server/healthy-p ()
  (and codex-app-server/healthy (id 'running (subprocess/status (car codex-app-server/server)))))

```

## Exchange requests

Codex receives one JSON object per line. The adapter keeps request ID digits
least significant first so it can carry across a run of nines without growing
a Bel integer. It reverses the digits when sending the ID.

```rbel code=codex-request
(def codex-app-server/field (object key)
  (if (and (pair object) (id (car object) 'object))
      (std/field (cdr object) key)))

(def codex-app-server/send (message)
  (let encoded (json/encode message)
    (let output (caddr codex-app-server/server)
      (rbel/write-text encoded output)
      (rbel/write-text (list \lf) output))))

(def codex-app-server/next-id (digits)
  (if (no digits) "1"
      (id (car digits) \9) (cons \0 (codex-app-server/next-id (cdr digits)))
      (cons (cadr (mem (car digits) "0123456789")) (cdr digits))))

(def codex-app-server/request (method params)
  (set codex-app-server/request-id (codex-app-server/next-id codex-app-server/request-id))
  (let request (append "rbel-" (rev codex-app-server/request-id))
    (codex-app-server/send (list 'object (list "id" request)
                      (list "method" method) (list "params" params)))
    request))

```

A response echoes the request ID and omits the method field. A server request
can use the same ID, so the adapter checks both fields before taking the result.
Initialization and thread setup use a 30-second deadline.

```rbel code=codex-response
(def codex-app-server/receive ((o deadline))
  (let line (subprocess/read-line (cadr codex-app-server/server) deadline)
    (if (id line 'timeout) 'timeout
        line (json/decode line)
        (codex-app-server/fail 'codex-app-server-closed))))

(def codex-app-server/response-p (message request)
  (and (no (codex-app-server/field message "method"))
       (= request (codex-app-server/field message "id"))))

(def codex-app-server/result (message)
  (or (codex-app-server/field message "result") (codex-app-server/fail 'codex-request-failed)))

(def codex-app-server/reject-unsupported-request (message)
  (codex-app-server/send
    (list 'object (list "id" (codex-app-server/field message "id"))
      (list "error" (list 'object (list "code" (list 'number "-32601"))
        '("message" "Unsupported server request"))))))

(def codex-app-server/call (method params)
  (withs (request (codex-app-server/request method params)
          deadline (rbel/deadline 30)
          message (codex-app-server/receive deadline))
    (while (and (no (id message 'timeout)) (no (codex-app-server/response-p message request)))
      (if (and (codex-app-server/field message "method")
               (codex-app-server/field message "id"))
          (codex-app-server/reject-unsupported-request message))
      (set message (codex-app-server/receive deadline)))
    (if (id message 'timeout) (codex-app-server/fail 'codex-app-server-timed-out))
    (codex-app-server/result message)))

```

```rbel example=codex-response-id
(codex-app-server/response-p '(object ("id" "rbel-10") ("result" (object))) "rbel-10")
=> t

(codex-app-server/response-p '(object ("id" "rbel-10") ("method" "item/tool/call")) "rbel-10")
=> nil
```

## Start and initialize Codex

Reuse the child when it is healthy. Otherwise stop the old child, start Codex,
and complete the initialization handshake. The child inherits stderr so
diagnostics can drain independently of the JSON stream.

```rbel code=codex-initialize
(def codex-app-server/ensure-server ()
  (if (no (codex-app-server/healthy-p))
      (do
        (codex-app-server/shutdown)
        (if (no codex-app-server/cwd) (set codex-app-server/cwd (rbel/temp-directory)))
        (set codex-app-server/server (subprocess/start nil nil 'inherit
                            (or (rbel/getenv "RBEL_CODEX") "codex")
                            "app-server" "--listen" "stdio://"))
        (set codex-app-server/request-id nil)
        (codex-app-server/call "initialize"
          '(object
             ("clientInfo" (object ("name" "rbel_codex") ("title" "RBel") ("version" "0.1.0")))
             ("capabilities" (object ("experimentalApi" t)))))
        (codex-app-server/send '(object ("method" "initialized"))))))
```

## Threads

Threads are ephemeral and use an empty working directory. The adapter selects
the default model advertised by the app-server. The integration may supply
Codex configuration and thread settings in preferences. Omitted settings are
left to Codex's normal configuration and defaults. The `config` preference is
a JSON object using Codex configuration keys, including feature and MCP settings.
Thread settings `approval-policy`, `sandbox`, `environments`, and
`runtime-workspace-roots` map to their app-server equivalents.

```rbel code=codex-threads
(def codex-app-server/thread-options (preferences)
  (keep (fn (entry) entry)
    (map (fn ((key wire))
           (let entry (find (fn (item) (id key (car item))) preferences)
             (if entry (list wire (cadr entry)))))
         '((config "config") (approval-policy "approvalPolicy")
           (sandbox "sandbox") (environments "environments")
           (runtime-workspace-roots "runtimeWorkspaceRoots")))))

(def codex-app-server/start-thread (tools instructions (o preferences))
  (withs (models (codex-app-server/field (codex-app-server/call "model/list" '(object)) "data")
          default (find (fn (model) (id t (codex-app-server/field model "isDefault"))) (cdr models))
          model (or (std/field preferences 'model) (codex-app-server/field default "model") (codex-app-server/fail 'codex-no-default-model))
          result (codex-app-server/call "thread/start"
                   (append '(object ("ephemeral" t))
                           (list (list "cwd" codex-app-server/cwd) (list "model" model)
                                 (list "dynamicTools" tools))
                           (codex-app-server/thread-options preferences)
                           (if instructions (list (list "developerInstructions" instructions)))))
          thread (or (codex-app-server/field (codex-app-server/field result "thread") "id")
                     (codex-app-server/fail 'codex-missing-thread-id)))
    thread))

(def codex-app-server/serialize-output (value)
  (if (string value) value (json/encode value)))

(def codex-app-server/output-fits-p (value blocks)
  (let text (codex-app-server/serialize-output value)
    (while (and text (> blocks 0))
      (set text (drop 100 text))
      (set blocks (- blocks 1)))
    (no text)))

(def codex-app-server/inject-delivery (thread name arguments output)
  (let call-id (append "delivery-" (rev (codex-app-server/next-id codex-app-server/request-id)))
    (codex-app-server/call "thread/inject_items"
      (list 'object (list "threadId" thread)
        (list "items" (list 'array
          (list 'object '("type" "function_call") (list "name" name)
                        (list "arguments" arguments) (list "call_id" call-id))
          (list 'object '("type" "function_call_output") (list "call_id" call-id)
                        (list "output" (codex-app-server/serialize-output output)))))))))

(def codex-app-server/start-turn (thread prompt schema (o reasoning-effort) (o empty-input))
  (codex-app-server/request "turn/start"
    (append (list 'object (list "threadId" thread)
                (list "input" (if empty-input
                    '(array)
                    (list 'array (list 'object '("type" "text")
                                       (list "text" prompt) '("text_elements" (array)))))))
            (if schema (list (list "outputSchema" schema)))
            (if reasoning-effort (list (list "effort" reasoning-effort))))))

```

```rbel example=codex-thread-options
(codex-app-server/thread-options nil)
=> nil

(codex-app-server/thread-options '((config (object ("web_search" "live") ("features.shell_tool" false)))
                        (approval-policy "never") (environments (array))))
=> (("config" (object ("web_search" "live") ("features.shell_tool" false))) ("approvalPolicy" "never") ("environments" (array)))
```

## Deliver tool calls

The adapter invokes progress and tool callbacks while it owns the active turn.
The guard clears on return or error and prevents callbacks from starting a
nested turn or stopping the child.

```rbel code=codex-turn-events
(def codex-app-server/invoke-callback (callback arguments)
  (set codex-app-server/in-callback t)
  (eif result (apply callback arguments)
    (do (set codex-app-server/in-callback nil) (err result))
    (do (set codex-app-server/in-callback nil) result)))

(def codex-app-server/progress (text)
  (rbel/write-text (append text (list \lf)) rbel/stderr))

```

Codex receives a success flag and text for each tool request. Dispatch
requires an active turn, a callback, and a matching declaration.

```rbel code=codex-tool-result
(def codex-app-server/tool-result (message result)
  (codex-app-server/send
    (list 'object (list "id" (codex-app-server/field message "id"))
      (list "result" (list 'object (list "success" (if (car result) t 'false))
        (list "contentItems" (list 'array
          (list 'object '("type" "inputText") (list "text" (cadr result))))))))))

(def codex-app-server/tool-declared-p (tools namespace name)
  (some (fn (tool)
          (with (type (codex-app-server/field tool "type") tool-name (codex-app-server/field tool "name"))
            (if namespace
                (and (= type "namespace") (= tool-name namespace)
                     (some (fn (entry) (= name (codex-app-server/field entry "name")))
                           (cdr (codex-app-server/field tool "tools"))))
                (and (= type "function") (= tool-name name)))))
        (cdr tools)))

(def codex-app-server/tool-call (message params active tools callback)
  (let result
       (if (no active) '(nil "tool-call-not-active")
           (no callback) '(nil "tool-unavailable")
           (withs (namespace-value (codex-app-server/field params "namespace")
                   namespace (if (string namespace-value) namespace-value)
                   name (codex-app-server/field params "tool")
                   call-id (codex-app-server/field params "callId"))
             (if (no (and name (string name) call-id (string call-id)))
                   '(nil "invalid-tool-call")
                 (no (codex-app-server/tool-declared-p tools namespace name))
                   '(nil "tool-unavailable")
                 (callback (if namespace (append namespace "." name) name)
                           call-id (codex-app-server/field params "arguments")))))
    (codex-app-server/tool-result message result)))

(def codex-app-server/text-p (text)
  (and (string text) (some (fn (character) (no (whitec character))) text)))

```

Within a turn, an identical delivery gets the previous result. Reusing a
call ID with different input produces an unsuccessful result.

```rbel code=codex-tool-deliveries
(def codex-app-server/tool-deliveries (callback)
  (let calls nil
    (fn (name call-id arguments)
      (let known (std/field calls call-id)
        (if known
            (if (= (car known) (list name arguments))
                (cadr known)
                '(nil "tool-call-id-conflict"))
            (let result (codex-app-server/invoke-callback callback (list name call-id arguments))
              (set calls (cons (list call-id (list (list name arguments) result)) calls))
              result))))))

```

## Follow the active turn

The adapter holds early events for the thread until the acknowledgement
identifies the active turn. It then matches replies and calls to that turn.
Unsupported server requests, including approval requests, receive a protocol
error rather than waiting indefinitely. This client does not grant approvals.

```rbel code=codex-receive-turn
(def codex-app-server/terminal-failure (reason retain-thread)
  (if retain-thread
      (do (set codex-app-server/healthy t) (err reason))
      (codex-app-server/fail reason)))

(def codex-app-server/receive-turn (thread request tools callback progress announced (o retain-thread))
  (with (turn nil early nil finished nil reply nil
         acknowledgement (rbel/deadline 30)
         progress-deadline (if (no announced) (rbel/deadline 8)))
    (while (or (no finished) early)
      (let message
           (if (and turn early) (let next (car early) (set early (cdr early)) next)
               (codex-app-server/receive (or progress-deadline (if (no turn) acknowledgement))))
        (if (id message 'timeout)
              (if progress-deadline
                  (set progress-deadline nil)
                  (codex-app-server/fail 'codex-turn-acknowledgement-timed-out))
            (and (no turn) (codex-app-server/response-p message request))
              (do (set turn (or (codex-app-server/field (codex-app-server/field (codex-app-server/result message) "turn") "id")
                                (codex-app-server/fail 'codex-missing-turn-id)))
                  (set early (rev early)))
            (withs (method (codex-app-server/field message "method")
                    params (codex-app-server/field message "params")
                    same-thread (= thread (codex-app-server/field params "threadId"))
                    completed (codex-app-server/field params "turn")
                    active (and turn same-thread (= turn (codex-app-server/field params "turnId"))))
              (if (and method (codex-app-server/field message "id")
                       (no (= method "item/tool/call")))
                    (codex-app-server/reject-unsupported-request message)
                  (and (no turn) same-thread)
                    (set early (cons message early))
                  (= method "item/tool/call")
                    (codex-app-server/tool-call message params (and active (no finished)) tools callback)
                  (and active (= method "item/completed"))
                    (withs (item (codex-app-server/field params "item") text (codex-app-server/field item "text"))
                      (if (and (= "agentMessage" (codex-app-server/field item "type")) (codex-app-server/text-p text))
                          (if (= "commentary" (codex-app-server/field item "phase"))
                              (do (codex-app-server/invoke-callback progress (list text)) (set progress-deadline nil))
                              (set reply text))))
                  (and turn same-thread (= method "turn/completed")
                       (= turn (codex-app-server/field completed "id")))
                    (set finished completed))))))
    (let status (codex-app-server/field finished "status")
      (if (= "interrupted" status) (codex-app-server/terminal-failure 'codex-turn-interrupted retain-thread)
          (= "failed" status) (codex-app-server/terminal-failure 'codex-turn-failed retain-thread)
          (no (= "completed" status)) (codex-app-server/fail 'codex-unknown-turn-status)
          (or reply (codex-app-server/terminal-failure 'codex-completed-without-reply retain-thread))))))

```

## Run a turn

A conversation, its tool declarations, and its standing instructions identify a thread.
A caller can supply text or build the input once the adapter knows the thread ID
and whether it just opened that thread. A callback may return
`(codex-delivery name arguments output)` to inject one matched tool exchange before starting a
turn with empty user input. Structured output is encoded as JSON text; text
is passed through. An optional continuation requirement refuses to
start a replacement thread. Once a turn returns a reply, the adapter marks the child healthy for reuse.

```rbel code=codex-turn
(def codex-app-server/turn (conversation-key prompt (o declarations) (o callback)
                 (o output-schema) (o progress codex-app-server/progress) (o instructions) (o preferences)
                 (o require-existing))
  (if codex-app-server/in-callback (err 'codex-turn-already-running))
  (withs (cold (no (codex-app-server/healthy-p))
          tools (or declarations '(array))
          key (list conversation-key tools instructions preferences))
    (if (and require-existing (or cold (no (std/field codex-app-server/threads key))))
        (err 'codex-working-context-unavailable))
    (codex-app-server/ensure-server)
    (set codex-app-server/healthy nil)
    (withs (existing (std/field codex-app-server/threads key)
            thread (or existing
                     (do (let opened (codex-app-server/start-thread tools instructions preferences)
                           (set codex-app-server/threads (cons (list key opened) codex-app-server/threads))
                           opened)))
            input (if (string prompt) prompt
                      (codex-app-server/invoke-callback prompt (list thread (no existing))))
            synthetic (and (pair input) (id 'codex-delivery (car input)))
            effort (std/field preferences 'reasoning-effort))
      (if synthetic (codex-app-server/inject-delivery thread (cadr input) (caddr input)
                        (cadr (cddr input))))
      (eif reason
           (let request (codex-app-server/start-turn thread input output-schema
                           (if effort (if (symbol effort) (prs effort) effort)) synthetic)
             (codex-app-server/receive-turn thread request tools
               (if (and callback (cdr tools)) (codex-app-server/tool-deliveries callback))
               progress (no existing) synthetic))
        (if (and synthetic (no (codex-app-server/healthy-p)))
            (err 'codex-delivery-outcome-unknown)
            (err reason))
        (do (set codex-app-server/healthy t) reason)))))

```

Run the [live Roller walkthrough](../../cwp/text-adventuring/live-roller-tool.rbel.md)
to follow two calls through CWR and confirm both turns use the same child.
