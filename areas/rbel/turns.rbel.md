# Cooperative turns during ordered output

A producer can yield between chunks without handing its entire event stream
to a nested event loop. One checkpoint admits at most one compatible event.
If the head cannot run yet, the scheduler holds it for the outer turn.
It never polls past that event. This also protects adapters that keep
request data alive only until the next poll.

The poll function returns nil when idle. The handler must return true
only after consuming the event. The caller owns a single producer and
calls next before polling the same source again.

```rbel code
(namespace turns)
(define-function scheduler (poll handle receive)
  (let pending nil
    (list
      (function ()
        (unless pending
          (let event (poll)
            (when (and event (not (handle event))) (set pending event)))))
      (function ()
        (if pending
            (let event pending (set pending nil) event)
            (receive))))))
(export scheduler)
```
