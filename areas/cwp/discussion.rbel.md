# Conversations and messages

Dan posts “Meet at noon” in the planning conversation. A teammate opens
the message from a notification. How does the app know what to display
and which conversation to open?

The Coworker Protocol (CWP) describes the fields an app can expect and
the links it can follow. The [runtime](../cwr/entity-index.rbel.md) checks
which records the teammate can read. The examples below use the same
message throughout.

```rbel code
(namespace cwp)
```

## What the message contains

The app needs an author and some text. The message type names those
fields and their expected values. A conversation has no display fields
in this first example. Its messages come from a relationship.

Each definition has a **pin**, a type name paired with a revision number.
The pair `(message 1)` means revision 1 of the message type. This reader
uses revision 1 for existing records that predate explicit
[type revisions](cwp.rbel.md#what-does-a-version-mean).

```rbel code
(define-function define--discussion-types ()
  (record/create
    'conversation (record/create 'pin '(conversation 1) 'fields nil)
    'message (record/create 'pin '(message 1)
                            'fields (record/create 'author_ref 'symbol 'text 'text))))
(export define--discussion-types)
```

In RBel the function comes first. The call to `record/get` below takes
the definitions and looks up the name `message`. The quote tells RBel
to use the name itself.

```rbel example=discussion-message-type
(record/get (cwp/define--discussion-types) 'message)
=> ((pin (message 1)) (fields ((author_ref symbol) (text text))))
```

## Which fields the app receives

A projection is the part of a stored record that the type exposes.
For Dan's message it contains the author and text in declaration order.
The app can rely on both fields being present. A missing field or a
value of the wrong type raises `invalid-entity-field`.

```rbel code
(define-function project--entity-fields (data definition)
  (map (record/get definition 'fields)
    (function ((key kind))
      (with (entry (get key data) value (and entry (second entry)))
        (unless (and entry (= (length entry) 2)
                     (if (identical? kind 'symbol) (and value (symbol? value))
                         (identical? kind 'text) (string? value)))
          (error 'invalid-entity-field))
        (list key value)))))
(export project--entity-fields)
```

Adding the conversation reference leaves the displayed message unchanged.
An empty text field is valid. Omitting that field has a different meaning.

```rbel example=discussion-message-fields
(do
  (set message-type (record/get (cwp/define--discussion-types) 'message)
       noon-post (record/create 'author_ref 'dan 'text "Meet at noon"))
  (cwp/project--entity-fields noon-post message-type))
=> ((author_ref dan) (text "Meet at noon"))

(cwp/project--entity-fields (record/with noon-post 'conversation_ref '(demo conversation 0)) message-type)
=> ((author_ref dan) (text "Meet at noon"))

(cwp/project--entity-fields (record/with noon-post 'text "") message-type)
=> ((author_ref dan) (text nil))

(try reason (cwp/project--entity-fields '((author_ref dan)) message-type) reason 'unexpected)
=> invalid-entity-field

(try reason (cwp/project--entity-fields (record/with noon-post 'text 12) message-type) reason 'unexpected)
=> invalid-entity-field
```

## Where Dan posted

The conversation lists messages in posting order in `message_refs`.
Each message names one conversation in `conversation_ref`. These fields
describe the same link from opposite ends. The runtime follows it only
when the fields agree and the reader can see both records. A link with
its own audience would need a separate permission check.

```rbel code
(define-function define--message-relationship ()
  (record/create 'pin '(contains 1)
                 'from '(conversation 1) 'to '(message 1)
                 'ordered-many 'message_refs 'inverse-one 'conversation_ref))
(export define--message-relationship)
```

The notification starts at the message. The inverse field leads back
to conversation 0 in the demo graph.

```rbel example=discussion-message-link
(with (link (cwp/define--message-relationship)
       post '((author_ref dan) (text "Meet at noon") (conversation_ref (demo conversation 0))))
  (record/get post (record/get link 'inverse-one)))
=> (demo conversation 0)
```
