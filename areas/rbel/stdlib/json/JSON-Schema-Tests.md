# JSON Schema tests

The [JSON Schema Test Suite](https://github.com/json-schema-org/JSON-Schema-Test-Suite)
is checked out in `JSON-Schema-Test-Suite/`. Initialize it after cloning:

```sh
git submodule update --init areas/rbel/stdlib/json/JSON-Schema-Test-Suite
```

Validation cases are in `JSON-Schema-Test-Suite/validation/tests/`. Each case
contains a schema and instances with expected validity. Cases can include
`compatibility` markers; use the suite's validation README to select cases for
the JSON Schema dialect being implemented.

A runner still needs to load these cases and compare their expected results with
the RBel validator as it is built.
