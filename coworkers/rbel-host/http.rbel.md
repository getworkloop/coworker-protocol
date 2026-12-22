# HTTP requests in RBel

The host sends a request and returns a record with `status`, `headers`
and `body`. The host chooses which destinations to allow and supplies
credentials. A connection failure raises an error. An HTTP error such as
429 still has a status, headers and a body the caller can inspect.

## Read a resource

For plain text, call `(http/get url)`. For JSON, pass a response schema.
For example, a service that returns a list of names can use this call.

```rbel code
(namespace http)
(define-function get (url . options)
  (rbel/capability "http"
    (append (record/create 'method "GET" 'url url) options)))
(export get)
```

```text
(http/get url
  (list 'response-schema
    (list (std/json/schema/types/array)
          (std/json/schema/items (std/json/schema/types/string)))))
```

## Send a body

A POST can have a request schema, a response schema, both or neither.
The [delivery example](decisions.rbel.md) passes both. With no request
schema, the host sends the text unchanged. Either call can include
`(list 'headers '(("Accept" "text/plain")))`.

```rbel code
(define-function post (url body . options)
  (rbel/capability "http"
    (append (record/create 'method "POST" 'url url 'body body) options)))
(export post)
```

The [Rust host](src/http.rs) decodes JSON only on a successful response
with a response schema. Otherwise the body stays text. Its OpenRouter
example permits only the two configured POST endpoints. The offline tests
supply a host that also accepts GET.

## Which schemas work here?

This example supports `type`, `properties`, `required` and `items` for
strings, booleans, null, integers, objects and arrays. Supply a type for
each value you send. For example, the host encodes `nil` as `""`, `[]`,
`{}`, `false` or `null` according to the field's type. Unsupported rules
raise an error before the host sends the request.

Request integers must fit in a signed 64-bit value. Typed response integers
use the host's small integer range (−65,535 to 65,535). In fields without
a schema, the host returns numbers outside that range and fractions as
text. For other formats, omit the schema to keep the original body.
