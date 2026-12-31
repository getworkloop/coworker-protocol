# Workloop’s standing participation intent, revision 1

Apply once per committed human message. The trusted scheduler supplies two
independent facts. Workloop can fund a bounded Vertex turn. The graph can
permit this coworker to disclose the current turn and recent answered turns to this implementation.
Neither grant conveys the other. This short-lived CWR session represents
only that invocation. No tools, other graphs or alternate routes.

```rbel code
(namespace inference)
(require "~cwr")

(define-function resolve (sponsored disclosed eligible visitor limit total recent global active own)
  (with (grants (append (when sponsored '((workloop coworker (answer-vertex))))
                       (when disclosed '((source coworker (disclose-recent-to-vertex)))))
         graph (cwr/initialize--graph
                 (record/create 'ref 'turn 'runtime_ref 'here
                                'bindings '((coworker app)) 'grants grants))
         session (cwr/open--session graph 'coworker))
    (if (not (safe (cwr/authorize--operation session 'answer-vertex '(workloop)))) 'offline
        (or (>= visitor limit) (>= total 500)) 'exhausted
        (not (safe (cwr/authorize--operation session 'disclose-recent-to-vertex '(source)))) 'denied
        (not eligible) 'denied
        (or (>= recent 12) (>= global 24) (>= active 2) (>= own 1)) 'busy
        'vertex-gemini)))
(export resolve)
```

A unit is one Vertex generation capped at 512 output tokens. Count all
reservations including failed or uncertain attempts for the lifetime of
the rolling day. Recent counts cover the preceding minute. Scope the
visitor to the persistent personal graph, including after claim.
