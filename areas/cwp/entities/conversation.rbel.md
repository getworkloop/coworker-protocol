# Conversations and messages

A conversation contains messages in posting order. Each message belongs
to one conversation and records who wrote it and what they said.

The Coworker Protocol (CWP) defines the fields and links that apps use
to display messages and open the conversation they belong to. The
[runtime](../../cwr/entity-index.rbel.md) checks which records the reader
can see.

```rbel code
(namespace cwp)
```

## What the message contains

The app needs an author and some text. The message type names those
fields and their expected values. A conversation has no display fields
in this first example. Its messages come from a relationship.

A **pin** pairs a name with a [definition revision](../cwp.rbel.md#what-does-a-version-mean).
For example, `(message (discussion message original))` identifies the original message
definition. The index uses this definition for messages stored before
records carried explicit pins.

```rbel code
(define-function define--conversation-types ()
  (record/create
    'conversation (record/create 'pin '(conversation (discussion conversation original)) 'fields nil)
    'message (record/create 'pin '(message (discussion message original))
                            'fields (record/create 'author_ref 'symbol 'text 'text))))
(export define--conversation-types)
```

In RBel the function comes first. The call to `record/get` below takes
the definitions and looks up the name `message`. The quote tells RBel
to use the name itself.

```rbel example=conversation-message-type
(record/get (cwp/define--conversation-types) 'message)
=> ((pin (message (discussion message original))) (fields ((author_ref symbol) (text text))))
```

## Which fields the app receives

The [field projection](../entity.rbel.md#which-fields-an-app-receives)
returns the author and text in declaration order. The app can rely on
both fields being present.

Dan posts “Meet at noon”. Adding the conversation reference to the stored
record leaves the displayed message unchanged.
An empty text field is valid. Omitting that field has a different meaning.

```rbel example=conversation-message-fields
(do
  (require "~@/areas/cwp/entity.rbel.md")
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
  (record/create 'pin '(contains (discussion contains original))
                 'from '(conversation (discussion conversation original)) 'to '(message (discussion message original))
                 'ordered-many 'message_refs 'inverse-one 'conversation_ref))
(export define--message-relationship)
```

The relationship has its own revision. When a reader opens a notification
for Dan’s message, the app follows `conversation_ref` back to conversation
0 in the demo graph.

```rbel example=conversation-message-link
(record/get (cwp/define--message-relationship) 'pin)
=> (contains (discussion contains original))

(with (link (cwp/define--message-relationship)
       post '((author_ref dan) (text "Meet at noon") (conversation_ref (demo conversation 0))))
  (record/get post (record/get link 'inverse-one)))
=> (demo conversation 0)
```

## Conversation schema

The [schema](../entity.rbel.md#entity-schemas) puts both types and their
link together so a caller can pass them to the runtime in one value.

```rbel code
(define-function define--conversation-schema ()
  (record/create 'types (define--conversation-types)
                 'relationships (list (define--message-relationship))))
(export define--conversation-schema)
```

```rbel example=conversation-schema
(record/get (cwp/define--conversation-schema) 'relationships)
=> (((pin (contains (discussion contains original))) (from (conversation (discussion conversation original))) (to (message (discussion message original))) (ordered-many message_refs) (inverse-one conversation_ref)))
```
