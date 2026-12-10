# Characters and code points

RBel supports characters from languages around the world. The initial `chars`
table includes Latin-1 characters, and RBel can also represent Unicode code
points beyond that table. Programs can construct a character from an integer
code point and retrieve its code point as an integer. This includes surrogate
code points, which can be retained even when unpaired. An RBel string is a
list of characters.

`rbel/char-from-codepoint` accepts an integer from 0 through 1,114,111
(U+10FFFF). It reports an error for negative, nonintegral, or out-of-range
values. `rbel/char-codepoint` takes a character and returns its exact integer
code point.

```rbel example
(rbel/integer/to-text
  (rbel/char-codepoint (rbel/char-from-codepoint (rbel/integer/from-text "128512"))))
=> "128512"

(rbel/integer/to-text (rbel/char-codepoint (rbel/char-from-codepoint (rbel/integer/from-text "65"))))
=> "65"
```

Surrogate code points from U+D800 through U+DFFF can also be retained and
inspected as RBel characters. They are not Unicode scalar values and cannot be
encoded as ordinary UTF-8. A text output or host boundary that requires UTF-8
can therefore report an error; constructing one does not replace or discard it.

```rbel example
(let chars (list (rbel/char-from-codepoint (rbel/integer/from-text "55296"))
                 (rbel/char-from-codepoint (rbel/integer/from-text "57343")))
  (list (type (car chars)) (rbel/integer/to-text (rbel/char-codepoint (cadr chars)))))
=> (char "57343")
```

With the standard `chars` table, two-argument `get` and `gets` can obtain stable,
mutable entries for Unicode scalars on demand. The entries are cached separately;
traversing `chars` or using an optional comparison function sees only its
physical entries. Character ordering and `charn` continue to follow Bel's
physical table, not Unicode code-point order. Use the code point operations
above when working beyond that table.
