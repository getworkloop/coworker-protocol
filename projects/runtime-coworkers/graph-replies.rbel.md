# Read graph replies inside RBel

A caller can use the reference returned by a write to find that coworker
in the next roster. The same records work for a request file and a single
command, before the CLI formats either reply.

```rbel code
(namespace nil)
(require "~cwr")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/areas/cwr/adapters/graph-terminal.rbel.md")
(require "~@/projects/runtime-coworkers/cwr.rbel.md")

(let (created roster) (graph-terminal/run-file
       "(duplicate-coworker (from assistant) (name builder)) (list-coworkers)")
  (let name (record/get created 'ref)
    (unless (and (= name "builder")
                 (= roster (graph-terminal/run '("list-coworkers") t))
                 (= (record/get (find roster (function (member) (= name (record/get member 'ref))))
                                'actions)
                    '("respond_to--message")))
      (error 'unexpected-graph-reply))))
(rbel/write-text (append "records" (list \lf)) rbel/stdout)
```
