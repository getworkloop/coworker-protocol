# Graph Server

The trusted host opens a fresh management session per call. It supplies
the authenticated principal and current grants separately from action
input. Only the executor can ask the host to open a room. No invitation
passes through the invocation, result or registry.

```rbel code
(namespace nil)
(require "~@/areas/cwr/runtime.rbel.md")
(require "~@/areas/cwr/graph-server/organization.rbel.md")

(define-function contract (action)
  (cwp/define--action-contract action
    (function (input)
      (if (identical? action 'create--graph)
          (or (= input '((name "Playground"))) (labs/valid? input))
          (identical? action 'list--graphs) (= input nil)
          (and (record? input) (record/get input 'graph_ref))))
    (function (input result)
      (and (record? result) (record/get result 'graphs)))))

(set server
  (cwp/define--coworker
    (record/create 'ref 'graph_server 'integrations '((manager rbel-session session))
      'default_integration 'manager
      'actions (record/create 'create--graph (contract 'create--graph)
                              'start--graph (contract 'start--graph)
                              'stop--graph (contract 'stop--graph)
                              'snapshot--graph (contract 'snapshot--graph)
                              'restore--graph (contract 'restore--graph)
                              'list--graphs (contract 'list--graphs)))))
(set requester
  (cwp/define--coworker
    (record/create 'ref 'requester 'integrations '((client rbel-session session))
      'default_integration 'client)))
(set pack
  (cwp/define--pack
    (record/create 'ref 'management 'parameters nil 'resources nil
      'capabilities '(create--graph list--graphs start--graph stop--graph snapshot--graph restore--graph read-resource execute--invocation complete--invocation)
      'coworkers (list server requester))))

(define-function management (create listable start stop snapshot restore)
  (cwr/create--graph pack 'graph_server
    (record/create 'ref 'management 'runtime_ref 'local 'parameters nil
      'grants (list '(execute graph_server (execute--invocation complete--invocation))
                   (list 'access 'requester
                     (append '(read-resource)
                       (when (= create 1) '(create--graph))
                       (when (= start 1) '(start--graph))
                       (when (= stop 1) '(stop--graph))
                       (when (= snapshot 1) '(snapshot--graph))
                       (when (= restore 1) '(restore--graph))
                       (when (= listable 1) '(list--graphs)))))
      'execution_grants '(((graph_server manager) (execute))))
    '((rbel-session session nil))))
```

## Run one private call

An admitted create reconciles the caller's reservation. A list projects
only that principal's completed rooms. Empty lists use the private wire
marker. Return only a validated, completed outcome to the adapter.

```rbel code
(define-function read-value ()
  (rbel/capability "read-value" (rbel/read-line rbel/stdin)))
(define-function emit parts
  (rbel/write-text (rbel/capability "write-call" parts) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))

(define-function execute (principal action key input ids)
  (if (identical? action 'create--graph)
      (do (if (record/get input 'pack)
              (emit "ensure" principal key (labs/instantiate input ids))
              (emit "ensure" principal key))
          (list (read-value)))
      (contains? '(start--graph stop--graph snapshot--graph restore--graph) action)
      (do (emit (if (identical? action 'start--graph) "start"
                    (identical? action 'stop--graph) "stop"
                    (identical? action 'snapshot--graph) "snapshot"
                    "restore")
                principal (record/get input 'graph_ref))
          (list (read-value)))
      (do (emit "registry")
          (let rows (read-value)
            (unless (identical? rows 'empty-list)
              (map (filter rows (function (row) (= principal (first row)))) rest))))))

(define-function dispatch (principal create listable start stop snapshot restore operation key input selection ids)
  (with (graph (management create listable start stop snapshot restore)
         caller (cwr/open--session graph 'requester)
         worker (cwr/open--session graph 'graph_server)
         grants (cwr/get--session-grants worker)
         action (if (= operation "@graph_server--create--graph") 'create--graph
                    (= operation "@graph_server--list--graphs") 'list--graphs
                    (= operation "@graph_server--start--graph") 'start--graph
                    (= operation "@graph_server--stop--graph") 'stop--graph
                    (= operation "@graph_server--snapshot--graph") 'snapshot--graph
                    (= operation "@graph_server--restore--graph") 'restore--graph
                    (error 'unknown-action))
         work (cwr/request--invocation caller 'graph_server action
                (record/create 'request_id key 'input
                  (if (identical? action 'create--graph)
                      (if (= selection "playground") (record/create 'name input)
                          (record/create 'name input 'pack selection))
                      (unless (identical? input 'empty-list)
                        (record/create 'graph_ref input))))
                (cwr/get--session-grants caller))
         admitted (safe (cwr/receive--invocation worker work grants)))
    (if admitted
        (let rows (execute principal (record/get admitted 'action) key (record/get admitted 'input) ids)
          (if (= rows '("conflict"))
              (emit "conflict")
              (with (receipt (cwr/submit--result worker work
                               (record/create 'submission_id key 'result
                                 (record/create 'graphs (or rows 'empty-list))) grants)
                     outcome (cwr/read--resource caller (record/get receipt 'outcome_ref)))
                (unless (= 200 (record/get outcome 'status_code)) (error 'invalid-result))
                (emit "ok" (record/get (record/get outcome 'result) 'graphs)))))
        (emit "denied"))))
(apply dispatch (read-value))
```
