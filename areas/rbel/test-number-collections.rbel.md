# Compact integers in collections

Compare separately constructed values and check that callbacks visit every
element in order. The returned pair must still be the original pair.

```rbel example=compact-equality-is-used-in-callbacks-and-collections
(let v (rbel/integer/from-text "128512")
  (let w (rbel/integer/from-text "128512")
    (if
      (and
        (= v w)
        (bel/in v w)
        (bel/mem v (list w))
        (bel/id (bel/cadr (get v (list (list w 'found)))) 'found))
      'ok
      'bad)))
=> ok

(let v (rbel/integer/from-text "128512")
  (let events (list 'start)
    (let answer
      (bel/map
        (fn (x) (do (bel/xdr events (bel/join 'hit (bel/cdr events))) (= x v)))
        (list v 'other v))
      (if (and (= answer '(t nil t)) (= (bel/cdr events) '(hit hit hit))) 'ok 'bad))))
=> ok

(let v (rbel/integer/from-text "128512")
  (let f (fn (x) (bel/in x v)) (if (and (f v) (bel/no (f 'other))) 'ok 'bad)))
=> ok

(let v (rbel/integer/from-text "128512")
  (if (and (bel/in v v) (bel/no (bel/in v 'other)) (and (bel/in v v) t)) 'ok 'bad))
=> ok

(let v (rbel/integer/from-text "128512")
  (let w (rbel/integer/from-text "128512")
    (let xs (list 'other w)
      (if
        (and
          (bel/id (bel/find (fn (x) (= x v)) xs) w)
          (= (bel/keep (fn (x) (= x v)) xs) (list v))
          (bel/some (fn (x) (= x v)) xs)
          (all? xs (fn (x) (bel/in x 'other v))))
        'ok
        'bad))))
=> ok

(let v 'other
  (let f (fn (x) (bel/in x v))
    (do
      (set v (rbel/integer/from-text "128512"))
      (if (and (f v) (bel/no (f 'other))) 'ok 'bad))))
=> ok
```

After 520 ordinary zeros the last callback must still compare the compact
integer correctly. Count every visit and verify the identity of the match.

```rbel example=compact-equality-survives-long-callback-sequences
(let chunk "0,0,0,0,0,0,0,0,"
  (repeat 6 (set chunk (append chunk chunk)))
  (bel/withs (ordinary (bel/cdr (deprecated/json/decode (append "[" chunk "0,0,0,0,0,0,0,0]")))
          value (rbel/integer/from-text "9007199254740993")
          values (append ordinary (list value))
          events (list 'start)
          results (bel/map (fn (x) (do (bel/xdr events (bel/join 'hit (bel/cdr events))) (= x value)))
                           values))
    (list (bel/id (bel/car (reverse results)) t)
          (bel/len (bel/cdr events))
          (bel/id (bel/find (fn (x) (= x value)) values) value))))
=> (t 521 t)
```
