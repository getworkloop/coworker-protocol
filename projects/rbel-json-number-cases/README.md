# JSON number cases

These cases show where the in-progress RBel JSON reader runs slowly or meets
compact-integer limitations. They are a starting point for the numbers work,
not performance targets or conformance tests.

## Run

Build the RBel executable using the [bootstrap instructions](../../coworkers/rbel-bootstrap/README.md), then from the repository root:

```sh
python3 projects/rbel-json-number-cases/run.py /path/to/rbel
```

Each case runs in a fresh process with a timeout. Timings include process startup
and loading the fixture. A timeout means only that the case did not finish
within that time; it is not a claim that the input can never complete.

[reader.rbel.md](reader.rbel.md) snapshots the number scanner and conversion
from the in-progress JSON work, plus a small wrapper that reads one number.
This keeps the probes independent of that work. The fixture is not the normal
JSON API and does not include schema validation or JSON container handling.

## Observed results

On December 10, 2026, on Randall's Mac, with the locally built
`/private/tmp/rbel-candidate58` executable:

| Case | Observation |
| --- | --- |
| `1e-8`, `1e-20`, `0.1234567890123456789` | Each timed out after 3 seconds. |
| `1e1000` | Returned a 1001-digit integer in about 3.2 seconds. |
| `1e10000` | Timed out after 4 seconds. |
| `(+ (repro/json-number "1000") 1)` | The error handler returned `unsupported`. |
| `(= (repro/json-number "1000") 1000)` | The error handler returned `unsupported`. |
| `9007199254740993` and `9007199254740993.0` | Both returned `"9007199254740993"` in under 0.2 seconds. |

The `1000` cases exercise the compact representation, whose arithmetic and
equality limitations are documented in [Exact integers for interchange](../../areas/rbel/large-integers.rbel.md). Decoding happens outside the operation's error handler, which reports an operation error without distinguishing its exact type.

For negative exponents and fractional mantissas, the snapshot uses ordinary
rational arithmetic. For large positive exponents, it builds expanded digits in
the JSON reader, so that timing includes reader work and is not a measurement
of the number representation alone. Results will vary with runtime version and
machine; rerun the probes to compare changes.

## Isolating fractional work

With the same executable, `1e-3` completed in about 0.6 seconds and `1e-4`
exceeded 3 seconds when the result was discarded. Directly computing `1 / 100`
also exceeded 3 seconds, while dividing 1 by 10 twice completed in about 0.05
seconds. The exponent timings include startup and fixture loading; the direct
arithmetic timings include startup but did not load the fixture. They do not
isolate one function. They show that slow rational work is reproducible without
JSON and without printing the resulting number.

Ordinary Bel rationals hold numerator and denominator as unary lists, and
`buildnum` simplifies them using factorization. The JSON reader repeatedly
divides by 10 for a negative exponent. For `1e-8`, a conventional reduced
representation would need a denominator of 100,000,000 unary cells. A parser
optimization alone cannot eliminate that representation cost; practical exact
fractions need a compact representation or another way to avoid materializing
those cells. Any change must also account for arithmetic, comparison, and
printing, not just decoding.
