# Recover local assistant prompts

The trusted host opens a fresh local assistant graph with one writer.
Stage only the post and response request. Run the provider on the live
graph after admission, so replaying the log never calls it.

```rbel code=local-prompts
(namespace cwr)
; Stamp only the new rows shared by this append and the unpublished state.
; Historical rows and replays never consult the clock.
(def stamp-local (entry)
  (let now (rbel/capability "cwr-now" "milliseconds")
    (each change (if (identical? (first entry) 'batch) (rest entry) (list entry))
      (each row (third change)
        (when (and (pair? (first row)) (contains? '(message response) (second (first row))))
          (let data (rest (rest (rest row)))
            (xar data (put 'recorded_ms (list now) (first data)))))))))

(def local-open (graph session revision)
  (withs (draft (cwr/initialize--graph (first graph))
          (actor instance route) (cwr/get--session-binding session)
          writer (cwr/open--session draft actor route)
          edit (graph-log/atomic graph "log" revision stamp-local))
    (fn (thread text key metadata)
      (edit draft (fn ()
        (withs (grants (cwr/get--session-grants writer)
                members (record/get (cwr/read--resource writer thread) 'participants)
                others (filter members (fn (p) (not (identical? actor p))))
                target (first others)
                post (cwr/send--message writer thread (record/create 'send_id key 'text text) grants)
                source (record/get post 'message_ref)
                request (record/create 'request_id key 'source_message_ref source 'metadata metadata)
                queued (if (and target (not (rest others)))
                           (cwr/queue--response writer target request)
                           (error 'ambiguous-recipient)))
          (list 'array (third thread) (third source)
                (third (record/get queued 'invocation_ref)))))))))

(def local-run (session invocation)
  (withs ((caller graph) (cwr/resolve--session session)
          data (cwr/read--resource session invocation)
          actor (record/get data 'executor_ref)
          integration (record/get data 'execution_integration_ref)
          handler (record/get (record/get (first graph) 'software_responses) (list actor integration)))
    (unless (and handler (identical? caller (record/get data 'caller_ref))
                 (identical? 'respond_to--message (record/get data 'action))
                 (identical? 'pending (record/get data 'state))) (error 'invalid-local-response))
    (safe (handler (cwr/open--session graph actor integration) invocation
            (record/get data 'source_message_ref) (record/get data 'conversation_ref)))
    (cwr/fail--unfinished-response graph actor invocation)
    (record/get (cwr/read--resource session invocation) 'recorded_ms)))
(export local-open)
(export local-run)
```

```rbel code=local-index
(def local-threads (session)
  (let (actor graph) (cwr/resolve--session session)
    (map (filter (reverse (second (cwr/get--graph-state graph)))
           (fn ((ref version readers data))
             (and (pair? ref) (identical? 'conversation (second ref))
                  (= version (third ref)) (contains? readers actor))))
         first)))

(def local-receipt (session row)
  (let (key input receipt) row
    (withs (request (second input)
            invocation (record/get receipt 'invocation_ref)
            data (cwr/read--resource session invocation))
      (list 'array (third key) (record/get request 'metadata)
            (third (record/get data 'conversation_ref))
            (third (record/get data 'source_message_ref))
            (third invocation) (symbol-to-text (record/get data 'state))
            (or (record/get data 'recorded_ms) "0")))))

(def local-receipts (session)
  (let (actor graph) (cwr/resolve--session session)
    (bel/cons 'array
      (map (filter (reverse (third (cwr/get--graph-state graph)))
             (fn ((key . rest))
               (and (identical? 'respond_to--message (first key)) (identical? actor (second key)))))
           (fn (row) (local-receipt session row))))))
(export local-threads)
(export local-receipts)
```
