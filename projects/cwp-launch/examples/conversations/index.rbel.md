# Conversation indexes

The Coworker Runtime (CWR) indexes conversations and messages so an
app can list posts in order or find the conversation for a message
without scanning the graph history for each lookup.

The [runtime](../../../../areas/cwr/runtime.rbel.md#publish-a-checkpoint) shares one set of
indexes across sessions. A view binds a reader to one checkpoint. Open
a new view after a commit or a configuration change.

```rbel code
(namespace conversation)
(require "~@/areas/cwr/entity-index.rbel.md")
(require "~@/areas/cwp/entities/conversation.rbel.md")

(define-function initialize--conversation-graph (configuration)
  (cwr/initialize--graph configuration (cwp/define--conversation-schema)))
(export initialize--conversation-graph)

(define-function open--conversation-index (session grants)
  (let view (cwr/open--entity-index session grants)
    (function (operation ref)
      (if (identical? operation 'latest-32) (view 'latest ref 'contains 32)
          (view operation ref 'contains)))))
(export open--conversation-index)
```

## From a notification to the conversation

Lee's notification identifies message 1. The same view shows Lee its
contents, its conversation and the posts in that conversation.
An unknown reference gives the same answer as a hidden one.

```rbel example=conversation-notification
(do
  (set notification-graph (conversation/initialize--conversation-graph
    '((ref demo) (runtime_ref local) (bindings ((lee desktop)))
      (grants ((inspect lee (read-resource))))
      (resources (((demo conversation 0) ((message_refs ((demo message 1)))) (lee))
                  ((demo message 1) ((conversation_ref (demo conversation 0))
                                     (author_ref dan) (text "Meet at noon")) (lee)))))))
  (set notification-view (conversation/open--conversation-index (cwr/open--session notification-graph 'lee) '(inspect)))
  (record/get (notification-view 'read '(demo message 1)) 'data))
=> ((author_ref dan) (text "Meet at noon"))

(notification-view 'incoming '(demo message 1))
=> (demo conversation 0)

(notification-view 'latest-32 '(demo conversation 0))
=> ((demo message 1))

(notification-view 'read '(demo message 2))
=> nil
```

The [integration examples](../../../../areas/cwr/test-conversation-index.rbel.md) follow the same
operations through a second post and a change in readership.
