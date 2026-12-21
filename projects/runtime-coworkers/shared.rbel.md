# Inspect one shared graph from two processes

The test starts this client twice on the same SQLite log. Keep the original
sessions open so a refresh must update what those sessions can see.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/projects/runtime-coworkers/cwr.rbel.md")

(set live (project/fresh)
     draft (list (first live) (list (cwr/get--graph-state live)))
     operations (graph-log/shared live draft "log" "roster-v1")
     person (cwr/open--session live 'person)
     writer (cwr/open--session draft 'assistant))

(define-function edit (work) ((third operations) work))
(edit (function ()
  (when (= 0 (first (cwr/get--graph-state draft)))
    (let sender (cwr/open--session draft 'person)
      (let thread (cwr/create--conversation sender (cwr/get--graph-resource-ref draft 'threads))
        (cwr/send--message sender thread '((send_id "first") (text "Hello")) '(chat)))))))

(define-function check (name)
  (let entry (get name (cwr/list--coworkers person))
    (unless (and (= entry (list name '(respond_to--message)))
                 (identical? name (record/get (cwr/read--resource person name) 'ref))
                 (identical? name (first (cwr/resolve--session (cwr/open--session live name)))))
      (error 'missing-registration))))

(define-function inspect ()
  (let conversation (cwr/read--resource person '(demo conversation 1))
    (unless (and (= (record/get conversation 'participants) '(person assistant))
                 (= (record/get conversation 'message_refs) '((demo message 2)))
                 (= (record/get (cwr/read--resource person '(demo message 2)) 'text) "Hello"))
      (error 'changed-conversation)))
  (check 'assistant)
  (if (get 'auditor (cwr/list--coworkers person))
      (do (check 'reviewer) (check 'auditor) "both")
      (get 'reviewer (cwr/list--coworkers person))
      (do (check 'reviewer)
          (let settings (cwr/session-settings (cwr/open--session live 'reviewer))
            (if (= "Check restart" (record/get settings 'instructions)) "edited" "reviewer")))
      "original"))

(define-function report ()
  (rbel/write-text (append (inspect) (list \lf)) rbel/stdout))
(report)
(bel/whilet line (rbel/read-line rbel/stdin)
  (set command (reverse (rest (reverse line))))
  (if (= command "create")
      (edit (function () (cwr/duplicate--coworker writer 'reviewer 'assistant)))
      (= command "edit")
      (edit (function ()
        (cwr/edit--coworker writer 'reviewer '((instructions "Check restart")))))
      (= command "race")
      ; Pause the first attempt while another process wins the append.
      (let pause t
        (edit (function ()
          (cwr/duplicate--coworker writer 'auditor 'assistant)
          (when pause
            (set pause nil)
            (unless (= (inspect) "original") (error 'uncommitted-registration))
            (rbel/write-text (append "staged" (list \lf)) rbel/stdout)
            (rbel/read-line rbel/stdin)))))
      (= command "sync") ((first operations))
      (= command "wait") ((second operations))
      (= command "duplicate")
      (unless (identical? 'duplicate-coworker
                (try problem (edit (function () (cwr/duplicate--coworker writer 'reviewer 'assistant)))
                     problem nil))
        (error 'accepted-duplicate))
      (error 'unexpected-command))
  (report))
```
