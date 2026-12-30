# Discussion indexes

Lee opens a conversation with hundreds of messages. The app needs to
find each post and let Lee follow a notification back to the conversation.
Searching the graph's entire history for each step repeats the same work.

CWR builds a **view** for Lee's session at one checkpoint. It finds each
readable version once, then records which messages belong to which
conversations. The app can follow those links until the graph changes.
The [working example](#from-a-notification-to-the-conversation) shows both
directions.

```rbel code
(namespace cwr)
(require "~cwr")
(require "~@/areas/cwp/discussion.rbel.md")
```

## How a reference leads to a record

In `(demo message 10)`, `demo` identifies the graph, `message` names the
kind of record and 10 identifies the message within that kind.
Conversation 10 and message 10 have separate trees. A reference to
another graph cannot select a local record.

```rbel code
(define-function local-reference? (ref space)
  (and (list? ref) (= 3 (length ref)) (= space (first ref))
       (symbol? (second ref)) (integer? (third ref)) (>= (third ref) 0)))
```

Each digit leads to a child in the tree. The node for 1 can hold a
message and still have a child for the next digit of 10. The symbol
`entry` holds the value at a node. Each child uses a character as its key.

A lookup follows the digits until it reaches the entry. An update returns
a tree with a new path to that entry. The other branches stay shared.

```rbel code
(define-function find--entry (tree digits)
  (while (and tree digits)
    (set tree (record/get tree (first digits)) digits (rest digits)))
  (record/get tree 'entry))

(define-function with-entry (tree digits entry)
  (if digits
      (let digit (first digits)
        (record/with tree digit
          (with-entry (record/get tree digit) (rest digits) entry)))
      (record/with tree 'entry entry)))
```

Adding message 10 leaves message 1 intact. The original tree still
answers only the first lookup.

```rbel example=discussion-shared-prefix
(with (original (with-entry nil "1" 'one)
       extended (with-entry original "10" 'ten))
  (list (find--entry extended "1") (find--entry extended "10")
        (find--entry original "10")))
=> (one ten nil)
```

The index holds one tree for each [declared type](../cwp/discussion.rbel.md).
A new tree starts empty. Its named field distinguishes it from a kind
that the view does not support.

```rbel code
(define-function create--trees (types)
  (map types (function ((kind definition)) (list kind nil))))

(define-function lookup (trees ref)
  (let (space kind number) ref
    (find--entry (record/get trees kind) (to-text number))))

(define-function with-resource (trees ref entry)
  (let (space kind number) ref
    (record/with trees kind
      (with-entry (record/get trees kind) (to-text number) entry))))
```

## Which version can Lee see?

Suppose Lee could read a message yesterday and lost access today.
Returning yesterday's version would reveal a message Lee can no longer
read. CWR visits the [stored rows](runtime.rbel.md) newest first.
The first version at or before the checkpoint settles the lookup.
A denial occupies the entry just as a readable version does.

The builder also collects the readable references. They give the next
step a way to find the conversations without scanning the history again.

```rbel code
(define-function index--latest-versions (rows types space actor checkpoint)
  (with (trees (create--trees types) readable nil)
    (while rows
      (let (ref version readers data) (first rows)
        (when (and (local-reference? ref space) (get (second ref) types)
                   (<= version checkpoint) (not (lookup trees ref)))
          (let entry (if (contains? readers actor)
                         (do (set readable (prepend readable ref))
                             (record/create 'version version 'data data))
                         'denied)
            (set trees (with-resource trees ref entry)))))
      (set rows (rest rows)))
    (list trees readable)))

(define-function visible-entry (trees ref space)
  (when (local-reference? ref space)
    (let entry (lookup trees ref)
      (unless (identical? entry 'denied) entry))))
```

## How a message leads back to its conversation

The conversation lists its messages in posting order. Each message also
names its conversation. CWR links them only when Lee can read both and
the message points back to that conversation. The first accepted link
sets the message's parent, so a repeated reference cannot add a second
copy to the conversation.

```rbel code
(define-function link--messages (trees space relationship ref conversation)
  (with (target (first (record/get relationship 'to))
         forward (record/get relationship 'ordered-many)
         inverse (record/get relationship 'inverse-one)
         keys (record/get (record/get conversation 'data) forward)
         linked nil)
    (while keys
      (with (key (first keys) message (visible-entry trees key space))
        (when (and message (identical? target (second key))
                   (not (record/get message 'incoming))
                   (= ref (record/get (record/get message 'data) inverse)))
          (set trees (with-resource trees key (record/with message 'incoming ref))
               linked (prepend linked key))))
      (set keys (rest keys)))
    (with-resource trees ref (record/with conversation 'outgoing (reverse linked)))))
```

The relationship names the type that owns the ordered list. Only
references of that type start a traversal.

```rbel code
(define-function index--relationships (trees readable space relationship)
  (let source (first (record/get relationship 'from))
    (while readable
      (let ref (first readable)
        (when (identical? source (second ref))
          (set trees (link--messages trees space relationship ref (lookup trees ref)))))
      (set readable (rest readable)))
    trees))
```

## What a lookup returns

A read reports the checkpoint of the view and the version of the record.
They can differ because posting a second message leaves the first message
unchanged. The type determines which fields appear in the reply. The
two link operations return only references that passed the checks above.

```rbel code
(define-function read--entry (entry operation definition checkpoint)
  (if (identical? operation 'outgoing) (record/get entry 'outgoing)
      (identical? operation 'incoming) (record/get entry 'incoming)
      (identical? operation 'read)
      (record/create 'checkpoint_ref checkpoint 'version_ref (record/get entry 'version)
                     'type (record/get definition 'pin)
                     'data (cwp/project--entity-fields (record/get entry 'data) definition))
      (error 'unknown-index-operation)))
```

## From a notification to the conversation

The session needs a read grant before CWR builds either index.
The returned function remembers the graph state and configuration.
A commit or configuration replacement makes the view stale. The caller
can open a fresh view to repeat the query at the new checkpoint.

```rbel code
(define-function open--discussion-index (session grants)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         config (first graph) space (record/get config 'ref)
         state (cwr/get--graph-state graph)
         (checkpoint rows sends) state
         types (cwp/define--discussion-types)
         relationship (cwp/define--message-relationship))
    (each endpoint (list (record/get relationship 'from) (record/get relationship 'to))
      (unless (= endpoint (record/get (record/get types (first endpoint)) 'pin))
        (error 'unknown-entity-type)))
    (with ((trees readable) (index--latest-versions rows types space actor checkpoint)
           index (index--relationships trees readable space relationship))
      (function (operation ref)
        (unless (and (identical? state (cwr/get--graph-state graph))
                     (identical? config (first graph)))
          (error 'stale-entity-index))
        (let entry (visible-entry index ref space)
          (when entry
            (read--entry entry operation (record/get types (second ref)) checkpoint)))))))
(export open--discussion-index)
```

Lee's notification identifies message 1. The same view shows Lee its
contents, its conversation and the posts in that conversation.
An unknown reference gives the same answer as a hidden one.

```rbel example=discussion-notification
(do
  (set notification-graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((lee desktop)))
      (grants ((inspect lee (read-resource))))
      (resources (((demo conversation 0) ((message_refs ((demo message 1)))) (lee))
                  ((demo message 1) ((conversation_ref (demo conversation 0))
                                     (author_ref dan) (text "Meet at noon")) (lee)))))))
  (set notification-view (cwr/open--discussion-index (cwr/open--session notification-graph 'lee) '(inspect)))
  (record/get (notification-view 'read '(demo message 1)) 'data))
=> ((author_ref dan) (text "Meet at noon"))

(notification-view 'incoming '(demo message 1))
=> (demo conversation 0)

(notification-view 'outgoing '(demo conversation 0))
=> ((demo message 1))

(notification-view 'read '(demo message 2))
=> nil
```

The [integration examples](test-entity-index.rbel.md) follow the same
operations through a second post and a change in readership.
