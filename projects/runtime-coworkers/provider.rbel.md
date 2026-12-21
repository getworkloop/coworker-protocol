# Register a coworker backed by a provider

Both model adapters run offline. Assistant and Reviewer answer the same
message with separate model sessions and their own read and reply grants.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/areas/cwr/assistant-defaults.rbel.md")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/projects/runtime-coworkers/cwr.rbel.md")

(set pack (cwp/define--pack
  (record/create 'ref 'providers 'parameters nil
    'coworkers (list (project/member 'person 'person 'rbel-session 'session nil)
                     (project/member 'assistant 'assistant 'offline 'provider
                       (list (list 'respond_to--message cwp/respond-to-message-action))))
    'resources '((reviews ((readers (person))
                           (data ((action create--conversation)
                                  (participants (person assistant reviewer)))))))
    'capabilities '(create--conversation send-message read-resource respond_to--message
                    reply_to--message execute--invocation complete--invocation))))

(define-function check-provider (handler)
  (set keys nil)
  (with (graph (graph-log/open
                 (cwr/create--graph pack 'person
                   (cwr/create--local-assistant-setup 'demo 'local 'person 'assistant 'assistant)
                   (list '(rbel-session session nil) (list 'offline 'provider handler)))
                 "log" "provider-v1")
         person (cwr/open--session graph 'person)
         grants (cwr/get--session-grants person))
    (unless (get 'reviewer (cwr/list--coworkers person))
      (cwr/duplicate--coworker person 'reviewer 'assistant))
    (let reviewer (cwr/open--session graph 'reviewer)
      (each op '(execute--invocation complete--invocation)
        (cwr/authorize--operation reviewer op (cwr/get--session-grants reviewer))))
    (with (thread (cwr/create--conversation person (cwr/get--graph-resource-ref graph 'reviews))
           post (cwr/send--message person thread
                  (record/create 'send_id (to-text thread) 'text "Review this") grants))
      (each actor '(assistant reviewer)
        (with (work (cwr/request--invocation person actor 'respond_to--message
                      (record/create 'request_id (to-text (list thread actor))
                                     'source_message_ref (record/get post 'message_ref)) grants)
               outcome (cwr/read--resource person (cwr/await--outcome person work)))
          (unless (= 200 (record/get outcome 'status_code)) (error 'provider-failed))
          (let reply (cwr/read--resource person (record/get (record/get outcome 'result) 'reply_message_ref))
            (unless (and (identical? actor (record/get reply 'author_ref))
                         (= "Reviewed" (record/get reply 'text))) (error 'wrong-reply)))))
      (unless (and (= 2 (length keys)) (not (= (first keys) (second keys))))
        (error 'shared-model-session)))))

(check-provider
  (cwr/local-response-provider
    (function (key context instructions perform)
      (set keys (bel/cons key keys))
      (perform "reply" "cwr_reply" '(("text" "Reviewed"))))
    "Review"))
(check-provider
  (cwr/create--model-provider
    (function (key prompt instructions)
      (set keys (bel/cons key keys))
      "Reviewed")
    'offline "Review" '(assistant-read) '(assistant-reply) (function (stage) nil)))
(rbel/write-text (append "replied" (list \lf)) rbel/stdout)
```
