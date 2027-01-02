# Track usage in a conversation

The room owns the conversation ID and the requesting member. An Assistant
turn can set a target here or read the current totals. Neither action
can name another conversation. The meter records work even when nobody
has created a budget.

## Store the target and the actual readings

Keep one ordinary Budget entity per conversation. The owner publishes
both definitions on the first create or when a meter is enabled. The
worker cannot register types or supply usage. Private usage rows are
append-only. Each belongs to the conversation where the action ran.

```rbel code
(namespace budget)
(require "~cwr")
(require "~@/directory.rbel.md")

(set unit "rbel_wasm_dispatch")
(set schema
  '((types
     ((budget
       ((publisher teamworkloop)
        (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc61)
              (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc61@01a2d419-4216-77c0-8b9e-bb290011dc62)))
        (fields ((scope integer) (amount integer) (unit text) (creator text)))
        (policy ((read readers)))))
      (usage
       ((publisher teamworkloop)
        (pin ((type_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc63)
              (definition_ref cwp://01a2d419-4216-77c0-8b9e-bb290011dc63@01a2d419-4216-77c0-8b9e-bb290011dc64)))
        (fields ((scope integer) (amount integer) (unit text) (action text) (operation integer)))
        (policy ((read readers)))))))
    (relationships nil)))

(define-function ensure (writer)
  (let graph (second (cwr/resolve--session writer))
    (unless (get 'budget (first (cwr/entity-plan (cwr/get--graph-state graph))))
      (cwr/define--entities writer schema '(budget-setup)))))
(export ensure)

; The caller commits this row together with the operation's first
; terminal reading. A retry of the same reading commits neither row.
(define-function usage-row (graph owner scope action operation amount)
  (list (cwr/create--ref graph 'usage (+ 1 (first (cwr/get--graph-state graph))))
        (record/create 'scope scope 'amount amount 'unit unit 'action action 'operation operation)
        (list owner)))
(export usage-row)
```

## Report a subtree without exposing its contents

A branch has one immutable path. Count each measurement once in its
own conversation and once in each ancestor. Read the measurements
directly so setting a target never resets usage. No title, job ID,
individual reading or sibling balance crosses the action boundary.

```rbel code
(define-function totals (graph directory scope target)
  (with (rows (second (cwr/get--graph-state graph)) used 0)
    (while rows
      (let (ref version readers data . pin) (bel/pop rows)
        (when (and pin (pair? ref) (identical? (second ref) 'usage)
                   (= unit (record/get data 'unit))
                   (contains? (room-store/ancestry directory (record/get data 'scope)) scope))
          (set used (+ used (record/get data 'amount))))))
    (list 200 (append (record/create "unit" unit "used" used)
                (when target
                  (let amount (record/get target 'amount)
                    (record/create "amount" amount "remaining" (- amount used))))))))

(set create-address "@assistant--create--budget" read-address "@assistant--read--budget")
(define-function action? (address)
  (or (= address create-address) (= address read-address)))
(export action?)

(define-function offers ()
  (let output '(("unit" "string") ("used" "integer") ("amount" "integer") ("remaining" "integer"))
    (list
      (record/create "address" create-address
        "description" "On explicit request, set this conversation's one RBel step target. Usage includes descendants and may exceed the target."
        "input" '(("amount" (("type" "integer") ("minimum" 0) ("required" t))))
        "output" output "progress" 'null)
      (record/create "address" read-address
        "description" "Read measured RBel steps here and in descendants. Amount and remaining appear only when this conversation has a target."
        "input" 'empty-list "output" output "progress" 'null))))
(export offers)

(define-function invoke (writer directory scope caller address fields)
  (with ((owner graph) (cwr/resolve--session writer)
         ref (cwr/create--ref graph 'budget scope)
         row (cwr/find--record graph ref (first (cwr/get--graph-state graph)))
         target (when (drop row 4) (first (drop row 3)))
         amount (record/get fields 'amount))
    (if (= address read-address)
        (if fields (error 'invalid-input) (totals graph directory scope target))
        (not (and (= address create-address) (= (length fields) 1)
                  (integer? amount) (>= amount 0) (<= amount 9007199254740991)))
        (error 'invalid-input)
        (and target (not (= amount (record/get target 'amount))))
        '(409 "budget-already-exists")
        (do
          (unless target
            (ensure writer)
            (set target (record/create 'scope scope 'unit unit 'amount amount
                                      'creator (symbol-to-text caller)))
            (cwr/commit--entities graph (list (list ref target (list owner)))))
          (totals graph directory scope target)))))
(export invoke)
```
