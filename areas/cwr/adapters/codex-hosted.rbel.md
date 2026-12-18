# Conversation worker for a hosted Codex transport

Run in a dedicated interpreter per active conversation. The parent owns
processes and file access. It forwards JSON lines, persists checkpoints
and can send the prepared interrupt while this adapter waits for a turn.
Only the private interpreter emits host operations. Provider data is decoded
as JSON and never treated as a host operation.

```rbel code
(namespace codex-app-server)
(require "~@/areas/cwr/adapters/codex-model.rbel.md")
(define-function emit values
  (rbel/write-text (std/json/encode-tagged (bel/cons 'array values)) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))
(define-function outbound (line) (emit "write" line))
; Use the native tagged decoder for long tool results and resumed threads.
; Only descend into records. This adapter never interprets array contents.
(define-function unpack (value)
  (if (and (pair? value) (identical? (first value) 'object))
      (map (rest value) (function ((key field)) (list key (unpack field))))
      (or (identical? value 'null) (identical? value 'false)) nil
      value))
(define-function inbound (deadline)
  (emit "read")
  (let line (or (rbel/read-line rbel/stdin) (error 'transport-closed))
    (unpack (std/json/decode-tagged line))))
(codex-app-server/use-transport outbound inbound)

(define-function rpc-line (method params)
  (std/json/encode-tagged (list 'object (list "method" method)
    (list "id" method) (list "params" (bel/cons 'object params)))))

(define-function connect-thread (saved instructions cwd writable model)
  (let method (if saved "thread/resume" "thread/start")
    (outbound (rpc-line method
      (append (list (list "developerInstructions" instructions)
                    (list "cwd" cwd) '("approvalPolicy" "never")
                    (list "sandbox" (if writable "workspace-write" "read-only")))
        (when writable
          '(("config" (object ("sandbox_workspace_write.exclude_slash_tmp" t)
                              ("sandbox_workspace_write.exclude_tmpdir_env_var" t)))))
        (when model (list (list "model" model)))
        (if saved (list (list "threadId" saved))
            (list '("ephemeral" false) (list "dynamicTools" (codex-app-server/reply-tools)))))))
    (let id (record/get (record/get (codex-app-server/operation-result method) "thread") "id")
      (unless (and id (string? id) (or (not saved) (= id saved))) (error 'wrong-codex-thread))
      id)))

; The parent substitutes only authorized image handles before writing to
; the provider. Large base64 strings never pass through the interpreter.
(define-function content (row history)
  (let (_ author text quote ref source time files) row
    (bel/cons 'array
      (bel/cons (list 'object (list "type" (if history "input_text" "text"))
                  (list "text" (std/json/encode-tagged
                    (list 'object (list "author" author) (list "text" text)))))
        (map (filter (rest files) (function (file)
               (contains? '("image/png" "image/jpeg" "image/gif" "image/webp") (third file))))
          (function (file)
            (list 'object (list "type" (if history "input_image" "image"))
              (list (if history "image_url" "url")
                (list 'object (list "attachment" (first (drop file 4))))))))))))
(define-function inject-history (thread rows)
  (let items (map (filter rows (function (row) (not (= "assistant" (second row)))))
                (function (row) (list 'object '("type" "message") '("role" "user")
                                   (list "content" (content row t)))))
    (when items
      (outbound (rpc-line "thread/inject_items"
        (list (list "threadId" thread) (list "items" (bel/cons 'array items)))))
      (codex-app-server/operation-result "thread/inject_items"))))

; Only public categories and exit codes may leave the worker. Number items
; locally so provider IDs, arguments, output and paths stay private.
(define-function activity-reporter ()
  (bel/with (ids nil)
    (function (item done)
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
            (set ids (bel/cons (list id (+ 1 (length ids))) ids)))
          (let state (if (not done) "running"
                          (contains? '("cancelled" "canceled" "interrupted") status) "stopped"
                          (or (contains? '("failed" "declined" "error") status)
                              (and (integer? code) (not (= code 0)))) "failed"
                          "completed")
            (emit "progress" (append label " " state)
              (list 'array (second (get id ids)) (second category) label state
                    (if (integer? code) code 'null)))))))))

(define-function observe-turn (thread)
  (bel/with (turn nil report (activity-reporter))
    (function (event)
      (with (params (record/get event "params") item (record/get params "item")
             method (record/get event "method") done (= method "item/completed"))
        (if (= (record/get event "id") "turn/start")
            (do (set turn (record/get (record/get (record/get event "result") "turn") "id"))
                (when turn (emit "interrupt" (rpc-line "turn/interrupt"
                  (list (list "threadId" thread) (list "turnId" turn))))))
            (and turn (= (record/get params "threadId") thread)
                 (= (record/get params "turnId") turn)
                 (or done (= method "item/started")))
            (if (and done (= (record/get item "type") "agentMessage")
                     (= (record/get item "phase") "commentary"))
                (emit "progress" (record/get item "text"))
                (report item done)))))))

(define-function respond (thread protocol current)
  (outbound (rpc-line "turn/start"
    (list (list "threadId" thread) (list "input" (content current nil)))))
  (let watch (observe-turn thread)
    (if (= protocol "text") (codex-app-server/await-text thread "turn/start" watch)
        (codex-app-server/await-reply thread (function (call name args) (error 'unsupported-operation)) watch))))

(set active-thread nil)
(define-function serve-delivery (input)
  (let (_ state cwd write-mode model room source instructions messages current parent) input
    (codex-app-server/with-checkpoint (function (id) (rest state)) room source
      (function (saved protocol through)
        (unless active-thread
          (codex-app-server/initialize t)
          (set active-thread (connect-thread saved
            (if (= protocol "text") instructions
                (append instructions (list \lf) "Publish the final answer exactly once with cwr_reply. Commentary is visible to room members. Keep private information out of updates."))
            cwd (identical? write-mode t) model))
          (unless saved (emit "save" active-thread 0 protocol)))
        (when (and saved (not (= active-thread saved))) (error 'wrong-codex-thread))
        (let rows (rest messages)
          (inject-history active-thread
            (append (when (and (= through 0) (rest (first (drop parent 7)))) (list parent)) rows))
          (when rows
            (let last-id (third (rest (first (drop (first (reverse rows)) 4))))
              (emit "save" active-thread last-id protocol))))
        (if (= source 0) ""
            (let answer (respond active-thread protocol current)
              (unless (and answer (string? answer)) (error 'missing-reply))
              (emit "save" active-thread source protocol answer)
              answer))))))
(bel/whilet line (rbel/read-line rbel/stdin)
  (emit "result" (serve-delivery (std/json/decode-tagged line))))
```
