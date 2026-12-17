# Memory session fixture

The host supplies a mode, then one line per batch. Each request evaluates a
fixed batch and writes a checkpoint after it returns. This is an artificial
allocation/lifetime control, not an Abracadabra proposal session. Each list
contains 32 freshly constructed pairs.

```rbel code
(set memory/history nil memory/count 0)
(set memory/mode (rbel/read-line rbel/stdin))
(if (not (or (= memory/mode (append "retained" (list \lf)))
            (= memory/mode (append "cycle" (list \lf)))
            (= memory/mode (append "acyclic" (list \lf)))
            (= memory/mode (append "bounded" (list \lf)))))
    (error 'unknown-memory-mode))
(define-function memory/batch ()
  (repeat 16
    (if (= memory/mode (append "retained" (list \lf)))
        (set memory/history
          (prepend memory/history
                (list 'a 'b 'c 'd 'e 'f 'g 'h
                      'a 'b 'c 'd 'e 'f 'g 'h
                      'a 'b 'c 'd 'e 'f 'g 'h
                      'a 'b 'c 'd 'e 'f 'g 'h)))
        (= memory/mode (append "cycle" (list \lf)))
        (let cell (prepend nil 'cycle) (bel/xdr cell cell) nil)
        (= memory/mode (append "acyclic" (list \lf)))
        (let cell (prepend nil 'cycle) nil)
        (list 'a 'b 'c 'd 'e 'f 'g 'h
              'a 'b 'c 'd 'e 'f 'g 'h
              'a 'b 'c 'd 'e 'f 'g 'h
              'a 'b 'c 'd 'e 'f 'g 'h))))
(rbel/write-text (append "MEMORY_READY" (list \lf)) rbel/stdout)
(while (set memory/input (rbel/read-line rbel/stdin))
  (if (= memory/input (append "verify" (list \lf)))
      (if (not (= (length memory/history) memory/count)) (error 'memory-count-mismatch))
      (= memory/input (append "clear" (list \lf)))
      (set memory/history nil memory/count 0)
      (do (memory/batch)
          (if (= memory/mode (append "retained" (list \lf)))
              (set memory/count (+ memory/count 16)))))
  (rbel/write-text (append "MEMORY_DONE" (list \lf)) rbel/stdout))
```
