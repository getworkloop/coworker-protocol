# Pinned graph reader

Each native reader has one private evaluator. The base installs a private
index once. New roots contain immutable, consecutive commit records.
A lane can skip jobs and catch up without consulting the writer's head.

```rbel code
(namespace cwr)
(require "~@/experiments/block-tree/tree.rbel.md")
(require "~@/areas/cwr/entity-query.rbel.md")
(set replica nil registrations nil base nil)

(define-function seed--reader (root)
  (set base (bt/bt-get root "base")
       replica (rbel/snapshot 'fetch base)
       registrations nil)
  (unless replica (error 'missing-base))
  t)
(export seed--reader)

(define-function replay--commit (root prior)
  (with (version (+ 1 (first prior))
         ref (bt/bt-get root (append "v" (to-text version)))
         (at rows requests replacement) (rbel/snapshot 'fetch ref)
         config (or replacement (first replica)))
    (unless (= version at) (error 'non-contiguous-commit))
    (let state (cwr/index--changes (record/get config 'ref) prior
                 (list at (append rows (second prior)) (append requests (third prior)))
                 (record/get config 'bindings))
      (bel/xar replica config)
      (bel/xar (second replica) state))
    rows))

(define-function read--root (root target key)
  (unless (= base (bt/bt-get root "base")) (error 'wrong-root))
  (unless (get key registrations)
    (with ((actor integration grants query bindings . cache)
             (rbel/snapshot 'fetch (bt/bt-get root key))
           session (cwr/open--session replica actor integration))
      (bel/push (list key (list session grants query bindings cache)) registrations)))
  (with ((session grants query bindings cache) (record/get registrations key)
         prior nil changes nil current (cwr/get--graph-state replica))
    (while (not (= target (to-text (first current))))
      (set prior current changes (replay--commit root prior)
           current (cwr/get--graph-state replica)))
    (cwr/execute--entity-query session grants query bindings)))
(export read--root)
```
