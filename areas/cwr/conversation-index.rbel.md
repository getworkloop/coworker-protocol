# Conversation indexes

The Coworker Runtime (CWR) indexes conversations and messages so an
app can list posts in order or find the conversation for a message
without scanning the graph history for each lookup.

The index covers one reader’s session at one checkpoint. This **view**
includes only records the reader can access. The [working example](#from-a-notification-to-the-conversation)
shows how the app follows the links in both directions.

```rbel code
(namespace cwr)
(require "~cwr")
(require "~@/areas/cwp/entity.rbel.md")
(require "~@/areas/cwp/entities/conversation.rbel.md")
```

## How a reference leads to a record

In `(demo message 10)`, `demo` identifies the graph, `message` names the
kind of record and 10 identifies the message within that kind. The
local key can also be a canonical lowercase UUIDv7. A graph can contain
both kinds of keys as records acquire permanent identities.
Conversation 10 and message 10 have separate trees. A reference to
another graph cannot select a local record.

```rbel code
(define-function uuidv7? (key)
  (and (= (length key) 36)
       (with (group-two (drop key 8) group-three (drop group-two 5)
              group-four (drop group-three 5) group-five (drop group-four 5))
         (and (all? (list group-two group-three group-four group-five)
                    (function (group) (identical? (first group) \-)))
              (identical? (second group-three) \7)
              (contains? "89ab" (second group-four))
              (all? (list (take key 8) (take (rest group-two) 4)
                          (take (rest group-three) 4) (take (rest group-four) 4)
                          (rest group-five))
                    (function (part)
                      (all? part (function (digit) (contains? "0123456789abcdef" digit)))))))))

(define-function local-reference? (ref space)
  (and (list? ref) (= 3 (length ref)) (= space (first ref))
       (symbol? (second ref))
       (let key (third ref)
         (or (and (integer? key) (>= key 0)) (and key (string? key))))))
```

Integer keys follow their decimal digits. The node for 1 can hold a
message and still have a child for the next digit of 10. The symbol
`entry` holds the value at a node. Each child uses a character as its key.

UUIDs issued together share a timestamp. Four hexadecimal digits from
the random tail select a branch. The last step compares the complete
UUID, so two messages can share all four digits and still be distinct.
The index checks UUID syntax when it admits a row. A lookup can only
match a complete key that passed this check.

A lookup follows the path until it reaches the entry. An update returns
a tree with a new path to that entry. The other branches stay shared.

```rbel code
(define-function key-path (key)
  (if (integer? key) (to-text key)
      (append (take (drop key 24) 4) (list key))))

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

```rbel example=conversation-shared-prefix
(with (original (with-entry nil "1" 'one)
       extended (with-entry original "10" 'ten))
  (list (find--entry extended "1") (find--entry extended "10")
        (find--entry original "10")))
=> (one ten nil)
```

The index holds one tree for each [declared type](../cwp/entities/conversation.rbel.md).
A new tree starts empty. Its named field distinguishes it from a kind
that the view does not support.

```rbel code
(define-function create--trees (types)
  (map types (function ((kind definition)) (list kind nil))))

(define-function lookup (trees ref)
  (let (space kind key) ref
    (find--entry (record/get trees kind) (key-path key))))

(define-function with-resource (trees ref entry)
  (let (space kind key) ref
    (record/with trees kind
      (with-entry (record/get trees kind) (key-path key) entry))))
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
                   (<= version checkpoint) (not (lookup trees ref))
                   (or (integer? (third ref)) (uuidv7? (third ref))))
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
(define-function open--conversation-index (session grants)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         config (first graph) space (record/get config 'ref)
         state (cwr/get--graph-state graph)
         (checkpoint rows sends) state
         types (cwp/define--conversation-types)
         relationship (cwp/define--message-relationship))
    (each endpoint (list (record/get relationship 'from) (record/get relationship 'to))
      (unless (= endpoint (record/get (record/get types (first endpoint)) 'pin))
        (error 'unknown-entity-type)))
    (with ((trees readable) (index--latest-versions rows types space actor checkpoint)
           index (index--relationships trees readable space relationship))
      (function (operation ref)
        (unless (and (identical? state (cwr/get--graph-state graph))
                     (identical? config (first graph)))
          (error 'stale-conversation-index))
        (let entry (visible-entry index ref space)
          (when entry
            (read--entry entry operation (record/get types (second ref)) checkpoint)))))))
(export open--conversation-index)
```

Lee's notification identifies message 1. The same view shows Lee its
contents, its conversation and the posts in that conversation.
An unknown reference gives the same answer as a hidden one.

```rbel example=conversation-notification
(do
  (set notification-graph (cwr/initialize--graph
    '((ref demo) (runtime_ref local) (bindings ((lee desktop)))
      (grants ((inspect lee (read-resource))))
      (resources (((demo conversation 0) ((message_refs ((demo message 1)))) (lee))
                  ((demo message 1) ((conversation_ref (demo conversation 0))
                                     (author_ref dan) (text "Meet at noon")) (lee)))))))
  (set notification-view (cwr/open--conversation-index (cwr/open--session notification-graph 'lee) '(inspect)))
  (record/get (notification-view 'read '(demo message 1)) 'data))
=> ((author_ref dan) (text "Meet at noon"))

(notification-view 'incoming '(demo message 1))
=> (demo conversation 0)

(notification-view 'outgoing '(demo conversation 0))
=> ((demo message 1))

(notification-view 'read '(demo message 2))
=> nil
```

The [integration examples](test-conversation-index.rbel.md) follow the same
operations through a second post and a change in readership.
