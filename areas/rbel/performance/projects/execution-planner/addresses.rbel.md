# First ten active employees’ addresses

Each employee is a pair of an active flag and an address symbol. For this
experiment each row has a valid address and duplicates count. Invitation
lists and deduplication come later.

```rbel code
(namespace nil)
(def active? (row) (first row))
(def email (row) (first (rest row)))

(def roster (employees)
  (pipeline employees (filter active?) (map email) (take 10)))

(def eligible (people) (filter people active?))
(def addresses (people) (map (eligible people) email))
(def shortlist (people) (take (addresses people) 10))

(def collect (rows remaining)
  (if (= remaining 0) nil
      (no rows) nil
      (active? (first rows))
        (cons (email (first rows))
              (collect (rest rows) (- remaining 1)))
      (collect (rest rows) remaining)))

(def walk (staff) (collect staff 10))
```
