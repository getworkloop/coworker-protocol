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
    (list (json/schema/types/array)
          (json/schema/items (json/schema/types/string)))))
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

HTTP uses the [same codec](../rbel-bootstrap/json_schema.rs) as
`json/encode` and `json/decode`. The host checks `type`, `properties`,
`required` and `items`. It rejects unsupported rules before sending a
request. A schema distinguishes `nil` as an empty string, array, object,
false or null. Large integers and finite decimals stay exact.

For instance, decoding `9007199254740993` with an integer schema yields
the same RBel number whether it came from a file or an HTTP response.
