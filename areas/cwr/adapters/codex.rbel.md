# Codex adapter

The Codex execution adapter runs turns through the app-server.
`codex/turn` takes a conversation key and a prompt. It starts the app-server
on demand and reuses one healthy child. A conversation keeps its Codex thread
while its tool declarations stay the same. Threads belong to the child that
created them. `codex/shutdown` releases the child and its threads.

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
(if (no (get 'codex/server globe id))
    (do (set codex/server nil)
        (set codex/healthy nil)
        (set codex/in-callback nil)
        (set codex/cwd nil)
        (set codex/threads nil)
        (set codex/request-id nil)))

```

Shutdown stops and waits for the child, closes its streams, and clears the
threads. A protocol failure uses the same cleanup before raising an error.

```rbel code=codex-shutdown
(def codex/shutdown ()
  (if codex/in-callback (err 'codex-callback-cannot-stop-server))
  (if codex/server
      (let (process read-output write-input errors) codex/server
        (set codex/server nil)
        (subprocess/kill process t)
        (subprocess/wait process)
        (cls write-input)
        (cls read-output)))
  (set codex/healthy nil)
  (set codex/threads nil)
  nil)

(def codex/fail (reason)
  (codex/shutdown)
  (err reason))

(def codex/healthy-p ()
  (and codex/healthy (id 'running (subprocess/status (car codex/server)))))

```

## Exchange requests

Codex receives one JSON object per line. The adapter keeps request ID digits
least significant first so it can carry across a run of nines without growing
a Bel integer. It reverses the digits when sending the ID.

```rbel code=codex-request
(def codex/field (object key)
  (if (and (pair object) (id (car object) 'object))
      (std/field (cdr object) key)))

(def codex/send (message)
  (let encoded (json/encode message)
    (let output (caddr codex/server)
      (rbel/write-text encoded output)
      (rbel/write-text (list \lf) output))))

(def codex/next-id (digits)
  (if (no digits) "1"
      (id (car digits) \9) (cons \0 (codex/next-id (cdr digits)))
      (cons (cadr (mem (car digits) "0123456789")) (cdr digits))))

(def codex/request (method params)
  (set codex/request-id (codex/next-id codex/request-id))
  (let request (append "rbel-" (rev codex/request-id))
    (codex/send (list 'object (list "id" request)
                      (list "method" method) (list "params" params)))
    request))

```

A response echoes the request ID and omits the method field. A server request
can use the same ID, so the adapter checks both fields before taking the result.
Initialization and thread setup use a 30-second deadline.

```rbel code=codex-response
(def codex/receive ((o deadline))
  (let line (subprocess/read-line (cadr codex/server) deadline)
    (if (id line 'timeout) 'timeout
        line (json/decode line)
        (codex/fail 'codex-app-server-closed))))

(def codex/response-p (message request)
  (and (no (codex/field message "method"))
       (= request (codex/field message "id"))))

(def codex/result (message)
  (or (codex/field message "result") (codex/fail 'codex-request-failed)))

(def codex/call (method params)
  (withs (request (codex/request method params)
          deadline (rbel/deadline 30)
          message (codex/receive deadline))
    (while (and (no (id message 'timeout)) (no (codex/response-p message request)))
      (set message (codex/receive deadline)))
    (if (id message 'timeout) (codex/fail 'codex-app-server-timed-out))
    (codex/result message)))

```

```rbel example=codex-response-id
(codex/response-p '(object ("id" "rbel-10") ("result" (object))) "rbel-10")
=> t

(codex/response-p '(object ("id" "rbel-10") ("method" "item/tool/call")) "rbel-10")
=> nil
```

## Start and initialize Codex

Reuse the child when it is healthy. Otherwise stop the old child, start Codex,
and complete the initialization handshake. The child inherits stderr so
diagnostics can drain independently of the JSON stream.

```rbel code=codex-initialize
(def codex/ensure-server ()
  (if (no (codex/healthy-p))
      (do
        (codex/shutdown)
        (if (no codex/cwd) (set codex/cwd (rbel/temp-directory)))
        (set codex/server (subprocess/start nil nil 'inherit
                            (or (rbel/getenv "RBEL_CODEX") "codex")
                            "app-server" "--listen" "stdio://"))
        (set codex/request-id nil)
        (codex/call "initialize"
          '(object
             ("clientInfo" (object ("name" "rbel_codex") ("title" "RBel") ("version" "0.1.0")))
             ("capabilities" (object ("experimentalApi" t)))))
        (codex/send '(object ("method" "initialized"))))))
```

## Threads

Threads are ephemeral and use an empty working directory. The adapter selects
the default model advertised by the app-server. Each thread carries the tool
declarations selected for its conversation and runs with read-only access,
approvals disabled, and shell execution and web search disabled.

```rbel code=codex-threads
(def codex/thread-config (restricted)
  (append
    '(object ("features.shell_tool" false)
             ("features.unified_exec" false)
             ("web_search" "disabled"))
    (if restricted
        (let servers (codex/field (codex/field
                       (codex/call "config/read" '(object)) "config") "mcp_servers")
          (append
            '(("features.apps" false) ("features.plugins" false)
              ("features.in_app_browser" false) ("features.hooks" false)
              ("features.multi_agent" false) ("features.skill_search" false)
              ("features.skill_mcp_dependency_install" false))
            (list (list "mcp_servers"
              (cons 'object (map (fn (entry)
                (list (car entry) '(object ("enabled" false)))) (cdr servers))))))))))

(def codex/check-thread-tools (thread)
  (with (cursor nil more t)
    (while more
      (let result (codex/call "mcpServerStatus/list"
                    (append (list 'object (list "threadId" thread))
                      (if cursor (list (list "cursor" cursor)))))
        (let servers (codex/field result "data")
          (if (no (and (id 'array (car servers))
                    (all (fn (server)
                           (and (= '(object) (codex/field server "tools"))
                                (= '(array) (codex/field server "resources"))
                                (= '(array) (codex/field server "resourceTemplates"))))
                         (cdr servers))))
              (codex/fail 'codex-ambient-tools-unavailable)))
        (set cursor (codex/field result "nextCursor"))
        (set more (and cursor (string cursor)))))))

(def codex/start-thread (tools instructions (o requested-model) (o restricted))
  (withs (models (codex/field (codex/call "model/list" '(object)) "data")
          default (find (fn (model) (id t (codex/field model "isDefault"))) (cdr models))
          model (or requested-model (codex/field default "model") (codex/fail 'codex-no-default-model))
          result (codex/call "thread/start"
                   (append '(object ("ephemeral" t) ("approvalPolicy" "never")
                             ("sandbox" "read-only"))
                           (list (list "cwd" codex/cwd) (list "model" model)
                                 (list "config" (codex/thread-config restricted))
                                 (list "dynamicTools" tools))
                           (if restricted '(("environments" (array)) ("runtimeWorkspaceRoots" (array))))
                           (if instructions (list (list "developerInstructions" instructions)))))
          thread (or (codex/field (codex/field result "thread") "id")
                     (codex/fail 'codex-missing-thread-id)))
    (if restricted (codex/check-thread-tools thread))
    thread))

(def codex/inject-delivery (thread text)
  (let call-id (append "cwr-delivery-" (rev (codex/next-id codex/request-id)))
    (codex/call "thread/inject_items"
      (list 'object (list "threadId" thread)
        (list "items" (list 'array
          (list 'object '("type" "function_call") '("name" "cwr_deliver")
                        '("arguments" "{}") (list "call_id" call-id))
          (list 'object '("type" "function_call_output") (list "call_id" call-id)
                        (list "output" text))))))))

(def codex/start-turn (thread prompt schema (o reasoning-effort) (o empty-input))
  (codex/request "turn/start"
    (append (list 'object (list "threadId" thread)
                (list "input" (if empty-input
                    '(array)
                    (list 'array (list 'object '("type" "text")
                                       (list "text" prompt) '("text_elements" (array)))))))
            (if schema (list (list "outputSchema" schema)))
            (if reasoning-effort (list (list "effort" reasoning-effort))))))

```

## Deliver tool calls

The adapter invokes progress and tool callbacks while it owns the active turn.
The guard clears on return or error and prevents callbacks from starting a
nested turn or stopping the child.

```rbel code=codex-turn-events
(def codex/invoke-callback (callback arguments)
  (set codex/in-callback t)
  (eif result (apply callback arguments)
    (do (set codex/in-callback nil) (err result))
    (do (set codex/in-callback nil) result)))

(def codex/progress (text)
  (rbel/write-text (append text (list \lf)) rbel/stderr))

```

Codex receives a success flag and text for each tool request. Dispatch
requires an active turn, a callback, and a matching declaration.

```rbel code=codex-tool-result
(def codex/tool-result (message result)
  (codex/send
    (list 'object (list "id" (codex/field message "id"))
      (list "result" (list 'object (list "success" (if (car result) t 'false))
        (list "contentItems" (list 'array
          (list 'object '("type" "inputText") (list "text" (cadr result))))))))))

(def codex/tool-declared-p (tools namespace name)
  (some (fn (tool)
          (with (type (codex/field tool "type") tool-name (codex/field tool "name"))
            (if namespace
                (and (= type "namespace") (= tool-name namespace)
                     (some (fn (entry) (= name (codex/field entry "name")))
                           (cdr (codex/field tool "tools"))))
                (and (= type "function") (= tool-name name)))))
        (cdr tools)))

(def codex/tool-call (message params active tools callback)
  (let result
       (if (no active) '(nil "Tool call does not belong to the active turn")
           (no callback) '(nil "Tool is unavailable for this turn")
           (withs (namespace-value (codex/field params "namespace")
                   namespace (if (string namespace-value) namespace-value)
                   name (codex/field params "tool")
                   call-id (codex/field params "callId"))
             (if (no (and name (string name) call-id (string call-id)))
                   '(nil "Missing tool name or call ID")
                 (no (codex/tool-declared-p tools namespace name))
                   '(nil "Tool is unavailable for this turn")
                 (callback (if namespace (append namespace "." name) name)
                           call-id (codex/field params "arguments")))))
    (codex/tool-result message result)))

(def codex/text-p (text)
  (and (string text) (some (fn (character) (no (whitec character))) text)))

```

Within a turn, an identical delivery gets the previous result. Reusing a
call ID with different input produces an unsuccessful result.

```rbel code=codex-tool-deliveries
(def codex/tool-deliveries (callback)
  (let calls nil
    (fn (name call-id arguments)
      (let known (std/field calls call-id)
        (if known
            (if (= (car known) (list name arguments))
                (cadr known)
                '(nil "Tool call ID was reused with different input"))
            (let result (codex/invoke-callback callback (list name call-id arguments))
              (set calls (cons (list call-id (list (list name arguments) result)) calls))
              result))))))

```

## Follow the active turn

The adapter holds early events for the thread until the acknowledgement
identifies the active turn. It then matches replies and calls to that turn.

```rbel code=codex-receive-turn
(def codex/terminal-failure (reason retain-thread)
  (if retain-thread
      (do (set codex/healthy t) (err reason))
      (codex/fail reason)))

(def codex/receive-turn (thread request tools callback progress announced (o retain-thread))
  (with (turn nil early nil finished nil reply nil
         acknowledgement (rbel/deadline 30)
         progress-deadline (if (no announced) (rbel/deadline 8)))
    (while (or (no finished) early)
      (let message
           (if (and turn early) (let next (car early) (set early (cdr early)) next)
               (codex/receive (or progress-deadline (if (no turn) acknowledgement))))
        (if (id message 'timeout)
              (if progress-deadline
                  (do (codex/invoke-callback progress '("I’m working through what happens next."))
                      (set progress-deadline nil))
                  (codex/fail 'codex-turn-acknowledgement-timed-out))
            (and (no turn) (codex/response-p message request))
              (do (set turn (or (codex/field (codex/field (codex/result message) "turn") "id")
                                (codex/fail 'codex-missing-turn-id)))
                  (set early (rev early)))
            (withs (method (codex/field message "method")
                    params (codex/field message "params")
                    same-thread (= thread (codex/field params "threadId"))
                    completed (codex/field params "turn")
                    active (and turn same-thread (= turn (codex/field params "turnId"))))
              (if (and (no turn) same-thread)
                    (set early (cons message early))
                  (= method "item/tool/call")
                    (codex/tool-call message params (and active (no finished)) tools callback)
                  (and active (= method "item/completed"))
                    (withs (item (codex/field params "item") text (codex/field item "text"))
                      (if (and (= "agentMessage" (codex/field item "type")) (codex/text-p text))
                          (if (= "commentary" (codex/field item "phase"))
                              (do (codex/invoke-callback progress (list text)) (set progress-deadline nil))
                              (set reply text))))
                  (and turn same-thread (= method "turn/completed")
                       (= turn (codex/field completed "id")))
                    (set finished completed))))))
    (let status (codex/field finished "status")
      (if (= "interrupted" status) (codex/terminal-failure 'codex-turn-interrupted retain-thread)
          (= "failed" status) (codex/terminal-failure 'codex-turn-failed retain-thread)
          (no (= "completed" status)) (codex/fail 'codex-unknown-turn-status)
          (or reply (codex/terminal-failure 'codex-completed-without-reply retain-thread))))))

```

## Run a turn

A conversation, its tool declarations, and its standing instructions identify a thread.
A caller can supply text or build the input once the adapter knows the thread ID
and whether it just opened that thread. A callback may return
`(codex-delivery text)` to inject one matched tool exchange before starting a
turn with empty user input. An optional continuation requirement refuses to
start a replacement thread. Once a turn returns a reply, the adapter marks the child healthy for reuse.

```rbel code=codex-turn
(def codex/turn (conversation-key prompt (o declarations) (o callback)
                 (o output-schema) (o progress codex/progress) (o instructions) (o preferences)
                 (o require-existing) (o restricted))
  (if codex/in-callback (err 'codex-turn-already-running))
  (withs (cold (no (codex/healthy-p))
          tools (or declarations '(array))
          key (list conversation-key tools instructions preferences restricted))
    (if (and require-existing (or cold (no (std/field codex/threads key))))
        (err 'codex-working-context-unavailable))
    (if cold (codex/invoke-callback progress '("I’m working through what happens next.")))
    (codex/ensure-server)
    (set codex/healthy nil)
    (withs (existing (std/field codex/threads key)
            thread (or existing
                     (do (if (no cold) (codex/invoke-callback progress '("I’m working through what happens next.")))
                         (let opened (codex/start-thread tools instructions (std/field preferences 'model) restricted)
                           (set codex/threads (cons (list key opened) codex/threads))
                           opened)))
            input (if (string prompt) prompt
                      (codex/invoke-callback prompt (list thread (no existing))))
            synthetic (and (pair input) (id 'codex-delivery (car input)))
            effort (std/field preferences 'reasoning-effort))
      (if synthetic (codex/inject-delivery thread (cadr input)))
      (eif reason
           (let request (codex/start-turn thread input output-schema
                           (if effort (if (symbol effort) (prs effort) effort)) synthetic)
             (codex/receive-turn thread request tools
               (if (and callback (cdr tools)) (codex/tool-deliveries callback))
               progress (no existing) synthetic))
        (if (and synthetic (no (codex/healthy-p)))
            (err 'codex-delivery-outcome-unknown)
            (err reason))
        (do (set codex/healthy t) reason)))))

```

Run the [live Roller walkthrough](../../cwp/text-adventuring/live-roller-tool.rbel.md)
to follow two calls through CWR and confirm both turns use the same child.
