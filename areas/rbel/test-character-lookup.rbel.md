# Unicode character lookup

A lookup through a nested function must return the same row on each call.

```rbel example=nested-aliased-character-lookup-reuses-row
(do
  (set character-get-alias get)
  (def character-nested-lookup (key table) (character-get-alias key table))
  (let c (rbel/char-from-codepoint (rbel/integer/from-text "128678"))
    (let first (character-nested-lookup c chars)
      (and (pair first) (id first (character-nested-lookup c chars))))))
=> t
```

Both direct and aliased calls can create a row on first use.

```rbel example=direct-and-aliased-character-table-lookup-materialize
(pair (get (rbel/char-from-codepoint (rbel/integer/from-text "128640")) chars))
=> t
```

Calling aliases of both the table and lookup function creates a fresh Unicode row.

```rbel example=aliased-character-table-lookup-materializes
(do
  (set character-table-alias chars character-get-alias get)
  (pair (character-get-alias
          (rbel/char-from-codepoint (rbel/integer/from-text "128641"))
          character-table-alias)))
=> t
```

Changing a row's key moves the lookup. Rebinding `some` disables the search,
while an unrelated dynamic binding leaves it working.

```rbel example=cached-row-key-mutation-and-dynamic-bindings-are-observed
(pair (dyn completely-unrelated-name 'value
        (get (rbel/char-from-codepoint (rbel/integer/from-text "128672")) chars)))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128673"))
  (let row (get c chars)
    (let replacement (rbel/char-from-codepoint (rbel/integer/from-text "128674"))
      (do (xar row replacement)
          (and (no (get c chars)) (id row (get replacement chars)))))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128675"))
  (dyn some (fn args nil) (get c chars)))
=> nil
```

Forward and reverse lookups share a row, even at the highest code point
and after editing the bits.

```rbel example=public-character-table-materializes-stable-rows
(let c (rbel/char-from-codepoint (rbel/integer/from-text "19968"))
  (let row (get c chars)
    (and row (id row (get c chars)) (id row (gets (bel/cdr row) chars)))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128512"))
  (let row (get c chars)
    (and row (id row (get c chars)) (id row (gets (bel/cdr row) chars)))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "1114111"))
  (let row (get c chars)
    (and row (id row (get c chars)) (id row (gets (bel/cdr row) chars)))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128513"))
  (let row (get c chars)
    (do (xdr row "11111111")
        (and (id row (get c chars)) (id row (gets "11111111" chars))))))
=> t
```

The last thread to finish determines the returned value. Have each return
nil and inspect the recorded rows once the threads finish.

```rbel example=concurrent-character-lookup-while-other-thread-is-runnable
(do
  (set character-test-gate nil)
  (thread (while (no character-test-gate) nil))
  (set character-test-result
       (get (rbel/char-from-codepoint (rbel/integer/from-text "128677")) chars))
  (set character-test-gate t)
  nil)
=> nil

(pair character-test-result)
=> t
```

Two concurrent lookups of distinct code points must each produce a row.

```rbel example=simultaneous-distinct-character-lookups-both-return-rows
(do
  (set char-done-a nil char-done-b nil)
  (thread (do (set char-result-a
                   (get (rbel/char-from-codepoint (rbel/integer/from-text "128679")) chars))
              (set char-done-a t)
              nil))
  (thread (do (set char-result-b
                   (get (rbel/char-from-codepoint (rbel/integer/from-text "128680")) chars))
              (set char-done-b t)
              nil))
  (while (or (no char-done-a) (no char-done-b)) nil)
  nil)
=> nil

(list (pair char-result-a) (pair char-result-b))
=> (t t)
```
