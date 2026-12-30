# Disposable worker probes

Signal entry before stressing the evaluator. The binary tree keeps stack
depth small. The allocation probe retains the previous lists.

```rbel code
(namespace pressure)
(define-function visit (depth)
  (if (= depth 0) 1 (do (visit (- depth 1)) (visit (- depth 1)))))
(define-function grow (items)
  (grow (append items items)))
(define-function run (mode)
  (let seed (rbel/capability 'entered mode)
  (if (= mode "allocate") (grow seed)
      (= mode "calls") (rbel/capability 'entered mode)
      (visit 40))))
(export run)
```
