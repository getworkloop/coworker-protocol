# Compact decimal prototype

This is an isolated experiment in reading exact JSON decimals without expanding
their numerator or denominator into unary lists. A decimal is stored as a signed
coefficient string, the number of digits after the decimal point, and a signed
exponent string. Its value is `coefficient * 10^(exponent - fractional_digits)`.
The original spelling is kept for lossless text output.

Run from the repository root with an already-built RBel executable:

```sh
python3 projects/rbel-compact-decimal/check.py /path/to/rbel
```

On December 10, 2026, with `/private/tmp/rbel-candidate58`, the checked `1e-8`,
`1e-20`, and long fractional-mantissa cases each returned their exact components
and spelling in under 0.2 seconds, including process startup and loading both
documents. The original reader's corresponding cases each timed out after
three seconds in the [reproduction](../rbel-json-number-cases/README.md).
These are single-machine observations, not performance guarantees.

The `repro/compact-json-reader` adapter uses the snapshot scanner and returns
the number and unconsumed input in the same shape as the JSON reader's number
function. It is not wired into the JSON reader in PR #155. The value is an
experimental tagged list, **not an RBel number**: ordinary arithmetic,
the public numeric equality operator, comparison, and printing do not work on it. Exponents remain
text and are not bounded; downstream arithmetic must handle them without
expansion or impose an explicit limit. Large input lengths and hostile input
have not been benchmarked. The prototype proves exact read and recovery only;
it does not yet establish a production number representation.

`repro/decimal-equal` is a separate equality experiment: it compares decimal
values by stripping insignificant zeros and adjusting the exponent, and it can
also compare against existing integer values. It treats signed zeros as equal.
It signals an error for nonzero exponents whose significant magnitude needs
more than two decimal digits, and for existing non-integer RBel numbers. The
bound avoids constructing large unary exponent values; it is a limitation of
this experiment, not a proposed numeric equality contract. This helper does
not change public `=` or make the tagged values into numbers.
