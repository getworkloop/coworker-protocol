# Computations for the execution planner

The [examples](test-corpus.rbel.md) compare three ways to answer each
question. The first three programs live in [addresses](addresses.rbel.md).

```rbel code
(namespace nil)
(require "addresses.rbel.md")

(def answers (functions . inputs)
  (map functions (fn (f) (apply f inputs))))
```

## Who appears on both lists?

Keep the first representative from the left, in encounter order.

```rbel code
(def shared (xs ys)
  (unique (filter xs (fn (x) (bel/mem x ys)))))

(def contains-value (x xs)
  (if xs (if (= x (car xs)) t (contains-value x (cdr xs)))))

(def overlap (xs ys (o seen nil))
  (if (no xs) nil
      (and (contains-value (car xs) ys) (no (contains-value (car xs) seen)))
        (cons (car xs) (overlap (cdr xs) ys (cons (car xs) seen)))
      (overlap (cdr xs) ys seen)))
```

## How many employees work in each department?

Input rows are (employee department). Order groups by first appearance.

```rbel code
(def department (row) (cadr row))

(def counts (rows)
  (map (unique (map rows department))
       (fn (key) (list key (length (filter rows (fn (row) (= key (department row)))))))))

(def bump (key groups)
  (if (no groups) (list (list key 1))
      (= key (car (car groups)))
        (cons (list key (+ 1 (cadr (car groups)))) (cdr groups))
      (cons (car groups) (bump key (cdr groups)))))

(def tally (rows)
  (foldl (fn (row groups) (bump (department row) groups)) nil rows))

(def histogram (rows (o groups nil))
  (if rows (histogram (cdr rows) (bump (cadr (car rows)) groups)) groups))
```

## Which offices match each employee?

An inner join preserves employee order and then office order within each
employee. Departments may have several offices, including repeated rows.

```rbel code
(def offices (row sites)
  (map (filter sites (fn (site) (= (department row) (first site))))
       (fn (site) (list (first row) (cadr site)))))

(def locations (rows sites)
  (apply bel/append (map rows (fn (row) (offices row sites)))))

(def assigned (rows sites)
  (foldr (fn (row result) (bel/append (offices row sites) result)) nil rows))

(def pair-offices (rows sites (o pending sites))
  (if (no rows) nil
      (no pending) (pair-offices (cdr rows) sites sites)
      (= (cadr (car rows)) (car (car pending)))
        (cons (list (car (car rows)) (cadr (car pending)))
              (pair-offices rows sites (cdr pending)))
      (pair-offices rows sites (cdr pending))))
```

## Which five scores win?

Rows are (score player). Earlier players win ties at the cutoff.

```rbel code
(def higher (a b) (> (car a) (car b)))
(def podium (rows) (take (sort higher rows) 5))
(def leaders (rows)
  (foldl (fn (row best-so-far) (take (insert higher row best-so-far) 5)) nil rows))

(def prefix-rows (rows slots)
  (if (or (no rows) (= slots 0)) nil
      (cons (car rows) (prefix-rows (cdr rows) (- slots 1)))))

(def place-player (row rows slots)
  (if (= slots 0) nil
      (no rows) (list row)
      (higher row (car rows)) (cons row (prefix-rows rows (- slots 1)))
      (cons (car rows) (place-player row (cdr rows) (- slots 1)))))

(def winners (rows (o ranked nil))
  (if rows (winners (cdr rows) (place-player (car rows) ranked 5)) ranked))
```

## Which nodes can we reach?

Visit once in breadth-first order. Each adjacency row starts with a node
and lists its neighbors in order. A missing row has no outgoing edges.

```rbel code
(def neighbors (node graph)
  (cdr (find (fn (row) (= node (car row))) graph)))

(def waves (graph start (o frontier (list start)) (o visited nil))
  (if (no frontier) visited
      (let reached (union visited frontier)
        (waves graph start
          (difference (apply bel/append (map frontier (fn (x) (neighbors x graph)))) reached)
          reached))))

(def queue-walk (graph start (o queue (list start)) (o seen nil))
  (if (no queue) nil
      (bel/mem (car queue) seen) (queue-walk graph start (cdr queue) seen)
      (cons (car queue)
            (queue-walk graph start (bel/append (cdr queue) (neighbors (car queue) graph))
                        (cons (car queue) seen)))))

(def adjacent (node graph)
  (if (no graph) nil
      (= node (car (car graph))) (cdr (car graph))
      (adjacent node (cdr graph))))

(def enqueue (xs ys)
  (if xs (cons (car xs) (enqueue (cdr xs) ys)) ys))

(def explore (graph start (o pending (list start)) (o past nil))
  (if (no pending) nil
      (contains-value (car pending) past) (explore graph start (cdr pending) past)
      (cons (car pending)
            (explore graph start (enqueue (cdr pending) (adjacent (car pending) graph))
                     (cons (car pending) past)))))
```

## What is the oldest unfinished request now?

Each row contains a status and a request name. Retain the same list and
change status through an alias between calls.

```rbel code
(def waiting (row) (id (car row) 'open))
(def next-name (rows) (cadr (find waiting rows)))
(def pending-name (rows) (cadr (first (filter rows waiting))))
(def oldest (rows)
  (if (no rows) nil
      (id (car (car rows)) 'open) (cadr (car rows))
      (oldest (cdr rows))))

(def history (query)
  (let a (list 'open 'a)
    (let b (list 'open 'b)
      (let rows (list a b)
        (let initial (query rows)
          (xar a 'done)
          (let next (query rows)
            (xar b 'done)
            (let empty (query rows)
              (xar a 'open)
              (list initial next empty (query rows)))))))))
```
