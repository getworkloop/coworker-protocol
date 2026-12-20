# Publisher

The host runs the fixed read-only check outside the log writer. Its session
accepts one source message per invocation and returns a printable receipt.

```rbel code
(namespace teamworkloop/publisher)
(define-function valid-source (ref) (and (pair? ref) (identical? 'message (second ref))))
(define-function valid-result (ref text) (and (string? text) text))
(set coworker (cwp/define--coworker
  (record/create 'ref 'publisher
    'integrations '((publisher rbel-session session))
    'default_integration 'publisher
    'actions (record/create 'check-publication
      (cwp/define--action-contract 'check-publication valid-source valid-result)))))
(export coworker)
```
