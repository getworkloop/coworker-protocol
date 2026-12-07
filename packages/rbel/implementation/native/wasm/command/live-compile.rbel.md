# Choosing an operation for live code

The live compiler recognizes a small set of operations that can use a direct Wasm path. The expression shape and arity determine whether that path is available.

```rbel code
; Each hex digit describes one Wasm operation. The code takes the current
; form as its argument. Captured values, names and quoted pairs stay live.
(def dc-live-op (x root)
  (if (mx-pair x)
    (let op (car x)
      (let args (cdr x)
        (if (sc-member op '(quote lit)) \1
            (id op 'if) (if root (if (sc-two args) \a (sc-three args) \b nil) nil)
            (sc-member op '(where dyn after ccc thread bquote)) nil
            (if (sc-one args) (sc-member op '(car cdr type)) nil)
              (if (id op 'car) \2 (id op 'cdr) \3 \4)
            (if (id op 'id) (sc-two args) nil) \5
            (if (id op 'join) (if root (sc-two args) nil) nil) \6
            (id (type op) 'symbol)
              (if (id args nil) (if root \7 \c) (sc-one args) (if root \8 \d) (sc-two args) (if root \9 \e) nil)
            nil))) \1))
(def dc-live-node (x root path fuel)
  (if fuel
    (let op (dc-live-op x root)
      (if op
        (let start (sc-l4 "(call $lb" (sc-l2 op nil) " " path)
          (if (sc-member op "17c") (join (join op nil) (sc-l2 start ")"))
            (let left (dc-live-node (sc-second x) nil (sc-l3 "(call $live-first " path ")") (cdr fuel))
              (if left
                (if (sc-member op "569e")
                  (let right (dc-live-node (sc-third x) nil (sc-l3 "(call $live-second " path ")") (cdr fuel))
                    (if right (join (join op (n-append (car left) (car right)))
                               (sc-l4 start (cdr left) (cdr right) ")")) nil))
                  (join (join op (car left)) (sc-l3 start (cdr left) ")"))) nil)))) nil)) nil))
(def dc-live-short (xs fuel)
  (if xs (if fuel (dc-live-short (cdr xs) (cdr fuel)) nil) t))
(def dc-live-save (plan plans)
  (if plan (if (dc-live-short (car plan) "1234567")
    (let key (sym (car plan))
      (if (mx-assoc key plans) plans (join (join key (cdr plan)) plans))) plans) plans))
(def dc-live-scan-list (xs plans)
  (if (mx-pair xs) (dc-live-scan-list (cdr xs) (dc-live-scan (car xs) plans)) plans))
(def dc-live-scan (x plans)
  (if (mx-pair x)
    (let op (car x)
      (if (sc-member op '(quote lit bquote)) plans
          (id (type op) 'char) plans
          (sc-member op '(def mac))
            (if (if (mx-pair (cdr x)) (mx-pair (cdr (cdr x))) nil)
              (dc-live-scan-list (cdr (cdr (cdr x))) plans) plans)
          (sc-member op '(fn macro)) (if (mx-pair (cdr x)) (dc-live-scan-list (cdr (cdr x)) plans) plans)
          (dc-live-scan-list (cdr x)
            (dc-live-save (dc-live-node x t "(local.get 1)" "1234567")
              (if (mx-pair op) (dc-live-scan op plans) plans))))) plans))
(def dc-live-bodies (rows plans)
  (if rows (dc-live-bodies (cdr rows) (dc-live-scan (car (car rows)) plans)) plans))
(def dc-live-choices (plans)
  (if plans
    (let row (car plans)
      (sc-l6 "(if (i32.eq (local.get 0)(i32.const 0x" (nom (car row))
        ")) (then (global.set $live-aot-calls (i32.add (global.get $live-aot-calls)(i32.const 1)))(return "
        (cdr row) ")))" (dc-live-choices (cdr plans)))) nil))
(def dc-live-runtime (rows)
  (sc-l3 (dc-live-kernel)
    "(func $live-aot (param i32 i32)(result i32)"
    (sc-l2 (dc-live-choices (dc-live-bodies rows nil)) "(i32.const -2))")))

```

This example uses the assembled compiler, including the other command
components.

```rbel example
(dc-live-op '(car x) t)
=>
\2
```
