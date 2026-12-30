# Conversation and message types

A conversation contains an ordered sequence of messages. A message belongs
to one conversation. The same association answers both “what was posted
here?” and “where was this posted?”

This is an executable subset of the [CWP type model](cwp.rbel.md#what-does-a-version-mean).
Revision 1 describes existing CWR resources with local keys of the form
`(graph kind ordinal)`. Ordinals are nonnegative integers and can repeat
across kinds. The pins describe how this reader interprets legacy data.
They do not imply that old records stored explicit type revisions.

```rbel code
(namespace cwp)

(define-function discussion-types ()
  '((conversation ((pin (conversation 1)) (fields nil)))
    (message ((pin (message 1)) (fields ((author_ref symbol) (text text)))))))
(export discussion-types)
```

The order of the forward field is the conversation's order, even when
message numbers sort differently. The inverse field names the same edge.
Both assertions must agree and both endpoints must be readable. This
definition applies to links that share their endpoints' visibility.
An independently governed link needs a separate visibility check.

```rbel code
(define-function contains-messages ()
  '((pin (contains 1))
    (from (conversation 1)) (to (message 1))
    (ordered-many message_refs) (inverse-one conversation_ref)))
(export contains-messages)
```

## Project the declared fields

Give the projector a type definition and the selected version's data.
It checks the declared fields and leaves relationship traversal to CWR.
An incompatible field raises an error rather than changing the result shape.

```rbel code
(define-function project--entity-fields (definition data)
  (with (fields (record/get definition 'fields) result nil)
    (while fields
      (with ((key kind) (first fields) entry (get key data) value (and entry (second entry)))
        (unless (and entry (= (length entry) 2)
                     (if (identical? kind 'symbol) (and value (symbol? value))
                         (identical? kind 'text) (string? value)))
          (error 'invalid-entity-field))
        (set result (prepend result (list key value))))
      (set fields (rest fields)))
    (reverse result)))
(export project--entity-fields)
```

Other stored fields are outside this projection. See the
[CWR index](../cwr/entity-index.rbel.md) for the derived structures.
