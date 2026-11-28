# RBel CLI

This is the permanent home for the RBel command-line implementation. The repository entry point is [`coworkers/bin/rbel`](../bin/rbel). See [INTENT.md](INTENT.md) for the CLI’s responsibilities and the [RBel language draft](../../areas/rbel/rbel.md) for language behavior.

The [RBel Hello World project](../../projects/rbel-hello-world/README.md) defines the first milestone.

## Bootstrap reader probe

From the repository development shell, pass one Bel form to the launcher.

```sh
./coworkers/bin/rbel --read '(join \a nil)'
```

The probe prints the parsed form as `(join \a nil)`. It reads symbols, characters, lists, dotted pairs, quotation, and strings (represented as lists of characters). The probe reads forms without evaluating them.
