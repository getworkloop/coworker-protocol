# Conversations and messages

A conversation contains messages in posting order. Each message belongs
to one conversation and records who wrote it and what they said.

The Coworker Protocol (CWP) defines the fields and links that apps use
to display messages and open the conversation they belong to. The
[runtime](../cwr/conversation-index.rbel.md) checks which records the reader
can see.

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
(define-function define--conversation-types ()
  (record/create
    'conversation (record/create 'pin '(conversation 1) 'fields nil)
    'message (record/create 'pin '(message 1)
                            'fields (record/create 'author_ref 'symbol 'text 'text))))
(export define--conversation-types)
```

In RBel the function comes first. The call to `record/get` below takes
the definitions and looks up the name `message`. The quote tells RBel
to use the name itself.

```rbel example=conversation-message-type
(record/get (cwp/define--conversation-types) 'message)
=> ((pin (message 1)) (fields ((author_ref symbol) (text text))))
```

## Which fields the app receives

A projection is the part of a stored record that the type exposes.
For a message it contains the author and text in declaration order.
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

Dan posts “Meet at noon”. Adding the conversation reference to the stored
record leaves the displayed message unchanged.
An empty text field is valid. Omitting that field has a different meaning.

```rbel example=conversation-message-fields
(do
  (set message-type (record/get (cwp/define--conversation-types) 'message)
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

When a reader opens a notification for Dan’s message, the app follows
`conversation_ref` back to conversation 0 in the demo graph.

```rbel example=conversation-message-link
(with (link (cwp/define--message-relationship)
       post '((author_ref dan) (text "Meet at noon") (conversation_ref (demo conversation 0))))
  (record/get post (record/get link 'inverse-one)))
=> (demo conversation 0)
```
