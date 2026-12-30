# Disposable worker probes

Signal entry before stressing the evaluator. The binary tree keeps stack
depth small. The allocation probe first doubles a small seed and signals
that it fits. It keeps doubling until the linear memory ceiling stops it.

```rbel code
(namespace pressure)
(define-function visit (depth)
  (if (= depth 0) 1 (do (visit (- depth 1)) (visit (- depth 1)))))
(define-function grow (items)
  (grow (rbel/capability 'write-datum (list items items))))
(define-function run (mode)
  (let seed (rbel/capability 'entered mode)
    (if (= mode "allocate")
        (let doubled (rbel/capability 'write-datum (list seed seed))
          (rbel/capability 'entered "expanded")
          (grow doubled))
        (= mode "calls") (rbel/capability 'entered mode)
        (visit 40))))
(export run)
```
