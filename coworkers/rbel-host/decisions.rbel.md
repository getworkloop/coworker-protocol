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
  (json/schema/properties
    (json/schema/property "type" (json/schema/types/string))
    (json/schema/property "instructions" (json/schema/types/string))
    (json/schema/property "criteria" (json/schema/types/object)
      (json/schema/properties
        (json/schema/property "yes" (json/schema/types/string))
        (json/schema/property "no" (json/schema/types/string))))))

(set delivery-schema
  (list (json/schema/types/object)
    (json/schema/properties
      (json/schema/property "model" (json/schema/types/string))
      (json/schema/property "state" (json/schema/types/object)
        (json/schema/properties
          (json/schema/property "text" (json/schema/types/string))))
      (json/schema/property "questions" (json/schema/types/object)
        (json/schema/properties
          (json/schema/property "ready" (json/schema/types/object) ready-properties))))))

(set decision-schema
  (list (json/schema/types/object)
    (json/schema/properties
      (json/schema/property "answers" (json/schema/types/object)
        (json/schema/properties
          (json/schema/property "ready" (json/schema/types/object)
            (json/schema/properties
              (json/schema/property "choice" (json/schema/types/string)))))))))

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
      (list (json/schema/types/object)
        (json/schema/properties
          (json/schema/property "model" (json/schema/types/string))
          (json/schema/property "input" (json/schema/types/string)))))
    (list 'response-schema
      (list (json/schema/types/object)
        (json/schema/properties
          (json/schema/property "output" (json/schema/types/array)))))))
```

## Try both examples offline

From the repository root, run the [host tests](src/main.rs). A fake provider
checks each endpoint and body, then returns sample replies. The host accepts
`yes` or `no` for the delivery question and counts output items for OpenResponses.

```sh
cargo test --locked --manifest-path coworkers/rbel-host/Cargo.toml --bin rbel-host
```
