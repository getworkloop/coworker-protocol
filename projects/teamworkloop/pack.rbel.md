# TeamWorkloop pack

Each room supplies its roster and chooses whether to include the
[assistant](assistant.rbel.md). Everyone in that roster participates
in the shared conversation. The [host](cwr.rbel.md) assigns grants and
runs the durable reply queue.

```rbel code
(namespace teamworkloop)
(require "assistant.rbel.md")

(define-function person (name)
  (cwp/define--coworker
    (record/create 'ref name
      'integrations (list (list name 'rbel-session 'session))
      'default_integration name)))

; The host drives this session only for due, authorized schedule records.
; No login, provider, personal actions or incoming response handler.
(set scheduler (cwp/define--coworker
  (record/create 'ref 'scheduler 'integrations '((schedule-delivery rbel-session session))
                 'default_integration 'schedule-delivery)))
(export scheduler)

(define-function pack (roster enabled (optional coordination))
  (let people (map roster person)
    (let workers (if enabled
                   (append people (list teamworkloop/coworkers/assistant/coworker))
                   people)
      (cwp/define--pack
        (record/create 'ref 'launch-pack 'coworkers workers 'parameters nil
          'resources (list (list 'threads
            (record/create 'readers (if coordination (list (first roster) 'assistant) (list (first roster)))
              'data (record/create 'action 'create--conversation
                'participants (map workers (function (w) (list 'cwp/ref (record/get w 'ref))))))))
          'capabilities (append '(create--conversation send-message read-resource)
            (when enabled '(respond_to--message reply_to--message
                            execute--invocation complete--invocation))))))))
(export pack)
```
