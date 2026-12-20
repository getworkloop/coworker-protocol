# Which messages belong in a reply?

Suppose a new message arrives while an earlier request waits for a reply.
The [text adapter](model-response.rbel.md) builds the prompt from the
conversation up to and including the message that triggered the request.
A later message belongs to a different point in the conversation.

Run this check from the adapter directory. In the first list, `source`
marks the request. Only `earlier` and `source` should remain. In the
second list, `source` is missing. The adapter must raise an error because
it cannot tell where to stop. Both checks must pass before the program
prints `response-source-check-passed`.

```rbel code=check
(require "model-response.rbel.md")
(if (not (= (cwr/collect--history '(earlier source later) 'source) '(earlier source)))
    (error 'wrong-source-boundary))
(try problem (cwr/collect--history '(earlier later) 'source)
  nil
  (error 'missing-source-accepted))
(rbel/write-text "response-source-check-passed
" rbel/stdout)
```
