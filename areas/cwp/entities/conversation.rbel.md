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

A **pin** pairs the [logical type and its immutable definition](../cwp.rbel.md#what-does-a-version-mean).
Each conversation and message stores only its definition UUID.

```rbel code
(define-function define--conversation-types ()
  (record/create
    'conversation (record/create 'publisher 'discussion 'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73c64d802755) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73c64d802755@01a2c7e6-dd36-7683-8cbe-73c7517b913a)) 'fields nil)
    'message (record/create 'publisher 'discussion 'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc@01a2c7e6-dd36-7683-8cbe-73c170d3b8c2))
                            'fields (record/create 'author_ref 'symbol 'text 'text))))
(export define--conversation-types)
```

In RBel the function comes first. The call to `record/get` below takes
the definitions and looks up the name `message`. The quote tells RBel
to use the name itself.

```rbel example=conversation-message-type
(record/get (cwp/define--conversation-types) 'message)
=> ((publisher discussion) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc@01a2c7e6-dd36-7683-8cbe-73c170d3b8c2))) (fields ((author_ref symbol) (text text))))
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
  (record/create 'name 'contains 'publisher 'discussion 'pin '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73cc426a1525) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73cc426a1525@01a2c7e6-dd36-7683-8cbe-73cd6ca6985a))
                 'from 'cwp://01a2c7e6-dd36-7683-8cbe-73c64d802755@01a2c7e6-dd36-7683-8cbe-73c7517b913a 'to 'cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc@01a2c7e6-dd36-7683-8cbe-73c170d3b8c2
                 'ordered-many 'message_refs 'inverse-one 'conversation_ref))
(export define--message-relationship)
```

The relationship has its own revision. When a reader opens a notification
for Dan’s message, the app follows `conversation_ref` back to conversation
0 in the demo graph.

```rbel example=conversation-message-link
(record/get (cwp/define--message-relationship) 'pin)
=> ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73cc426a1525) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73cc426a1525@01a2c7e6-dd36-7683-8cbe-73cd6ca6985a))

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
=> (((name contains) (publisher discussion) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73cc426a1525) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73cc426a1525@01a2c7e6-dd36-7683-8cbe-73cd6ca6985a))) (from cwp://01a2c7e6-dd36-7683-8cbe-73c64d802755@01a2c7e6-dd36-7683-8cbe-73c7517b913a) (to cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc@01a2c7e6-dd36-7683-8cbe-73c170d3b8c2) (ordered-many message_refs) (inverse-one conversation_ref)))
```
