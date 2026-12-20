# TeamWorkloop pack

Each room supplies its roster and chooses whether to include the
[assistant](assistant.rbel.md). Everyone in that roster participates
in the shared conversation. The [host](cwr.rbel.md) assigns grants and
runs the durable reply queue.

```rbel code
(namespace teamworkloop)
(require "assistant.rbel.md")
(require "publisher/coworker.rbel.md")

(define-function person (name)
  (cwp/define--coworker
    (record/create 'ref name
      'integrations (list (list name 'rbel-session 'session))
      'default_integration name)))

(define-function pack (roster enabled (optional publisher nil))
  (let people (map roster person)
    (let workers (if enabled
                   (append people (list teamworkloop/coworkers/assistant/coworker)
                     (when publisher (list teamworkloop/publisher/coworker)))
                   people)
      (cwp/define--pack
        (record/create 'ref 'launch-pack 'coworkers workers 'parameters nil
          'resources (list (list 'threads
            (record/create 'readers (list (first roster))
              'data (record/create 'action 'create--conversation
                'participants (map workers (function (w) (list 'cwp/ref (record/get w 'ref))))))))
          'capabilities (append '(create--conversation send-message read-resource)
            (when publisher '(check-publication start-response))
            (when enabled '(respond_to--message reply_to--message
                            execute--invocation complete--invocation))))))))
(export pack)
```
