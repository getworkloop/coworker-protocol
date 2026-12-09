# Unicode characters in RBel

## Purpose

Let RBel programs work with Unicode characters across their full scalar range. A JSON reader written in RBel needs to turn Unicode escapes into ordinary RBel characters and recognize unescaped control characters without depending on a limited character table.

## Current state

RBel text is a list of characters. The Rust runtime represents a character as a Unicode scalar value, but the global `chars` table is built from Latin-1 and characters in the bundled Bel guide. It is used for Bel character streams and does not provide a general Unicode scalar-to-character conversion.

The JSON work needs to decode `\uXXXX` escapes, including pairs representing characters outside the Basic Multilingual Plane. The existing host JSON implementation supports paired escapes, but a reader written in RBel needs a general character facility rather than a dependency on that implementation.

## End state

RBel code can convert between Unicode scalar values and characters across the full scalar range, and can identify JSON's unescaped control characters. The JSON reader can use these facilities to decode escaped strings, including supplementary characters, into ordinary RBel text.

The character and text behavior is available consistently in the execution environments RBel supports. Existing Bel character-stream behavior remains compatible.

## Constraints

- Preserve RBel and Bel character semantics and existing stream behavior. Do not require an eagerly allocated table containing every Unicode character.
- Keep JSON-specific parsing in the JSON library; provide generally useful character operations at the appropriate language or host boundary.
- Avoid introducing JavaScript or JSON-specific value types into ordinary RBel data.
- Unicode scalar values exclude the surrogate range. JSON's grammar permits escaped unpaired UTF-16 surrogates, while RBel characters are scalars. Resolve how those inputs are handled explicitly with Randall; do not silently replace or drop them.
- Follow the [RBel intent](../../areas/rbel/INTENT.md) and [style guide](../../areas/rbel/style-guide.rbel.md).

## Judgement guidance

Choose the smallest general interface that lets RBel code construct and inspect characters. Keep the choice of implementation open, including whether it uses host primitives. Do not expand the existing `chars` table solely to make a particular JSON example work.

## Verification

- Round-trip scalar values in ASCII, Latin-1, the Basic Multilingual Plane, and supplementary planes, including the highest Unicode scalar value.
- Verify invalid scalar values, including surrogates and values above the Unicode maximum, receive a defined response.
- Verify JSON string handling for ordinary Unicode text, simple escapes, BMP escapes, paired surrogate escapes, and rejection of unescaped U+0000–U+001F. Verify the agreed behavior for unpaired surrogates.
- Check existing character streams and representative RBel document, CLI, and REPL paths. Check native and Wasm environments where the facility is shared.

## References

- [RBel intent](../../areas/rbel/INTENT.md)
- [Unicode in RBel](../../areas/rbel/memos/unicode.md)
- [Current character table](../../coworkers/rbel-bootstrap/streams.rs)
- [Host JSON reader](../../coworkers/rbel-bootstrap/json.rs)
