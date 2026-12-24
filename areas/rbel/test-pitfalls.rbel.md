# RBel style guide checks

The [guide](style-guide.rbel.md#common-rbel-pitfalls) shares the lookup
with callers. The helper that adds a line stays private.

```rbel example=transcript-exports
(require "style-guide.rbel.md")
=> nil
(transcript/latest-transcript-line '(ready started))
=> ready
(safe latest-transcript-line)
=> nil
(safe transcript/add-transcript-line)
=> nil
(safe load)
=> nil
```

The newest line comes first. Adding a JSON tag would change which item
the caller sees first.

```rbel example=transcript-order
(do (define-function latest (lines) (first lines))
    (latest (prepend '(started) 'ready)))
=> ready
(prepend 'ready '(started))
=> ((started) . ready)
(latest (list 'array "ready"))
=> array
(latest (list "ready"))
=> "ready"
```

Choose the schema for the field before sending an empty value.

```rbel example=catalog-empty-values
(json/encode nil (record/create "type" "array" "items" (record/create "type" "string")))
=> "[]"
(json/encode nil (record/create "type" "object"))
=> "{}"
(json/encode nil (record/create "type" "boolean"))
=> "false"
(json/encode nil (record/create "type" "string"))
=> "\"\""
```
