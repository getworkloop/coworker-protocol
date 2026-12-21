# Create Reviewer after a conversation starts

This local project uses an offline provider. A person, Assistant and a
software clock belong to the graph. Only the person and Assistant share
the conversation. The caller is chosen by the project.

```rbel code
(namespace nil)
(set project/caller 'person)
(define-function project/member (name route adapter mode actions)
  (cwp/define--coworker
    (record/create 'ref name 'actions actions
      'integrations (list (list route adapter mode)) 'default_integration route)))
(define-function project/fresh ()
  (with (person (project/member 'person 'terminal 'local 'session nil)
          assistant (cwp/define--coworker
                      (record/create 'ref 'assistant
                        'actions (list (list 'respond_to--message cwp/respond-to-message-action))
                        'integrations '((assistant/codex (adapter offline)
                                         (config (model "A")) (instructions "Implement"))
                                        (alternate (adapter offline)
                                         (config (model "B")) (instructions "Prepare")))
                        'default_integration 'assistant/codex))
          clock (project/member 'clock 'clock/software 'software 'action nil)
          pack (cwp/define--pack
                 (record/create 'ref 'team 'coworkers (list person assistant clock)
                   'parameters nil
                   'resources '((threads ((readers (person))
                                (data ((action create--conversation)
                                       (participants ((cwp/ref person) (cwp/ref assistant))))))))
                   'capabilities '(create--conversation send-message read-resource respond_to--message))))
    (cwr/create--graph pack 'person
      '((ref demo) (runtime_ref local) (parameters nil)
        (grants ((chat person (create--conversation send-message read-resource)))))
      (list '(local session nil)
            (list 'offline 'provider (function args (error 'unexpected-provider-call)))
            (list 'software 'action cwr/adapters/software/run--action)))))

(define-function project/graph-session ()
  (with (graph (graph-log/open (project/fresh) "log" "roster-v1")
          person (cwr/open--session graph 'person))
    (when (= 0 (first (cwr/get--graph-state graph)))
      (let thread (cwr/create--conversation person (cwr/get--graph-resource-ref graph 'threads))
        (cwr/send--message person thread '((send_id "first") (text "Hello")) '(chat))))
    (let conversation (cwr/read--resource person '(demo conversation 1))
      (unless (and (= (record/get conversation 'participants) '(person assistant))
                   (= (record/get conversation 'message_refs) '((demo message 2)))
                   (= (record/get (cwr/read--resource person '(demo message 2)) 'text) "Hello"))
        (error 'changed-conversation)))
    (each entry (cwr/list--coworkers person)
      (let name (first entry)
        (unless (and (identical? name (first (cwr/resolve--session (cwr/open--session graph name))))
                     (identical? name (record/get (cwr/read--resource person name) 'ref)))
          (error 'missing-coworker))))
    (cwr/open--session graph project/caller)))
```
