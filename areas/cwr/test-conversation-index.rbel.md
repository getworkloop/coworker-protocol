# Conversation index checks

These checks verify which messages the [conversation view](../../projects/cwp-launch/examples/conversations/index.rbel.md)
returns after new posts and changes to read access. They also check
message order and how the view handles inconsistent links. Loading the
view runs the inline examples in both libraries.

Run the checks from the repository root.

```sh
coworkers/bin/rbel test --dir areas/cwr conversation-index-posts conversation-index-readers conversation-index-grants conversation-index-order conversation-index-uuid
```

## A second post changes the checkpoint

Dan posts twice through the normal send operation. After the second
post, his old view expires. The new view shows both messages in order.
The first message still has version 1 at checkpoint 2. Its definition UUID
identifies the exact schema used to read it.

```rbel example=conversation-index-posts
(do
  (require "~@/projects/cwp-launch/examples/conversations/index.rbel.md")
  (set graph (conversation/initialize--conversation-graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop)))
      (grants ((inspect dan (read-resource)) (post dan (send-message))))
      (resources (((demo conversation 0) ((message_refs nil)) (dan)))))))
  (set session (cwr/open--session graph 'dan))
  (define-function post (id)
    (cwr/send--message session '(demo conversation 0)
      (record/create 'send_id id 'text id) '(post)))
  (post "one")
  (set before (conversation/open--conversation-index session '(inspect)))
  (before 'outgoing '(demo conversation 0)))
=> ((demo message 1))

(do (post "two")
    (try reason (before 'read '(demo message 1)) reason 'unexpected))
=> stale-entity-index

(do (set view (conversation/open--conversation-index session '(inspect)))
    (view 'outgoing '(demo conversation 0)))
=> ((demo message 1) (demo message 2))

(view 'incoming '(demo message 2))
=> (demo conversation 0)

(view 'read '(demo conversation 0))
=> ((checkpoint_ref 2) (version_ref 2) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73c64d802755@01a2c7e6-dd36-7683-8cbe-73c7517b913a) (data nil))

(view 'read '(demo message 1))
=> ((checkpoint_ref 2) (version_ref 1) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc@01a2c7e6-dd36-7683-8cbe-73c170d3b8c2) (data ((author_ref dan) (text "one"))))

(= (record/get (view 'read '(demo message 2)) 'data)
   (let data (cwr/read--resource session '(demo message 2))
     (record/create 'author_ref (record/get data 'author_ref) 'text (record/get data 'text))))
=> t
```

## Lee loses access

Lee and Sam could both read the original message. The fixture installs
a newer version for Sam alone. Lee still sees the conversation, but
neither direction of the link can reveal the restricted message.

```rbel example=conversation-index-readers
(do
  (require "~@/projects/cwp-launch/examples/conversations/index.rbel.md")
  (set graph (conversation/initialize--conversation-graph
    '((ref demo) (runtime_ref local) (bindings ((lee desktop) (sam desktop)))
      (grants ((l lee (read-resource)) (s sam (read-resource))))
      (resources (((demo conversation 1) ((message_refs ((demo message 1)))) (lee sam))
                  ((demo message 1) ((conversation_ref (demo conversation 1))
                                     (author_ref lee) (text "old")) (lee sam)))))))
  (cwr/commit--entities graph
    '(((demo message 1) ((conversation_ref (demo conversation 1))
                        (author_ref sam) (text "new")) (sam))))
  (set sam (conversation/open--conversation-index (cwr/open--session graph 'sam) '(s))
       lee (conversation/open--conversation-index (cwr/open--session graph 'lee) '(l)))
  (list (sam 'outgoing '(demo conversation 1)) (lee 'outgoing '(demo conversation 1))
        (lee 'read '(demo message 1)) (lee 'incoming '(demo message 1))))
=> (((demo message 1)) nil nil nil)

(record/get (sam 'read '(demo message 1)) 'data)
=> ((author_ref sam) (text "new"))

(do
  (set reader (cwr/open--session graph 'lee))
  (list (record/get (cwr/read--resource reader '(demo conversation 1)) 'message_refs)
        (try reason (cwr/read--resource-version reader '(demo message 1) 0 '(l))
             reason 'unexpected)))
=> (nil resource-unavailable)

(do
  (bel/xar graph (record/with (first graph) 'grants nil))
  (list (try reason (sam 'read '(demo message 1)) reason 'unexpected)
        (try reason (cwr/open--entity-index reader '(l)) reason 'unexpected)))
=> (stale-entity-index permission-denied)
```

## An empty grant list

Dan has a read grant. Passing an empty list withholds it for this query,
so CWR refuses to open a view.

```rbel example=conversation-index-grants
(do
  (require "~@/projects/cwp-launch/examples/conversations/index.rbel.md")
  (let graph (conversation/initialize--conversation-graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop))) (grants ((inspect dan (read-resource))))))
    (try reason (conversation/open--conversation-index (cwr/open--session graph 'dan) nil) reason 'unexpected)))
=> permission-denied
```

## A conversation with inconsistent references

Message 10 precedes message 1 in the conversation. A repeated reference
to 10 leaves that order intact. Message 2 points to a hidden conversation,
message 3 is missing and the final reference belongs to another graph.
Only 10 and 1 remain. Their links can be checked even though the fixture
omits the fields needed to display the message body.

```rbel example=conversation-index-order
(do
  (require "~@/projects/cwp-launch/examples/conversations/index.rbel.md")
  (set graph (conversation/initialize--conversation-graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop))) (grants ((inspect dan (read-resource))))
      (resources (((demo conversation 1) ((message_refs ((demo message 10) (demo message 1)
                    (demo message 10) (demo message 2) (demo message 3) (foreign message 1)))) (dan))
                  ((demo message 1) ((conversation_ref (demo conversation 1))) (dan))
                  ((demo message 10) ((conversation_ref (demo conversation 1))) (dan))
                  ((demo message 2) ((conversation_ref (demo conversation 9))) (dan))
                  ((demo conversation 9) ((message_refs ((demo message 2)))) (other))
                  ((demo . unrelated) nil (dan)))))))
  (set view (conversation/open--conversation-index (cwr/open--session graph 'dan) '(inspect)))
  (view 'outgoing '(demo conversation 1)))
=> ((demo message 10) (demo message 1))

(list (view 'incoming '(demo message 2)) (view 'read '(foreign message 1))
      (view 'read '(demo conversation 9)) (view 'read '(demo message 3)))
=> (nil nil nil nil)

(try reason (view 'read '(demo message 1)) reason 'unexpected)
=> invalid-entity-field
```

## Two messages share a UUID branch

These messages have the same timestamp and the same four branch digits.
Their keys differ only in the final digit. An older integer key
between them keeps its position. The other references exercise a missing
message, a private message, a foreign graph and invalid UUIDs.

```rbel example=conversation-index-uuid
(do
  (require "~@/projects/cwp-launch/examples/conversations/index.rbel.md")
  (set root "01940000-0000-7000-8000-000000000001"
       room (list root 'conversation "01940000-0000-7000-8000-000000000002")
       a (list root 'message "01940000-0000-7000-8000-000000000003")
       b (list root 'message "01940000-0000-7000-8000-000000000004")
       old (list root 'message 3)
       hidden (list root 'message "01940000-0000-7000-8000-000000000005")
       invalid (map '("01940000-0000-4000-8000-000000000003"
                      "01940000-0000-7000-c000-000000000003"
                      "01940000-0000-7000-8000-00000000000z"
                      "01940000_0000-7000-8000-000000000003" "3")
                    (function (key) (list root 'message key))))
  (define-function post (ref author)
    (list ref (record/create 'conversation_ref room 'author_ref author 'text "Hello") (list author)))
  (set graph (conversation/initialize--conversation-graph
    (record/create 'ref root 'runtime_ref 'local 'bindings '((dan desktop))
      'grants '((inspect dan (read-resource)))
      'resources (append
        (list (list room (record/create 'message_refs (append (list a old b hidden a) invalid)) '(dan))
              (post a 'dan) (post b 'dan) (post old 'dan) (post hidden 'lee))
        (map invalid (function (ref) (post ref 'dan))))))
       view (conversation/open--conversation-index (cwr/open--session graph 'dan) '(inspect)))
  (= (view 'outgoing room) (list a old b)))
=> t

(= (view 'incoming b) room)
=> t

(record/get (view 'read a) 'data)
=> ((author_ref dan) (text "Hello"))

(list (view 'read hidden) (view 'read (list 'foreign 'message (third a)))
      (view 'read (list root 'message "01940000-0000-7000-8000-000000000006"))
      (filter invalid (function (ref) (view 'read ref))))
=> (nil nil nil nil)
```

## Keep authors and inboxes under runtime control

An entity writer cannot sign a message as another author or redirect
deliveries by replacing the conversation. Both failures leave the same
checkpoint available to readers.

```rbel example=conversation-index-writes
(do
  (require "~@/projects/cwp-launch/examples/conversations/index.rbel.md")
  (set graph (conversation/initialize--conversation-graph
    '((ref demo) (runtime_ref local) (bindings ((dan desktop)))
      (grants ((edit dan (write-entities))))
      (resources (((demo conversation 0) ((message_refs nil)) (dan)))))))
  (set session (cwr/open--session graph 'dan)
       before (cwr/get--graph-state graph))
  (define-function attempt (row)
    (try reason (cwr/write--entities session (list row) '(edit)) reason 'unexpected))
  (list (attempt '((demo message 1) ((author_ref sam) (text "Hello")) (dan)))
        (attempt '((demo conversation 0) ((inboxes ((sam inbox)))) (dan)))
        (identical? before (cwr/get--graph-state graph))))
=> (permission-denied permission-denied t)
```
