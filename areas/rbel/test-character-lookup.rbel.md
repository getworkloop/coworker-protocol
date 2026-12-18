# Unicode character lookup

A lookup through a nested function must return the same row on each call.

```rbel example=nested-aliased-character-lookup-reuses-row
(do
  (set character-get-alias get)
  (def character-nested-lookup (key table) (character-get-alias key table))
  (let c (rbel/char-from-codepoint (rbel/integer/from-text "128678"))
    (let first (character-nested-lookup c bel/chars)
      (and (bel/pair first) (bel/id first (character-nested-lookup c bel/chars))))))
=> t
```

Both direct and aliased calls can create a row on first use.

```rbel example=direct-and-aliased-character-table-lookup-materialize
(bel/pair (get (rbel/char-from-codepoint (rbel/integer/from-text "128640")) bel/chars))
=> t
```

Calling aliases of both the table and lookup function creates a fresh Unicode row.

```rbel example=aliased-character-table-lookup-materializes
(do
  (set character-table-alias bel/chars character-get-alias get)
  (bel/pair (character-get-alias
          (rbel/char-from-codepoint (rbel/integer/from-text "128641"))
          character-table-alias)))
=> t
```

Changing a row's key moves the lookup. Rebinding `some` disables the search,
while an unrelated dynamic binding leaves it working.

```rbel example=cached-row-key-mutation-and-dynamic-bindings-are-observed
(bel/pair (dyn completely-unrelated-name 'value
        (get (rbel/char-from-codepoint (rbel/integer/from-text "128672")) bel/chars)))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128673"))
  (let row (get c bel/chars)
    (let replacement (rbel/char-from-codepoint (rbel/integer/from-text "128674"))
      (do (bel/xar row replacement)
          (and (bel/no (get c bel/chars)) (bel/id row (get replacement bel/chars)))))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128675"))
  (dyn bel/some (fn args nil) (get c bel/chars)))
=> nil
```

Forward and reverse lookups share a row, even at the highest code point
and after editing the bits.

```rbel example=public-character-table-materializes-stable-rows
(let c (rbel/char-from-codepoint (rbel/integer/from-text "19968"))
  (let row (get c bel/chars)
    (and row (bel/id row (get c bel/chars)) (bel/id row (bel/gets (bel/cdr row) bel/chars)))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128512"))
  (let row (get c bel/chars)
    (and row (bel/id row (get c bel/chars)) (bel/id row (bel/gets (bel/cdr row) bel/chars)))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "1114111"))
  (let row (get c bel/chars)
    (and row (bel/id row (get c bel/chars)) (bel/id row (bel/gets (bel/cdr row) bel/chars)))))
=> t

(let c (rbel/char-from-codepoint (rbel/integer/from-text "128513"))
  (let row (get c bel/chars)
    (do (bel/xdr row "11111111")
        (and (bel/id row (get c bel/chars)) (bel/id row (bel/gets "11111111" bel/chars))))))
=> t
```

The last thread to finish determines the returned value. Have each return
nil and inspect the recorded rows once the threads finish.

```rbel example=concurrent-character-lookup-while-other-thread-is-runnable
(do
  (set character-test-gate nil)
  (thread (while (bel/no character-test-gate) nil))
  (set character-test-result
       (get (rbel/char-from-codepoint (rbel/integer/from-text "128677")) bel/chars))
  (set character-test-gate t)
  nil)
=> nil

(bel/pair character-test-result)
=> t
```

Two concurrent lookups of distinct code points must each produce a row.

```rbel example=simultaneous-distinct-character-lookups-both-return-rows
(do
  (set char-done-a nil char-done-b nil)
  (thread (do (set char-result-a
                   (get (rbel/char-from-codepoint (rbel/integer/from-text "128679")) bel/chars))
              (set char-done-a t)
              nil))
  (thread (do (set char-result-b
                   (get (rbel/char-from-codepoint (rbel/integer/from-text "128680")) bel/chars))
              (set char-done-b t)
              nil))
  (while (or (bel/no char-done-a) (bel/no char-done-b)) nil)
  nil)
=> nil

(list (bel/pair char-result-a) (bel/pair char-result-b))
=> (t t)
```
