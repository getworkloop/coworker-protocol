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

The [HTTP host](http.rbel.md) uses the request schema to encode the
delivery question and the response schema to read the choice.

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

(set decision-schema
  (list (std/json/schema/types/object)
    (std/json/schema/properties
      (std/json/schema/property "answers" (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "ready" (std/json/schema/types/object)
            (std/json/schema/properties
              (std/json/schema/property "choice" (std/json/schema/types/string)))))))))

(define-function decide-delivery ()
  (http/post "https://openrouter.ai/api/alpha/decisions" delivery-request
    (list 'request-schema delivery-schema)
    (list 'response-schema decision-schema)))
```

## Ask for a short reply

The Responses example sends a model and an instruction. The host reads
the output as a list so the caller can count the items.

```rbel code
(define-function ask-for-ok ()
  (http/post "https://openrouter.ai/api/v1/responses"
    '(("model" "openai/gpt-6-luna") ("input" "Reply with exactly OK."))
    (list 'request-schema
      (list (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "model" (std/json/schema/types/string))
          (std/json/schema/property "input" (std/json/schema/types/string)))))
    (list 'response-schema
      (list (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "output" (std/json/schema/types/array)))))))
```

## Try both examples offline

From the repository root, run the [host tests](src/main.rs). A fake provider
checks each endpoint and body, then returns sample replies. The host accepts
`yes` or `no` for the delivery question and counts output items for OpenResponses.

```sh
cargo test --locked --manifest-path coworkers/rbel-host/Cargo.toml --bin rbel-host
```
