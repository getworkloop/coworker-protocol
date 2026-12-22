# Deliver one pending graph mention through CWR

Run against a stopped, disposable room. This text-only rehearsal uses the
room’s real request queue and reply transaction. The second argument can
stop delivery after checkpointing to exercise recovery. It never starts
a network listener.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/common.rbel.md")
(require "~@/areas/cwr/adapters/codex-model.rbel.md")
(set folder (io "resolve" (first arguments)))
(io "lock" (path "host.lock"))
(set store (store/open (path "launch.sqlite") "assistant"))
(define-function request args (store/query store (apply array/create args)))
(define-function load-thread (room) (rest (io "load-checkpoint" folder room)))
(define-function save-thread (room id through protocol answer)
  (io "save-checkpoint" folder room id through (array/create protocol (or answer 'null))))
(set run (codex-app-server/queued-runner load-thread save-thread))
(let job (second (request "jobs"))
  (when job
    (let (_ key question author room source) job
      (let answer
        (run room source
          (function (through)
            (let (_ instructions messages current parent model version)
                 (request "undelivered" through source "" room)
              (record/create 'invocation_ref key 'messages (append (rest messages) (list current)))))
          "Read cwr_deliver. Reply to the last message by calling cwr_reply once."
          (function (call name args) (error 'unsupported-operation)))
        (unless (= (second arguments) "pause")
          (request "reply" key answer (io "now")))))))
(codex-app-server/stop-model)
(io "stop" store)
```
