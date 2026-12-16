# Execution planner corpus

Each example runs in a fresh interpreter environment. Compare all three
results with a fixed answer, including the order and number of occurrences.

## First ten active addresses

```rbel example=active-addresses
(do (require "~@/areas/rbel/performance/projects/execution-planner/corpus.rbel.md") t)
=> t

(answers (list roster shortlist walk) '((t a) (nil b) (t a)))
=> ((a a) (a a) (a a))

(answers (list roster shortlist walk) nil)
=> (nil nil nil)

(answers (list roster shortlist walk)
  '((nil z) (t a) (t b) (t c) (t d) (t e) (t f) (t g) (t h) (t i) (t j) (t k)))
=> ((a b c d e f g h i j) (a b c d e f g h i j) (a b c d e f g h i j))
```

## Ordered intersection

```rbel example=shared-members
(do (require "~@/areas/rbel/performance/projects/execution-planner/corpus.rbel.md") t)
=> t

(answers (list intersection shared overlap) '(b a b nil x) '(nil a a b))
=> ((b a nil) (b a nil) (b a nil))

(answers (list intersection shared overlap) '(a b) nil)
=> (nil nil nil)

(let left (list 'a)
  (let right (list 'a)
    (map (answers (list intersection shared overlap) (list left) (list right))
         (fn (items) (id left (car items))))))
=> (t t t)
```

## Group counts

```rbel example=department-counts
(do (require "~@/areas/rbel/performance/projects/execution-planner/corpus.rbel.md") t)
=> t

(answers (list counts tally histogram) '((dan ops) (sam dev) (dan ops) (pat hr)))
=> (((ops 2) (dev 1) (hr 1)) ((ops 2) (dev 1) (hr 1)) ((ops 2) (dev 1) (hr 1)))

(answers (list counts tally histogram) nil)
=> (nil nil nil)
```

## Inner join

```rbel example=department-offices
(do (require "~@/areas/rbel/performance/projects/execution-planner/corpus.rbel.md") t)
=> t

(answers (list locations assigned pair-offices)
  '((dan ops) (pat hr) (sam ops)) '((ops ny) (dev sf) (ops la) (ops la)))
=> (((dan ny) (dan la) (dan la) (sam ny) (sam la) (sam la))
    ((dan ny) (dan la) (dan la) (sam ny) (sam la) (sam la))
    ((dan ny) (dan la) (dan la) (sam ny) (sam la) (sam la)))

(answers (list locations assigned pair-offices) '((dan ops)) nil)
=> (nil nil nil)

(answers (list locations assigned pair-offices) nil '((ops ny)))
=> (nil nil nil)
```

## Top five

```rbel example=stable-winners
(do (require "~@/areas/rbel/performance/projects/execution-planner/corpus.rbel.md") t)
=> t

(answers (list podium leaders winners) '((4 a) (4 b) (4 c) (4 d) (4 e) (6 f) (4 g)))
=> (((6 f) (4 a) (4 b) (4 c) (4 d))
    ((6 f) (4 a) (4 b) (4 c) (4 d))
    ((6 f) (4 a) (4 b) (4 c) (4 d)))

(answers (list podium leaders winners) '((1 a) (2 b)))
=> (((2 b) (1 a)) ((2 b) (1 a)) ((2 b) (1 a)))
```

## Reachability

```rbel example=graph-order
(do (require "~@/areas/rbel/performance/projects/execution-planner/corpus.rbel.md") t)
=> t

(answers (list waves queue-walk explore)
  '((a c b c) (c a d) (b d e) (e e) (z x)) 'a)
=> ((a c b d e) (a c b d e) (a c b d e))

(answers (list waves queue-walk explore) nil 'isolated)
=> ((isolated) (isolated) (isolated))
```

## Live updates

```rbel example=oldest-open
(do (require "~@/areas/rbel/performance/projects/execution-planner/corpus.rbel.md") t)
=> t

(map (list next-name pending-name oldest) history)
=> ((a b nil a) (a b nil a) (a b nil a))

(answers (list next-name pending-name oldest) nil)
=> (nil nil nil)
```

## Similar results can hide different behavior

Moving a limit before a mapping operation changes which calls happen.
Swapping intersection inputs changes order and can return a different
object even when the values compare equal.

```rbel example=observable-differences
(let events nil
  (let visit (fn (x) (do (push x events) x))
    (let result (take (map '(a b c) visit) 1)
      (list result (rev events)))))
=> ((a) (a b c))

(let events nil
  (let visit (fn (x) (do (push x events) x))
    (let result (map (take '(a b c) 1) visit)
      (list result (rev events)))))
=> ((a) (a))

(list (intersection '(b a) '(a b)) (intersection '(a b) '(b a)))
=> ((b a) (a b))

(let x (list 'same)
  (let y (list 'same)
    (list (id x (car (intersection (list x) (list y))))
          (id x (car (intersection (list y) (list x)))))))
=> (t nil)
```
