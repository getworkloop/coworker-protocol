# Characters and code points

RBel programs can construct and inspect characters by Unicode code point. These
operations accept and return hexadecimal text, avoiding a large unary integer
for characters outside the Basic Multilingual Plane. They operate on RBel
characters; a string is a list of those characters.

`rbel/char-from-codepoint` accepts one to six hexadecimal digits, in either
case, without a prefix. It returns the character for a code point from `0`
through `10FFFF` and reports an error for malformed or out-of-range input.
`rbel/char-codepoint` takes a character and returns uppercase hexadecimal text
without leading zeros.

```rbel example
(rbel/char-codepoint (rbel/char-from-codepoint "1f600"))
=> "1F600"

(rbel/char-codepoint (rbel/char-from-codepoint "000041"))
=> "41"
```

Surrogate code points from `D800` through `DFFF` can also be retained and
inspected as RBel characters. They are not Unicode scalar values and cannot be
encoded as ordinary UTF-8. A text output or host boundary that requires UTF-8
can therefore report an error; constructing one does not replace or discard it.

```rbel example
(let chars (list (rbel/char-from-codepoint "D800")
                 (rbel/char-from-codepoint "DFFF"))
  (list (type (car chars)) (rbel/char-codepoint (cadr chars))))
=> (char "DFFF")
```

With the standard `chars` table, two-argument `get` and `gets` can obtain stable,
mutable entries for Unicode scalars on demand. The entries are cached separately;
traversing `chars` or using an optional comparison function sees only its
physical entries. Character ordering and `charn` continue to follow Bel's
physical table, not Unicode code-point order. Use the code point operations
above when working beyond that table.
