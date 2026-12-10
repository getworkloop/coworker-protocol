# Unicode in RBel

RBel represents text as lists of characters and supports characters from languages around the world. The initial `chars` table includes Latin-1 characters; RBel can also represent Unicode code points beyond that table. Characters can represent Unicode scalar values and unpaired surrogate code points; document source is read as UTF-8. A scalar value is not always a user-perceived character: an accented letter may contain a base letter and a combining mark.

## Characters and code points

`rbel/char-from-codepoint` constructs a character from an integer between 0 and 1,114,111 (U+10FFFF). Negative, nonintegral, and out-of-range values are errors. `rbel/char-codepoint` returns a character's code point as an integer.

```rbel
(rbel/integer/to-text
  (rbel/char-codepoint (rbel/char-from-codepoint (rbel/integer/from-text "128512"))))
=> "128512"
```

Surrogate code points U+D800 through U+DFFF can also be retained and inspected as RBel characters, including in strings. They are not Unicode scalar values and cannot be encoded as ordinary UTF-8, so a text output or host boundary requiring UTF-8 can report an error.

With the standard `chars` table, two-argument `get` and `gets` can obtain stable, mutable entries for Unicode scalars on demand. The entries are cached separately; traversing `chars` or using an optional comparison function sees only its physical entries. Character ordering and `charn` follow Bel's physical table, not Unicode code-point order. Use the code point operations above when working beyond that table.

## I/O and JSON

- `rbel/read-line` reads UTF-8 lines. Invalid UTF-8 in a complete line and EOF after a partial line are errors. See [stream primitives](../../../projects/bel-source-completion/streams.md) and [subprocess streams](../subprocess.rbel.md).
- `rbel/write-text` writes a complete UTF-8 string; `rbel/warn` writes UTF-8 to stderr. Bel character streams use `chars`, a table of character-to-bit mappings. With the default table and lookup functions, RBel creates UTF-8 mappings on demand for Unicode scalars not already in the table. These entries are cached separately and do not appear when traversing `chars`. If a program replaces or edits the table, its explicit mappings and ordinary Bel lookup behavior take precedence.
- The JSON implementation tests Unicode escapes, including a surrogate pair, and round-trips the decoded character. The [Python-Wasm host test](../python-integration/test_embedding.py) round-trips a string containing an emoji.

Invalid UTF-8 handling depends on the path: line input rejects invalid UTF-8, while REPL output replaces invalid sequences when converting captured bytes to text. See the [stream implementation](../../../coworkers/rbel-bootstrap/streams.rs) and [JSON tests](../../../coworkers/rbel-bootstrap/json.rs).

## Limits

Grapheme-aware editing and Unicode normalization have not been verified. Support for UTF-16 and UTF-32 input or output has not been established here. Consult the stream documentation for the specific operation rather than assuming all text paths behave alike.
