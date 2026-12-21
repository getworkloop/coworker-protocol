# Register a response session and resume its work

The test creates a separate conversation for Reviewer after registration.
A second process reopens the graph and completes the pending reply.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/projects/runtime-coworkers/cwr.rbel.md")

(set pack (cwp/define--pack
  (record/create 'ref 'sessions 'parameters nil
    'coworkers (list (project/member 'person 'person 'local 'session nil)
                     (project/member 'creator 'creator 'local 'session nil)
                     (record/with (project/member 'assistant 'assistant 'local 'session
                                    (list (list 'respond_to--message cwp/respond-to-message-action)))
                       'integration_instructions '((assistant "Example instructions"))))
    'resources '((reviews ((readers (person))
                           (data ((action create--conversation)
                                  (participants (person assistant reviewer)))))))
    'capabilities '(create--conversation send-message read-resource respond_to--message
                    reply_to--message execute--invocation complete--invocation))))
(set graph (graph-log/open
  (cwr/create--graph pack 'person
    '((ref demo) (runtime_ref local) (parameters nil)
      (grants ((chat person (create--conversation send-message read-resource respond_to--message))
               (reader creator (read-resource))
               (worker assistant (read-resource reply_to--message execute--invocation complete--invocation))))
      (execution_grants (((assistant assistant) (worker)))))
    '((local session nil)))
  "log" "session-v1"))
(set creator (cwr/open--session graph 'creator)
     person (cwr/open--session graph 'person)
     assistant (cwr/open--session graph 'assistant)
     fresh (= 0 (first (cwr/get--graph-state graph))))
(when fresh (cwr/duplicate--coworker creator 'reviewer 'assistant))
(set reviewer (cwr/open--session graph 'reviewer)
     grants (cwr/get--session-grants reviewer))
(unless (get 'reviewer (cwr/list--coworkers creator)) (error 'missing-registration))
(each ref '(assistant reviewer)
  (unless (identical? 'resource-unavailable (try problem (cwr/read--resource creator ref) problem nil))
    (error 'unexpected-declaration-access)))
(each reader (list person reviewer)
  (unless (= "Example instructions"
             (record/get (record/get (cwr/read--resource reader 'reviewer) 'integration_instructions)
                         'reviewer/assistant))
    (error 'missing-instructions)))
(when fresh
  (with (thread (cwr/create--conversation person (cwr/get--graph-resource-ref graph 'reviews))
         post (cwr/send--message person thread '((send_id "first") (text "Review this")) '(chat)))
    (cwr/request--invocation person 'assistant 'respond_to--message
      (record/create 'request_id "implement" 'source_message_ref (record/get post 'message_ref)) '(chat))
    (cwr/request--invocation person 'reviewer 'respond_to--message
      (record/create 'request_id "review" 'source_message_ref (record/get post 'message_ref)) '(chat))))
(when fresh
  (let work (or (cwr/next--response assistant '(worker)) (error 'missing-assistant-work))
    (when (= work (cwr/next--response reviewer grants)) (error 'shared-work))
    (cwr/stop--response person work "cancel")))
(when (cwr/next--response assistant '(worker)) (error 'wrong-worker))
(let work (or (cwr/next--response reviewer grants) (error 'missing-response))
  (unless fresh
    (let thread (record/get (cwr/read--resource reviewer work) 'conversation_ref)
      (cwr/request--invocation reviewer thread 'reply_to--message
        (record/create 'request_id "reply" 'fulfills_invocation_ref work 'reply '((text "Reviewed")))
        grants)
      (let outcome (cwr/read--resource person (cwr/await--outcome person work))
        (let reply (cwr/read--resource person (record/get (record/get outcome 'result) 'reply_message_ref))
          (unless (and (identical? 'reviewer (record/get reply 'author_ref))
                       (= "Reviewed" (record/get reply 'text))) (error 'wrong-reply)))))))
(rbel/write-text (append (if fresh "pending" "replied") (list \lf)) rbel/stdout)
```
