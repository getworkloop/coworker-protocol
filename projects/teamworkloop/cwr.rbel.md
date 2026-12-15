# One launch conversation

The host authenticates the connection and selects a session. CWR assigns
authorship on send and checks the reader for both history and live delivery.

```rbel code=launch
(namespace nil)
(def launch/person (name)
  (cwp/define--coworker
    (record/create 'ref name
      'integrations (list (list name 'rbel-session 'session))
      'default_integration name)))

(set launch/pack
  (cwp/define--pack
    (record/create 'ref 'launch-pack
      'coworkers (map '(randall dan) launch/person)
      'parameters nil
      'resources '((threads ((readers (randall))
                            (data ((action create--conversation)
                                   (participants ((cwp/ref randall) (cwp/ref dan))))))))
      'capabilities '(create--conversation send-message read-resource))))

(def launch/open ()
  (let graph (graph-log/open
               (cwr/create--graph launch/pack 'randall
                 '((ref launch) (runtime_ref local) (parameters nil)
                   (grants ((host randall (create--conversation send-message read-resource))
                            (guest dan (send-message read-resource)))))
                 '((rbel-session session nil)))
               "log" "launch-v1")
    (set launch/sessions (map '(randall dan) (fn (name) (cwr/open--session graph name))))
    (set launch/thread
      (if (= 0 (car (cwr/get--graph-state graph)))
          (cwr/create--conversation (car launch/sessions)
            (cwr/get--graph-resource-ref graph 'threads))
          (cwr/create--ref graph 'conversation 1)))))

(def launch/read (session ref)
  (let message (cwr/read--resource session ref)
    (list 'array (nom (record/get message 'author_ref)) (record/get message 'text))))

(def launch/name (session) (nom (car (cwr/resolve--session session))))

(def launch/request (request)
  (with (name (cadr request) key (caddr request) text (cadr (cddr request)))
    (let session (find (fn (s) (= name (launch/name s))) launch/sessions)
      (unless session (err 'unknown-person))
      (if key
          (let receipt (cwr/send--message session launch/thread
                          (record/create 'send_id key 'text text)
                          (cwr/get--session-grants session))
            (cons 'array (map launch/sessions
              (fn (reader)
                (list 'array (launch/name reader)
                  (launch/read reader (record/get receipt 'message_ref)))))))
          (let thread (cwr/read--resource session launch/thread)
            (cons 'array (map (record/get thread 'message_refs)
              (fn (ref) (launch/read session ref)))))))))

(def launch/write (value)
  (rbel/write-text (append (rbel/json (list 'encode value)) (list \lf)) rbel/stdout))

(def project/open ()
  (launch/open)
  (launch/write '(array "ready"))
  (whilet line (rbel/read-line rbel/stdin)
    (launch/write (launch/request (rbel/json (list 'decode line))))))
```
