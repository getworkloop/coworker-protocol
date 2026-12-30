# Preview a conversation change

This parent owns a **local fixture** with four fields, the conversation
name, revision, title and messages. It asks a child to propose a message
and a new title. Only the name crosses into the child. The host grants
one lookup of the selected title. The child gets no writer.

```rbel code=request
(namespace preview)
(define-function request (graph program)
  (let box (sandbox/with-data (first graph) '(read-title) 512)
    (sandbox/inspect (sandbox/run box program))))
(export request)
```

For this example the parent accepts exactly two operations in order,
both targeting the selected conversation. Check every field before
constructing any new state. A text label such as `"set-title"` is distinct
from the symbol `set-title`.

```rbel code=policy
(define-function fields? (value size)
  (and (list? value) (= (length value) size)))

(define-function allowed? (action kind target size)
  (and (fields? action 3)
       (= (first action) kind)
       (= (second action) target)
       (third action)
       (string? (third action))
       (<= (length (third action)) size)))

(define-function valid? (target actions)
  (and (fields? actions 2)
       (allowed? (first actions) 'send-message target 160)
       (allowed? (second actions) 'set-title target 64)))

(define-function review (graph reply)
  (if (and (fields? reply 2) (= (first reply) 'ok)
           (valid? (first graph) (second reply)))
      (list 'ready (first graph) (second graph) (second reply))
      '(rejected)))
(export review)
```

The trusted caller retains the exact reviewed value as encoded data outside
the child. It can discard the proposal or present that same value after
approval. Recheck the conversation, revision and policy. The parent returns
the new graph in one value. It never evaluates a proposed operation.

```rbel code=decision
(define-function decide (graph reviewed choice)
  (if (= choice 'discard) (list 'discarded graph)
      (and (= choice 'approve) (fields? reviewed 4)
           (= (first reviewed) 'ready)
           (= (second reviewed) (first graph))
           (valid? (first graph) (third (rest reviewed))))
      (if (= (third reviewed) (second graph))
          (let actions (third (rest reviewed))
            (list 'applied
                  (list (first graph) (+ (second graph) 1)
                        (third (second actions))
                        (append (third (rest graph))
                                (list (third (first actions)))))))
          (list 'stale graph))
      (list 'rejected graph)))
(export decide)
```

Run the [fixture tests](integrations/typescript/sandbox_preview_test.ts)
with the [TypeScript host](integrations/typescript/README.md#sandboxes).
For a live service, authorization and revision checks would need to happen
at the point of the write. This example has no connection to a live graph.
