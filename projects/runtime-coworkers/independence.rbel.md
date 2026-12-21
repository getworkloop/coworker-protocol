# Duplicate the current Assistant and immediately edit the copy

Use two recording adapters. The second process changes the pack defaults.
Both workers must use their own saved settings and separate model sessions.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/areas/cwr/assistant-defaults.rbel.md")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/projects/runtime-coworkers/cwr.rbel.md")
(set calls nil)
(define-function recorder (adapter)
  (list adapter 'provider
    (cwr/create--model-provider
      (function (key prompt instructions model)
        (bel/push (list adapter instructions model key) calls)
        "Done")
      'office "Wrong instructions" '(assistant-read) '(assistant-reply) (function (stage) nil))))
(set worker (cwp/define--coworker
  (record/create 'ref 'assistant
    'actions (list (list 'respond_to--message cwp/respond-to-message-action))
    'integrations '((primary (adapter first-provider) (config (model "A")) (instructions "Implement"))
                    (second-route (adapter second-provider) (config (model "B")) (instructions "Draft")))
    'default_integration 'primary)))
(set pack (cwp/define--pack
  (record/create 'ref 'providers 'parameters nil
    'coworkers (list (project/member 'person 'person 'rbel-session 'session nil) worker)
    'resources '((reviews ((readers (person))
                           (data ((action create--conversation)
                                  (participants (person assistant reviewer)))))))
    'capabilities '(create--conversation send-message read-resource respond_to--message
                    reply_to--message execute--invocation complete--invocation))))
(set graph (graph-log/open
             (cwr/create--graph pack 'person
               (cwr/create--local-assistant-setup 'demo 'local 'person 'assistant 'primary)
               (list '(rbel-session session nil) (recorder 'first-provider) (recorder 'second-provider)))
             "log" "independent-v1")
     person (cwr/open--session graph 'person)
     fresh (= 0 (first (cwr/get--graph-state graph))))
(define-function settings (name)
  (cwr/session-settings (cwr/open--session graph name)))
(when fresh
  (cwr/edit--coworker person 'assistant
    '((default_integration second-route) (instructions "Implement and test")))
  (cwr/duplicate--coworker person 'reviewer 'assistant "copy")
  (unless (and (identical? 'reviewer/second-route (record/get (settings 'reviewer) 'integration))
               (= "Implement and test" (record/get (settings 'reviewer) 'instructions))
               (= 2 (length (record/get (cwr/read--resource person 'reviewer) 'integrations))))
    (error 'wrong-initial-copy))
  (cwr/edit--coworker person 'reviewer '((instructions "Check restart") (model "C")) "edit")
  (unless (= "Implement and test" (record/get (settings 'assistant) 'instructions))
    (error 'changed-original))
  (cwr/edit--coworker person 'assistant '((default_integration primary) (instructions "Plan"))))
; A retry after either coworker changed cannot overwrite a newer version.
(let before (first (cwr/get--graph-state graph))
  (cwr/duplicate--coworker person 'reviewer 'assistant "copy")
  (cwr/edit--coworker person 'reviewer '((instructions "Check restart") (model "C")) "edit")
  (unless (= before (first (cwr/get--graph-state graph))) (error 'duplicate-write)))
(let historical (record/get (cwr/read--resource-version person 'reviewer 2 '(coworker-access)) 'data)
  (unless (= "Implement and test" (record/get (record/get historical 'integration_instructions)
                                   'reviewer/second-route)) (error 'rewrote-history)))
(with (thread (cwr/create--conversation person (cwr/get--graph-resource-ref graph 'reviews))
       post (cwr/send--message person thread
              (record/create 'send_id (to-text thread) 'text "Review this") '(coworker-access)))
  (each actor '(reviewer assistant)
    (with (work (cwr/request--invocation person actor 'respond_to--message
                  (record/create 'request_id (to-text (list thread actor))
                                 'source_message_ref (record/get post 'message_ref)) '(coworker-access))
           outcome (cwr/read--resource person (cwr/await--outcome person work)))
      (unless (= 200 (record/get outcome 'status_code)) (error 'provider-failed))))
  (unless (= (first (drop (first calls) 3)) (to-text (list 'model-session 'office thread)))
    (error 'changed-assistant-session)))
(unless (and (= (take (first calls) 3) '(first-provider "Plan" "A"))
             (= (take (second calls) 3) '(second-provider "Check restart" "C"))
             (not (= (drop (first calls) 3) (drop (second calls) 3))))
  (error 'wrong-provider-settings))
(rbel/write-text (append "independent" (list \lf)) rbel/stdout)
```
