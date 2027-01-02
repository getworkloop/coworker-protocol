# Local conversation runner

A trusted project supplies the worker names and a text handler for each.
Each name serves as its session integration ID as well. The console opens the conversation. A worker with a response grant can
ask another worker to help with the original message.

```rbel code=declarations
(namespace nil)
(require "~cwr")
(define-function runner/participant (name)
  (cwp/define--coworker
    (record/create 'ref name
      'actions (unless (identical? name 'console)
                 (list (list 'respond_to--message cwp/respond-to-message-action)))
      'integrations (list (list name 'rbel-session 'session))
      'default_integration name)))

(define-function runner/pack (name workers)
  (let actors (prepend workers 'console)
    (cwp/define--pack
      (record/create 'ref name
        'coworkers (map actors runner/participant)
        'parameters nil
        'resources (list (list 'threads
          (record/create 'readers '(console)
            'data (record/create 'action 'create--conversation
                    'participants (map actors (function (actor) (list 'cwp/ref actor)))))))
        'capabilities '(create--conversation send-message read-resource respond_to--message
                        reply_to--message execute--invocation complete--invocation)))))

(define-function runner/setup (name workers (optional delegates nil))
  (record/create 'ref name 'runtime_ref 'local 'owner_ref 'console 'parameters nil
    'grants (prepend (map workers (function (actor)
                (list actor actor (append (when (contains? delegates actor) '(respond_to--message))
                  '(read-resource reply_to--message execute--invocation complete--invocation)))))
              '(console console (create--conversation send-message read-resource respond_to--message)))
    'execution_grants (map workers (function (actor) (list (list actor actor) (list actor))))))
```

## Submit a message

The console writes the message and its response request to a private graph.
Only a successful append makes either visible. A competing writer can change
the next checkpoint, so choose the ID inside the retry.

```rbel code=submit
(define-function coworkers () runner/names)
(define-function runner/admit (name key post)
  (cwr/request--invocation runner/sender name 'respond_to--message
    (record/create 'request_id key 'source_message_ref (record/get post 'message_ref))
    '(console)))

(define-function submit (name text)
  (unless (contains? (coworkers) name) (error 'unknown-coworker))
  (runner/edit (function ()
    (with (key (cwr/create--message-id runner/draft 'console
                  (first (cwr/get--graph-state runner/draft)))
            post (cwr/send--message runner/sender runner/thread
                   (record/create 'send_id key 'text text) '(console)))
      (runner/admit name key post)))))

(define-function runner/result (session work)
  (let outcome (cwr/read--resource session (cwr/await--outcome session work))
    (record/get (cwr/read--resource session
      (record/get (record/get outcome 'result) 'reply_message_ref)) 'text)))

(define-function runner/wait-for (session work)
  (while (identical? 'pending (record/get (cwr/read--resource session work) 'state))
    (runner/wait))
  (runner/result session work))
```

## Delegate and reply

A handler can return text or a target and a function to apply to its reply.
Use the parent invocation as the retry key so a restart finds the same child.
The child answers the original message in the shared conversation.
With pass-source enabled the handler also receives the reference shared by
the parent and child. Two submissions of identical text have distinct refs.

```rbel code=dispatch
(define-function runner/delegate (session writer work source instruction)
  (let (tag target combine) instruction
    (unless (and (identical? tag 'delegate) (contains? runner/names target)
                 (not (identical? target (first (cwr/resolve--session session)))))
      (error 'invalid-delegation))
    (let child (runner/edit (function ()
                 (cwr/request--invocation writer target 'respond_to--message
                   (record/create 'request_id (append "delegate-" (to-text (third work)))
                                  'source_message_ref source)
                   (cwr/get--session-grants writer))))
      (unless runner/role (runner/serve (get target runner/workers)))
      (combine (runner/wait-for session child)))))

(define-function runner/serve (entry)
  (let (name session handler writer) entry
    (let grants (cwr/get--session-grants session)
      (bel/whilet work (cwr/next--response session grants)
        (with (data (cwr/read--resource session work grants)
                source (record/get data 'source_message_ref)
                question (record/get (cwr/read--resource session source grants) 'text)
                answer (if runner/pass-source (handler question source) (handler question))
                text (if (string? answer) answer
                       (runner/delegate session writer work source answer)))
          (unless (and text (string? text)) (error 'expected-reply-text))
          (runner/edit (function ()
            (when (identical? 'pending (record/get (cwr/read--resource writer work grants) 'state))
              (cwr/request--invocation writer runner/thread 'reply_to--message
                (record/create 'request_id (append "reply-" (to-text (third work)))
                               'fulfills_invocation_ref work 'reply (record/create 'text text))
                grants)))))))))

(define-function resume-work ()
  (runner/sync)
  (each entry runner/workers (runner/serve entry))
  nil)
```

## Open the project

A named worker follows the log from its last observed position. A console
only submits and reads. With no role the interactive example serves all
workers locally, including outstanding requests from an earlier session.

```rbel code=open
(define-function runner/open (pack setup revision handlers (optional role nil) (optional pass-source nil))
  (set runner/names (map handlers first) runner/role role runner/pass-source pass-source)
  (unless (= runner/names (rest (record/get (cwp/compose--pack pack) 'coworkers)))
    (error 'expected-worker-handlers))
  (unless (or (not role) (identical? role 'console) (contains? runner/names role)) (error 'unknown-coworker))
  (set runner/graph (cwr/create--graph pack 'console setup '((rbel-session session nil)))
       runner/draft (list (first runner/graph) (list (cwr/get--graph-state runner/graph))))
  (let (sync wait edit) (graph-log/shared runner/graph runner/draft "log" revision)
    (set runner/sync sync runner/wait wait runner/edit edit))
  (set runner/thread (cwr/create--ref runner/graph 'conversation 1))
  (when (or (not role) (identical? role 'console))
    (set runner/owner (cwr/open--session runner/graph 'console)
         runner/sender (cwr/open--session runner/draft 'console))
    (runner/edit (function ()
      (when (= 0 (first (cwr/get--graph-state runner/draft)))
        (cwr/create--conversation runner/sender (cwr/get--graph-resource-ref runner/draft 'threads))))))
  (set runner/workers
    (map (filter handlers (function (entry) (or (not role) (identical? role (first entry)))))
      (function ((name handler))
        (list name (cwr/open--session runner/graph name) handler
                   (cwr/open--session runner/draft name)))))
  (if (contains? runner/names role)
      (do (rbel/write-text (append (symbol-to-text role) " ready" (list \lf)) rbel/stdout)
          (while t (resume-work) (runner/wait)))
      (resume-work)))

(define-function history ()
  (runner/sync)
  (with (refs (record/get (cwr/read--resource runner/owner runner/thread) 'message_refs)
         read-message (function (ref)
                        (let msg (cwr/read--resource runner/owner ref)
                          (list (record/get msg 'author_ref) (record/get msg 'text)))))
    ; Keep map through 256 refs. Beyond that, a pending cons per message
    ; makes later reads expensive. Probe in stages since drop counts past nil.
    ; Only the probe can fail back to map. Read errors must propagate.
    (if (and refs (safe (let tail (drop refs 16) (and tail (drop tail 240)))))
        (let rows nil
          (while refs
            (set rows (prepend rows (read-message (first refs)))
                 refs (rest refs)))
          (reverse rows))
        (map refs read-message))))

(define-function ask (name text)
  (let work (submit name text)
    (unless runner/role (resume-work))
    (runner/wait-for runner/owner work)))
```
