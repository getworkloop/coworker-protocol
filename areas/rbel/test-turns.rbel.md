# Cooperative scheduling

A checkpoint handles at most one event and cannot skip a parked write.

```rbel example=turns-respect-barriers
(require "turns.rbel.md")
=> nil
(with (events '(read write read)
       seen nil
       poll (function () (let event (first events) (set events (rest events)) event))
       handle (function (event)
         (when (= event 'read) (set seen (prepend seen event)) t))
       (checkpoint next) (turns/scheduler poll handle poll))
  (checkpoint)
  (checkpoint)
  (checkpoint)
  (list seen (next) (next)))
=> ((read) write read)
```
