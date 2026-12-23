# Integer record schemas

A coworker can use one integer record declaration to check action inputs and
describe them to a model. The validator and the JSON Schema projection
read the same declaration.

## Declare fields

Each field names its type and minimum. The `required` marker means the caller
must supply the field. Here, a roll needs at least one side and can take a
nonnegative seed.

```bel
'((sides (integer) (required) (minimum 1))
  (seed  (integer)            (minimum 0)))
```

## Validate a call

The validator checks each supplied value against its field rules. It rejects
unknown or repeated keys, and accepts an omitted optional field.

```rbel code=validate-integer-record
(namespace json-schema)
(def integer-record-valid (fields input)
  (and (list? input)
       (all? input
             (fn (entry)
               (and (list? entry) (= 2 (length entry))
                    (get (first entry) fields))))
       (not (duplicates (map input first)))
       (all? fields
             (fn ((name . rules))
               (let entry (get name input)
                 (if entry
                     (let value (second entry)
                       (and (get 'integer rules) (integer? value) (<= (record/get rules 'minimum) value)))
                     (not (get 'required rules))))))))
(export integer-record-valid)
```

A d6 request can omit its seed. Zero sides fails the minimum.

```rbel example=validate-integer-record
(json-schema/integer-record-valid
  '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0)))
  '((sides 6)))
=> t

(json-schema/integer-record-valid
  '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0)))
  '((sides 0)))
=> nil
```

## Check a result against its request

An output declaration can pair the field rules with a Bel function. The
validator checks the result record first, then passes the original input
and the result to that function. Only the field rules describe the JSON
Schema shape.

```rbel code=validate-integer-record-output
(def integer-record-output-valid (output input result)
  (and (json-schema/integer-record-valid (record/get output 'fields) result)
       ((record/get output 'check) input result)))
(export integer-record-output-valid)
```

A result can have the right shape and still exceed the request’s limit.

```rbel example=validate-integer-record-output
(json-schema/integer-record-output-valid
  (list '(fields ((value (integer) (required) (minimum 1))))
        (list 'check (fn (input result)
                       (<= (record/get result 'value) (record/get input 'limit)))))
  '((limit 6)) '((value 7)))
=> nil
```

## Read arguments from a model

The host checks the JSON object, required fields and integer types while
it reads the provider message. The provider also needs each minimum and
a closed set of field names. The host codec supports a smaller set of
schema keywords, so only the provider declaration includes those rules.

```rbel code=integer-record-schema
(define-function integer-record-schema (fields (optional for-decoding))
  (let properties
       (map fields (function ((name . rules))
         (unless (get 'integer rules) (error 'unsupported-schema-field))
         (list (symbol-to-text name)
           (if for-decoding '(("type" "integer"))
               (record/create "type" "integer" "minimum" (record/get rules 'minimum))))))
    (let schema (record/create "type" "object" "properties" properties
                  "required" (map (filter fields (function (field) (get 'required (rest field))))
                                  (function (field) (symbol-to-text (first field)))))
      (if for-decoding schema (record/with schema "additionalProperties" nil)))))
(export integer-record-schema)
```

```rbel example=integer-record-schema
(record/get (json-schema/integer-record-schema
  '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0))))
  "required")
=> ("sides")
```

Use the declaration’s symbols and order for the action input. Reject
unknown names before dropping any fields. Two deliveries with different
JSON key order then identify the same request.

```rbel code=integer-record-input
(define-function integer-record-input (fields arguments)
  (let input nil
    (each field fields
      (let entry (get (symbol-to-text (first field)) arguments)
        (when entry (bel/push (list (first field) (second entry)) input))))
    (unless (= (length input) (length arguments)) (error 'unknown-tool-argument))
    (reverse input)))
(export integer-record-input)
```

```rbel example=integer-record-input
(let fields '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0)))
  (json-schema/integer-record-input fields
    (json/decode "{\"seed\":7,\"sides\":20}" (json-schema/integer-record-schema fields t))))
=> ((sides 20) (seed 7))
```
