# Unicode in RBel

RBel represents text as lists of characters. Characters can represent Unicode scalar values and unpaired surrogate code points; document source is read as UTF-8. A scalar value is not always a user-perceived character: an accented letter may contain a base letter and a combining mark.

See [characters and code points](../characters.rbel.md) for constructing and inspecting Unicode code points, including unpaired surrogates retained in RBel strings.

## I/O and JSON

- `rbel/read-line` reads UTF-8 lines. Invalid UTF-8 in a complete line and EOF after a partial line are errors. See [stream primitives](../../../projects/bel-source-completion/streams.md) and [subprocess streams](../subprocess.rbel.md).
- `rbel/write-text` writes a complete UTF-8 string; `rbel/warn` writes UTF-8 to stderr. Bel character streams use `chars`, a table of character-to-bit mappings. With the default table and lookup functions, RBel creates UTF-8 mappings on demand for Unicode scalars not already in the table. These entries are cached separately and do not appear when traversing `chars`. If a program replaces or edits the table, its explicit mappings and ordinary Bel lookup behavior take precedence.
- The JSON implementation tests Unicode escapes, including a surrogate pair, and round-trips the decoded character. The [Python-Wasm host test](../python-integration/test_embedding.py) round-trips a string containing an emoji.

Invalid UTF-8 handling depends on the path: line input rejects invalid UTF-8, while REPL output replaces invalid sequences when converting captured bytes to text. See the [stream implementation](../../../coworkers/rbel-bootstrap/streams.rs) and [JSON tests](../../../coworkers/rbel-bootstrap/json.rs).

## Limits

Grapheme-aware editing and Unicode normalization have not been verified. Support for UTF-16 and UTF-32 input or output has not been established here. Consult the stream documentation for the specific operation rather than assuming all text paths behave alike.
