# Trace a post through its outcome

Run from the repository root.

```sh
coworkers/bin/rbel test --dir areas/cwr ref-history ref-audience ref-visible-batch
```

## Read the discussion at checkpoint 2

Use a real session to post three messages. The first outcome stays at
version 1. Its citation should lead to a conversation containing two
messages at checkpoint 2, even after the third post.

```rbel example=ref-history
(do
  (require "refs.rbel.md")
  (set graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop)))
      (grants ((inspect dan (read-resource)) (post dan (send-message))))
      (resources (((demo conversation 0) ((message_refs nil)) (dan)))))))
  (set reader (cwr/open--session graph 'dan))
  (define-function post (id)
    (cwr/send--message reader '(demo conversation 0)
      (record/create 'send_id id 'text id) '(post)))
  (define-function lookup (at key fields)
    (cwr/resolve--ref reader at (list key fields) '(inspect)))
  (post "one")
  (post "two")
  (set saved (lookup 'latest '(demo post-outcome 1) '(result message_ref)))
  (post "three")
  saved)
=> ((checkpoint_ref 2) (version_ref 1) (data (demo message 1)) (resource_ref (demo post-outcome 1)) (fields (result message_ref)))

(do
  (set message (lookup (record/get saved 'checkpoint_ref)
                       (record/get saved 'data) '(conversation_ref)))
  (set conversation (record/get message 'data))
  (record/get (lookup (record/get message 'checkpoint_ref) conversation '(message_refs)) 'data))
=> ((demo message 1) (demo message 2))

(record/get (lookup 'latest conversation '(message_refs)) 'data)
=> ((demo message 1) (demo message 2) (demo message 3))

(lookup 0 conversation '(message_refs))
=> ((checkpoint_ref 0) (version_ref 0) (data nil) (resource_ref (demo conversation 0)) (fields (message_refs)))

(record/get (lookup 2 '(demo message 1) nil) 'data)
=> ((author_ref dan) (conversation_ref (demo conversation 0)) (text "one"))

(safe (lookup 2 conversation '(missing)))
=> nil

(safe (lookup 2 '(demo message 3) nil))
=> nil

(safe (lookup 2 '(demo message 1) '(text character)))
=> nil

(safe (lookup 4 conversation nil))
=> nil

(safe (lookup 2 '(other conversation 0) nil))
=> nil

(safe (cwr/resolve--ref reader 2 (list conversation nil) '(post)))
=> nil

(safe (lookup 2 conversation '(message_refs 1)))
=> nil

(safe (cwr/resolve--ref reader 2 nil '(inspect)))
=> nil

(first (cwr/get--graph-state graph))
=> 3
```

## Check the audience at both ends

A fixture supplies two versions of a resource with different readers.
The same CWR read path checks a continuing reader, a former reader and
a new reader. All three have the read operation.

```rbel example=ref-audience
(do
  (require "refs.rbel.md")
  (set graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop) (lee desktop) (sam desktop)))
      (grants ((d dan (read-resource)) (l lee (read-resource)) (s sam (read-resource))))
      (resources ((policy ((limit one)) (dan lee)))))))
  (bel/xar (second graph)
    (list 1 (prepend (second (cwr/get--graph-state graph))
                     '(policy 1 (dan sam) ((reason revised) (limit two)))) nil))
  (define-function policy (actor at)
    (let session (cwr/open--session graph actor)
      (cwr/resolve--ref session at '(policy (limit)) (cwr/get--session-grants session))))
  (record/get (policy 'dan 0) 'data))
=> one

(record/get (policy 'dan 1) 'data)
=> two

(safe (policy 'lee 0))
=> nil

(safe (policy 'sam 0))
=> nil

(record/get (policy 'sam 1) 'data)
=> two
```

## Batch visibility at a pinned checkpoint

A new version removes Lee from one conversation. At the new checkpoint
the batch must skip that entry, even though an earlier version was readable.
Keep repeated requests in input order and treat missing and denied rows alike.

```rbel example=ref-visible-batch
(do
  (require "refs.rbel.md")
  (set graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((lee desktop) (sam desktop)))
      (grants ((l lee (read-resource)) (s sam (read-resource))))
      (resources (((demo conversation 1) old (lee))
                  ((demo conversation 2) common (lee sam)))))))
  (bel/xar (second graph)
    (list 1 (prepend (second (cwr/get--graph-state graph))
                     '((demo conversation 1) 1 (sam) new)) nil))
  (define-function batch (who at)
    (with (session (cwr/open--session graph who)
           (actor instance) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session)))
      (cwr/read--visible-batch instance actor at 'conversation '((2 a) (1 b) (3 missing) (2 c)))))
  (batch 'lee 0))
=> (((2 a) common) ((1 b) old) ((2 c) common))

(batch 'lee 1)
=> (((2 a) common) ((2 c) common))

(batch 'sam 1)
=> (((2 a) common) ((1 b) new) ((2 c) common))

(try reason (cwr/read--record graph 'lee '(demo conversation 1) 1) reason 'unexpected)
=> resource-unavailable

(cwr/read--visible-batch graph 'lee 1 'conversation nil)
=> nil
```
