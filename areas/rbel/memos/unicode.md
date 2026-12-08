# Unicode in RBel

RBel represents text as lists of characters. The current Rust runtime represents each character as a Unicode scalar value, and reads document source as UTF-8. A scalar value is not always a user-perceived character: an accented letter may contain a base letter and a combining mark.

## I/O and JSON

- `rbel/read-line` reads UTF-8 lines. Invalid UTF-8 in a complete line and EOF after a partial line are errors. See [stream primitives](../../../projects/bel-source-completion/streams.md) and [subprocess streams](../subprocess.rbel.md).
- `rbel/write-text` writes a complete UTF-8 string; `rbel/warn` writes UTF-8 to stderr. Bel's character-stream operations use the installed `chars` table. The predefined table includes Latin-1 and the characters in the bundled Bel guide; it is not evidence that every Unicode scalar is available through those operations.
- The JSON implementation tests Unicode escapes, including a surrogate pair, and round-trips the decoded character. The [Python-Wasm host test](../python-integration/test_embedding.py) round-trips a string containing an emoji.

Invalid UTF-8 handling depends on the path: line input rejects invalid UTF-8, while REPL output replaces invalid sequences when converting captured bytes to text. See the [stream implementation](../../../coworkers/rbel-bootstrap/streams.rs) and [JSON tests](../../../coworkers/rbel-bootstrap/json.rs).

## Limits

Grapheme-aware editing and Unicode normalization have not been verified. Support for UTF-16 and UTF-32 input or output has not been established here. Consult the stream documentation for the specific operation rather than assuming all text paths behave alike.
