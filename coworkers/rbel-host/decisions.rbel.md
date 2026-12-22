# Is the package ready for delivery?

The [Rust host](src/main.rs) asks OpenRouter for a yes or no answer.
The question and its criteria travel together in the request.

```rbel code
(namespace nil)
(set delivery-request
  '(("model" "typesafe/jev-1.14-20261014")
    ("state" (("text" "The package is ready for delivery.")))
    ("questions"
      (("ready"
        (("type" "choice")
         ("instructions" "Is the package ready for delivery?")
         ("criteria" (("yes" "The package is ready.")
                      ("no" "The package is not ready.")))))))))
```

The host loads the [Decisions adapter](../../areas/cwr/adapters/openrouter-decisions.rbel.md)
before this document. The schema identifies which fields are objects
and which are text. The HTTP host encodes the body when it sends the request.

```rbel code
(set ready-properties
  (std/json/schema/properties
    (std/json/schema/property "type" (std/json/schema/types/string))
    (std/json/schema/property "instructions" (std/json/schema/types/string))
    (std/json/schema/property "criteria" (std/json/schema/types/object)
      (std/json/schema/properties
        (std/json/schema/property "yes" (std/json/schema/types/string))
        (std/json/schema/property "no" (std/json/schema/types/string))))))

(set delivery-schema
  (list (std/json/schema/types/object)
    (std/json/schema/properties
      (std/json/schema/property "model" (std/json/schema/types/string))
      (std/json/schema/property "state" (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "text" (std/json/schema/types/string))))
      (std/json/schema/property "questions" (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "ready" (std/json/schema/types/object) ready-properties))))))

(define-function decide-delivery ()
  (cwr/adapters/openrouter/request--decisions
    "https://openrouter.ai/api/alpha/decisions"
    (std/json/writer/value delivery-request delivery-schema)))
```

## Try both examples offline

From the repository root, run the [host tests](src/main.rs). A fake provider
checks each endpoint and body, then returns sample replies. The host accepts
`yes` or `no` for the delivery question and counts output items for OpenResponses.

```sh
cargo test --locked --manifest-path coworkers/rbel-host/Cargo.toml --bin rbel-host
```
