# Check the discussion indexes

Run `coworkers/bin/rbel test --dir areas/cwr graph-index-posts graph-index-readers graph-index-grants graph-index-order` from the repository root.

## Follow actual sends and rebuild after a commit

```rbel example=graph-index-posts
(do
  (require "entity-index.rbel.md")
  (set graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop)))
      (grants ((inspect dan (read-resource)) (post dan (send-message))))
      (resources (((demo conversation 0) ((message_refs nil)) (dan)))))))
  (set session (cwr/open--session graph 'dan))
  (define-function post (id)
    (cwr/send--message session '(demo conversation 0)
      (record/create 'send_id id 'text id) '(post)))
  (post "one")
  (set before (cwr/open--discussion-index session '(inspect)))
  (before 'outgoing '(demo conversation 0)))
=> ((demo message 1))

(do (post "two")
    (try reason (before 'read '(demo message 1)) reason 'unexpected))
=> stale-entity-index

(do (set view (cwr/open--discussion-index session '(inspect)))
    (view 'outgoing '(demo conversation 0)))
=> ((demo message 1) (demo message 2))

(view 'incoming '(demo message 2))
=> (demo conversation 0)

(view 'read '(demo conversation 0))
=> ((checkpoint_ref 2) (version_ref 2) (type (conversation 1)) (data nil))

(view 'read '(demo message 1))
=> ((checkpoint_ref 2) (version_ref 1) (type (message 1)) (data ((author_ref dan) (text "one"))))

(= (record/get (view 'read '(demo message 2)) 'data)
   (let data (cwr/read--resource session '(demo message 2))
     (record/create 'author_ref (record/get data 'author_ref) 'text (record/get data 'text))))
=> t
```

## Never recover a revoked version

```rbel example=graph-index-readers
(do
  (require "entity-index.rbel.md")
  (set graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((lee desktop) (sam desktop)))
      (grants ((l lee (read-resource)) (s sam (read-resource))))
      (resources (((demo conversation 1) ((message_refs ((demo message 1)))) (lee sam))
                  ((demo message 1) ((conversation_ref (demo conversation 1))
                                     (author_ref lee) (text "old")) (lee sam)))))))
  (bel/xar (second graph)
    (list 1 (prepend (second (cwr/get--graph-state graph))
                     '((demo message 1) 1 (sam) ((conversation_ref (demo conversation 1))
                                                (author_ref sam) (text "new")))) nil))
  (set sam (cwr/open--discussion-index (cwr/open--session graph 'sam) '(s))
       lee (cwr/open--discussion-index (cwr/open--session graph 'lee) '(l)))
  (list (sam 'outgoing '(demo conversation 1)) (lee 'outgoing '(demo conversation 1))
        (lee 'read '(demo message 1)) (lee 'incoming '(demo message 1))))
=> (((demo message 1)) nil nil nil)

(record/get (sam 'read '(demo message 1)) 'data)
=> ((author_ref sam) (text "new"))
```

## Require an explicit read grant

```rbel example=graph-index-grants
(do
  (require "entity-index.rbel.md")
  (let graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop))) (grants ((inspect dan (read-resource))))))
    (try reason (cwr/open--discussion-index (cwr/open--session graph 'dan) nil) reason 'unexpected)))
=> permission-denied
```

## Check direction, identity and order

```rbel example=graph-index-order
(do
  (require "entity-index.rbel.md")
  (set graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop))) (grants ((inspect dan (read-resource))))
      (resources (((demo conversation 1) ((message_refs ((demo message 10) (demo message 1)
                    (demo message 10) (demo message 2) (demo message 3) (foreign message 1)))) (dan))
                  ((demo message 1) ((conversation_ref (demo conversation 1))) (dan))
                  ((demo message 10) ((conversation_ref (demo conversation 1))) (dan))
                  ((demo message 2) ((conversation_ref (demo conversation 9))) (dan))
                  ((demo conversation 9) ((message_refs ((demo message 2)))) (other))
                  ((demo . unrelated) nil (dan)))))))
  (set view (cwr/open--discussion-index (cwr/open--session graph 'dan) '(inspect)))
  (view 'outgoing '(demo conversation 1)))
=> ((demo message 10) (demo message 1))

(list (view 'incoming '(demo message 2)) (view 'read '(foreign message 1))
      (view 'read '(demo conversation 9)) (view 'read '(demo message 3)))
=> (nil nil nil nil)

(try reason (view 'read '(demo message 1)) reason 'unexpected)
=> invalid-entity-field
```
