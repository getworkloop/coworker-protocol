# Practical numbers for RBel interchange

## Purpose

Let RBel exchange ordinary large numbers with other systems without losing
their value or constructing impractically large unary lists. The first use is
an exact integer passing through the JSON boundary used by the Codex adapter.

## Current state

Bel represents numbers using signed rationals whose components are unary
lists. That makes a value such as `9007199254740993` impractical to materialize
as an ordinary Bel number. The JSON bridge currently retains the spelling of
some numbers rather than expanding them.

The accompanying [language experiment](prototype/language-experiment.txt) and
[JSON boundary snapshot](prototype/json-boundary-experiment.txt) preserve a
local experiment. They are reference material, not an activated implementation:
the JSON snapshot also depends on unmerged library and boundary work. An
earlier version round-tripped a large integer and passed 31 boundary examples;
after integrating number recognition into startup, the full check became much
slower and native fast-path checks failed. The cause has not been established.
The current experiment does not implement arithmetic or ordinary printing for
described numbers. It is not ready for production use.

## End state

RBel can receive and emit a large integer such as `9007199254740993` without
rounding or unary expansion. `number` recognizes the value, and the language
and its host boundaries have a clear, consistent account of how it behaves.
The JSON boundary can emit it as a JSON number with the same numeric value.

The first deliverable makes this behavior reliable for real integrations.
Preserving the exact input spelling, such as whether a value used an exponent,
is not required. General arithmetic and printing for the new representation
are follow-on work unless needed for a safe and coherent first deliverable;
unsupported operations must not silently return incorrect results.

## Constraints

- Treat number recognition as an RBel language capability, with `number` as the
  familiar entry point. Preserve established behavior for ordinary Bel numbers.
- Capture exact digits before any potentially lossy floating-point conversion.
  Support negative as well as positive large integers.
- Keep JSON transport details at the boundary. A JSON number is not a separate
  BigInt wire type; downstream consumers may impose their own precision limits.
- Do not imply integer support also solves fractional or exponent-form JSON
  numbers. Make supported conversions and limitations explicit.
- Respect existing Bel representation and observable behavior; identify and
  resolve compatibility implications of any extended representation.
- Keep the JSON boundary and Codex adapter work independently usable while this
  project proceeds. Follow the [RBel intent](../../areas/rbel/INTENT.md).

## Judgment guidance

Use the prototype to learn, not as a required implementation. A descriptor
was proposed to carry an exact integer without unary expansion; the production
representation and boundary API should be chosen by the implementer. Consider
the interaction of the public predicate, equality, printing, arithmetic,
reader, evaluator optimizations, startup images, and host conversions. Avoid
claiming a value is a fully supported number if ordinary operations silently
produce incorrect results.

## Verification

- Read and write large positive and negative integers exactly through the JSON
  boundary, including `9007199254740993`, with no floating-point rounding.
- Check number recognition and ordinary Bel number behavior, including invalid
  descriptors and unsupported operations.
- Run the relevant RBel examples, native evaluator and optimized-path tests,
  and compare fallback behavior where the number predicate affects it. Explain
  and resolve any performance or compatibility regressions before release.
- Exercise a real Codex exchange containing a large integer when the shared JSON
  boundary is available; keep that integration test with its boundary work.

## Activation

This intent is ready for a coworker to productionize. The prototype is an
unverified starting point, not a dependency or finished implementation.
