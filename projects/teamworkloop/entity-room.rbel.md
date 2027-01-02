# Keep an entity readable across a room write

The [recovery test](test_recovery.rbel.md) opens this graph in fresh log
hosts. A private budget shares the graph with the conversation. A write
by the Desktop room helper must preserve the budget index and the original
send receipt, including before the graph is reopened.

```rbel code
(require "~cwr")
(require "~@/areas/cwr/adapters/graph-log.rbel.md")
(require "~@/projects/teamworkloop/directory.rbel.md")

(set schema
  '((types
      ((budget
         ((publisher fixture)
          (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc37)
                (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc37@01a2d419-4216-77c0-8b9e-bb290011dc38)))
          (fields ((ceiling integer))) (policy ((read readers)))))))
     (relationships nil)))
(set graph (graph-log/open
  (cwr/initialize--graph
    '((ref room) (runtime_ref local) (bindings ((lee app) (sam app)))
      (grants ((write lee (read-resource send-message)) (read sam (read-resource))))
      (resources (((room conversation 1) ((message_refs nil)) (lee sam)))))
    schema) "log" "entity-room-v1"))
(set lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
     budget '(room budget 1) room '(room conversation 1)
     post '((send_id "first") (text "Ready")))
(define-function check-budget ()
  (unless (= (record/get (cwr/read--resource lee budget) 'ceiling) 100000)
    (error 'lost-budget))
  (when (safe (cwr/read--resource sam budget)) (error 'shared-budget)))

(when (= 0 (first (cwr/get--graph-state graph)))
  (cwr/commit--entities graph '(((room budget 1) ((ceiling 100000)) (lee))))
  (check-budget)
  (let ref (record/get (cwr/send--message lee room post '(write)) 'message_ref)
    (room-store/save--position graph '(room read-position (lee 1)) 'lee (third ref))))

(check-budget)
(let before (first (cwr/get--graph-state graph))
  (let ref (record/get (cwr/send--message lee room post '(write)) 'message_ref)
    (unless (and (= before (first (cwr/get--graph-state graph)))
                 (= (list ref) (record/get (cwr/read--adapter-resource sam room) 'message_refs))
                 (= (third ref) (record/get (cwr/read--adapter-resource lee
                                                '(room read-position (lee 1))) 'through)))
      (error 'lost-room-receipt))))
(rbel/write-text "preserved" rbel/stdout)
```
