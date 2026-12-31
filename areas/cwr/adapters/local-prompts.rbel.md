# Recover local assistant prompts

The trusted host opens a fresh local assistant graph with one writer.
Stage only the post and response request. Run the provider on the live
graph after admission, so replaying the log never calls it.

```rbel code=local-prompts
(namespace cwr)
; Stamp only the new rows shared by this append and the unpublished state.
; Historical rows and replays never consult the clock.
(define-function stamp-local (entry)
  (let now (rbel/integer/to-text (rbel/now))
    (each change (if (identical? (first entry) 'batch) (rest entry) (list entry))
      (each row (third change)
        (when (and (not (cwr/row-pin row)) (pair? (first row)) (contains? '(message response) (second (first row))))
          (let data (rest (rest (rest row)))
            (bel/xar data (put 'recorded_ms (list now) (first data)))))))))

(define-function local-open (graph session revision)
  (with (draft (cwr/initialize--graph (first graph))
          (actor instance route) (cwr/get--session-binding session)
          writer (cwr/open--session draft actor route)
          edit (graph-log/atomic graph "log" revision stamp-local))
    (function (thread text key metadata)
      (edit draft (function ()
        (with (grants (cwr/get--session-grants writer)
                members (record/get (cwr/read--adapter-resource writer thread) 'participants)
                others (filter members (function (p) (not (identical? actor p))))
                target (first others)
                post (cwr/send--message writer thread (record/create 'send_id key 'text text) grants)
                source (record/get post 'message_ref)
                request (record/create 'request_id key 'source_message_ref source 'metadata metadata)
                queued (if (and target (not (rest others)))
                           (cwr/queue--response writer target request)
                           (error 'ambiguous-recipient)))
          (list (third thread) (third source)
                (third (record/get queued 'invocation_ref)))))))))

(define-function local-run (session invocation)
  (unless (and (pair? invocation) (pair? (rest invocation)) (identical? 'response (second invocation)))
    (error 'invalid-local-response))
  (with ((caller graph) (cwr/resolve--session session)
          data (cwr/read--adapter-resource session invocation)
          actor (record/get data 'executor_ref)
          integration (record/get data 'execution_integration_ref)
          handler (record/get (record/get (first graph) 'software_responses) (list actor integration)))
    (unless (and handler (identical? caller (record/get data 'caller_ref))
                 (identical? 'respond_to--message (record/get data 'action))
                 (identical? 'pending (record/get data 'state))) (error 'invalid-local-response))
    (safe (handler (cwr/open--session graph actor integration) invocation
            (record/get data 'source_message_ref) (record/get data 'conversation_ref)))
    (cwr/fail--unfinished-response graph actor invocation)
    (record/get (cwr/read--adapter-resource session invocation) 'recorded_ms)))
(export local-open)
(export local-run)
```

```rbel code=local-index
(define-function local-threads (session)
  (let (actor graph) (cwr/resolve--session session)
    (map (filter (reverse (second (cwr/get--graph-state graph)))
           (function ((ref version readers data . metadata))
             (and (pair? ref) (identical? 'conversation (second ref))
                  (or (not metadata)
                      (cwr/adapter-index? 'conversation
                        (record/get (first (cwr/entity-plan (cwr/get--graph-state graph))) 'conversation)))
                  (= version (third ref)) (contains? readers actor))))
         first)))

(define-function local-receipt (session row)
  (let (key input receipt) row
    (with (request (second input)
            invocation (record/get receipt 'invocation_ref)
            data (cwr/read--adapter-resource session invocation))
      (list (third key) (record/get request 'metadata)
            (third (record/get data 'conversation_ref))
            (third (record/get data 'source_message_ref))
            (third invocation) (record/get data 'state)
            (or (record/get data 'recorded_ms) "0")))))

(define-function local-receipts (session)
  (let (actor graph) (cwr/resolve--session session)
    (map (filter (reverse (third (cwr/get--graph-state graph)))
           (function (row)
             (let key (and (pair? row) (first row))
               (and (pair? key) (identical? 'respond_to--message (first key))
                    (identical? actor (second key))))))
         (function (row) (local-receipt session row)))))
(export local-threads)
(export local-receipts)
```
