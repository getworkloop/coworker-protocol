# Experimental decimal equality

This draft extends the compact integer equality branch with an experimental
decimal representation. `rbel/decimal/from-text` accepts JSON number spelling;
`rbel/decimal/to-text` returns a fresh copy of that spelling. The runtime
recognizes the result as a number, and public `=` compares it with other
decimals, existing integers, and ordinary real rationals.

```rbel
(= (rbel/decimal/from-text "0.5") (/ 1 2))
; => t
(= (rbel/decimal/from-text "1e-8") (rbel/decimal/from-text "0.00000001"))
; => t
```

The comparison normalizes coefficient digits and a signed decimal exponent
without expanding the power of ten. Ordinary rationals are reduced and
converted only when their denominators have no prime factors other than two
and five; other fractions cannot equal a finite decimal. Zero signs compare
equally. Exponent arithmetic uses decimal strings rather than machine-sized
integers, so equivalent spellings with very large exponents can be compared.

This is not ready to merge. Decimal arithmetic, ordering, normal printing,
and JSON integration are not implemented. Unsupported arithmetic and printing
should signal rather than return an incorrect result. This branch updates the
reader/printer source guard after checking that compact candidates take the
public path and that whole-number fast paths validate their operands. Focused
tests cover decimal operations and the reader and accumulator paths. Further
review and performance checks are needed. Optimization-disabled validation of
the underlying integer equality branch also remains incomplete.

To run the focused Rust tests after building the test executable with the RBel
bootstrap's `--test` option, run it with the filter
`experimental_decimal_public_equality`. The `decimal_equality` filter runs
the normalization and exponent arithmetic tests.
