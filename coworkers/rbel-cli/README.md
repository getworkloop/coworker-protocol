# RBel CLI

This is the permanent home for the RBel command-line implementation. The repository entry point is [`coworkers/bin/rbel`](../bin/rbel). See [INTENT.md](INTENT.md) for the CLI’s responsibilities and the [RBel language draft](../../areas/rbel/rbel.rbel.md) for language behavior.

The [RBel Hello World project](../../archive/rbel-hello-world/README.md) defines the first milestone.

## Bootstrap reader probe

From the repository development shell, pass one Bel form to the launcher.

```sh
./coworkers/bin/rbel --read '(join \a nil)'
```

The probe prints the parsed form as `(join \a nil)`. It reads symbols, characters, lists, dotted pairs, quotation, and strings (represented as lists of characters). The probe reads forms without evaluating them.

## Bel evaluator probe

```sh
./coworkers/bin/rbel --eval t nil '\a'
```

The launcher loads the checked-in `bel` function once and passes each parsed expression to it. The checked-in evaluator handles literals, quotation, and calls to the initially loaded `no` and `atom` definitions. The checked-in call path handles global lookup and argument binding. The bootstrap supplies a small set of host bridges for primitives, error reporting, quotation, and short-circuit conjunction. Use `--read` to inspect forms without evaluating them.

`./coworkers/bin/rbel --eval '(no nil)' "(atom '(a))"` prints `t` and `nil` on separate lines.

## Check a document

```sh
./coworkers/bin/rbel check projects/cwp-launch/examples/document-edit/trace.rbel.md
```

The bootstrap checker reads unnamed `rbel code` and `rbel example` blocks in document order and shares the Bel environment across them. Each example compares one expression with an expected Bel value using `=>` or `~=>`. A mismatch reports the file, block line, expected value, and actual value, and exits nonzero.

The [RBel CLI policy](../../memos/policies/rbel-cli.md#check-output) defines the report format and shows an example.

Use `rbel --eval-with <file> <expression> ...` to load a document’s code blocks and evaluate expressions in that environment. The document-edit walkthrough uses this command to obtain the scope verdict before dispatch.

## Run a document

Use `rbel <file>` to evaluate the document's code blocks in order in one Bel environment and print the results of its top-level expressions. Use `rbel check <file>` to run its examples as well.
