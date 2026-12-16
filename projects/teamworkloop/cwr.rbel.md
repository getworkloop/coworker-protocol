# A launch conversation with an optional assistant

The host authenticates people. CWR assigns authorship, checks reads and
commits the message and any response request together. Only the host can
drive the assistant session. The worker may restart between turns.

```rbel code=launch
(namespace nil)
(def launch/person (name)
  (cwp/define--coworker
    (record/create 'ref name
      'integrations (list (list name 'rbel-session 'session))
      'default_integration name)))

(def launch/graph (enabled)
  (withs (people (map launch/people launch/person)
          workers (if enabled (append people (list (runner/participant 'assistant))) people)
          pack (cwp/define--pack
            (record/create 'ref 'launch-pack 'coworkers workers 'parameters nil
              'resources (list (list 'threads
                (record/create 'readers '(randall)
                  'data (record/create 'action 'create--conversation
                    'participants (map workers (fn (w) (list 'cwp/ref (record/get w 'ref))))))))
              'capabilities (append '(create--conversation send-message read-resource)
                (when enabled '(respond_to--message reply_to--message
                                execute--invocation complete--invocation)))))
          access (append '(send-message read-resource) (when enabled '(respond_to--message)))
          setup (record/create 'ref 'launch 'runtime_ref 'local 'parameters nil
                  'grants (append (list (list 'host 'randall (bel/cons 'create--conversation access))
                                        (list 'guest 'dan access))
                            (when (contains? launch/people 'justin) (list (list 'design 'justin access)))
                            (when (contains? launch/people 'jose) (list (list 'jose 'jose access)))
                            (when enabled '((worker assistant (read-resource reply_to--message
                                                execute--invocation complete--invocation)))))
                  'execution_grants (when enabled '(((assistant assistant) (worker))))))
    (cwr/create--graph pack 'randall setup '((rbel-session session nil)))))

(def launch/open (enabled)
  (withs (graph (launch/graph enabled)
          draft (list (first graph) (list (cwr/get--graph-state graph)))
          revision (if (contains? launch/people 'jose) "launch-v4"
                       (contains? launch/people 'justin) "launch-v3"
                       enabled "launch-v2" "launch-v1")
          shared (graph-log/shared graph draft "log" revision))
    (set launch/instance graph
         launch/edit (third shared)
         launch/thread (cwr/create--ref graph 'conversation 1)
         launch/sessions (map launch/people (fn (name) (cwr/open--session graph name)))
         launch/writers (map launch/people (fn (name) (cwr/open--session draft name))))
    (when enabled
      (set launch/assistant (cwr/open--session graph 'assistant)
           launch/responder (cwr/open--session draft 'assistant)))
    (launch/edit (fn ()
      (when (= 0 (first (cwr/get--graph-state draft)))
        (cwr/create--conversation (first launch/writers)
          (cwr/get--graph-resource-ref draft 'threads)))))))

(def launch/ref (ref)
  (list 'array (symbol-to-text (first ref)) (symbol-to-text (second ref)) (third ref)))

(def launch/read (session ref)
  (withs (message (cwr/read--resource session ref)
          source (record/get message 'reply_to_message_ref)
          row (list 'array (symbol-to-text (record/get message 'author_ref)) (record/get message 'text)))
    (append row (list (if source (record/get (cwr/read--resource session source) 'text) "")
                      (launch/ref ref) (if source (launch/ref source) '(array))))))

(def launch/name (session) (symbol-to-text (first (cwr/resolve--session session))))
(def launch/session (name sessions)
  (or (find sessions (fn (s) (= name (launch/name s)))) (err 'unknown-person)))

(def launch/deliver (ref)
  (bel/cons 'array (map launch/sessions
    (fn (reader) (list 'array (launch/name reader) (launch/read reader ref))))))

(def launch/post (name key text ask)
  (let writer (launch/session name launch/writers)
    (launch/edit (fn ()
      (withs (grants (cwr/get--session-grants writer)
              post (cwr/send--message writer launch/thread
                     (record/create 'send_id key 'text text) grants)
              source (record/get post 'message_ref))
        (when ask
          (cwr/request--invocation writer 'assistant 'respond_to--message
            (record/create 'request_id key 'source_message_ref source) grants))
        source)))))

(def launch/send (name key text ask)
  (withs (session (launch/session name launch/sessions)
          actor (first (cwr/resolve--session session))
          sends (third (cwr/get--graph-state launch/instance))
          previous (get (list actor key) sends))
    (if previous
        (let (id thread original receipt) previous
          (if (and (= thread launch/thread) (= original text))
              (list 'array "replay" (launch/ref (record/get receipt 'message_ref)))
              '(array "conflict")))
        (launch/deliver (launch/post name key text ask)))))

(def launch/next ()
  (cwr/next--response launch/assistant (cwr/get--session-grants launch/assistant)))

(def launch/pending ()
  (let work (launch/next)
    (if work
        (let source (record/get (cwr/read--resource launch/assistant work) 'source_message_ref)
          (let message (cwr/read--resource launch/assistant source)
            (list 'array (to-text work) (record/get message 'text) (symbol-to-text (record/get message 'author_ref)))))
        '(array))))

(def launch/reply (key text)
  (let work (launch/next)
    (unless (and work (= key (to-text work))) (err 'wrong-response))
    (launch/edit (fn ()
      (cwr/request--invocation launch/responder launch/thread 'reply_to--message
        (record/create 'request_id key 'fulfills_invocation_ref work 'reply (record/create 'text text))
        (cwr/get--session-grants launch/responder))))
    (let outcome (cwr/read--resource launch/assistant (cwr/await--outcome launch/assistant work))
      (launch/deliver (record/get (record/get outcome 'result) 'reply_message_ref)))))

(def launch/request (args enabled)
  (let (op name key text . rest) (append (rest args) '(nil nil nil nil))
    (if (= op "history")
        (withs (session (launch/session name launch/sessions)
                thread (cwr/read--resource session launch/thread)
                refs (record/get thread 'message_refs)
                since (if (= name "justin") (record/get thread 'justin-joined)
                          (= name "jose") (record/get thread 'jose-joined)))
          (bel/cons 'array (map (if since
                               (filter refs (fn (ref) (> (third ref) since)))
                               refs)
            (fn (ref) (launch/read session ref)))))
        (= op "send") (launch/send name key text nil)
        (and enabled (= op "ask")) (launch/send name key text t)
        (and enabled (= op "next")) (launch/pending)
        (and enabled (= op "reply")) (launch/reply name key)
        (err 'invalid-command))))

(def launch/write (value)
  (rbel/write-text (rbel/json (list 'encode value)) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))

(def project/open ((o role nil))
  (set launch/people (if (id role 'launch) '(randall dan justin jose)
                         (id role 'team) '(randall dan justin) '(randall dan)))
  (let enabled (contains? '(assistant team launch) role)
    (launch/open enabled)
    (launch/write '(array "ready"))
    (whilet line (rbel/read-line rbel/stdin)
      (launch/write (launch/request (rbel/json (list 'decode line)) enabled)))))
```
