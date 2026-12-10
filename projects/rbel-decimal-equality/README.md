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

The equality prototype has since been merged. Exact arithmetic, ordering,
printing, and live numeric components are covered by the arithmetic work in
`areas/rbel/exact-arithmetic.rbel.md`. JSON reader integration is separate.

To run the focused Rust tests after building the test executable with the RBel
bootstrap's `--test` option, run it with the filter
`experimental_decimal_public_equality`. The `decimal_equality` filter runs
the normalization and exponent arithmetic tests.
