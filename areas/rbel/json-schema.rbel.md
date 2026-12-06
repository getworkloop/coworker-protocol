# Integer record schemas

A coworker can use one integer record declaration to check action inputs and
describe them to a model. Pass the same declaration to the validator and the
adapter property function.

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
(def json-schema/integer-record-valid (fields input)
  (and (proper input)
       (all (fn (entry)
              (and (proper entry) (= 2 (len entry))
                   (get (car entry) fields)))
            input)
       (no (dups (map car input)))
       (all (fn ((name . rules))
              (let entry (get name input)
                (if entry
                    (let value (cadr entry)
                      (and (get 'integer rules) (int value) (<= (std/field rules 'minimum) value)))
                    (no (get 'required rules)))))
            fields)))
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
(def json-schema/integer-record-output-valid (output input result)
  (and (json-schema/integer-record-valid (std/field output 'fields) result)
       ((std/field output 'check) input result)))
```

A result can have the right shape and still exceed the request’s limit.

```rbel example=validate-integer-record-output
(json-schema/integer-record-output-valid
  (list '(fields ((value (integer) (required) (minimum 1))))
        (list 'check (fn (input result)
                       (<= (std/field result 'value) (std/field input 'limit)))))
  '((limit 6)) '((value 7)))
=> nil
```

## Describe fields to the adapter

The property function returns each field's name, minimum, and presence rule as
text values. The Codex adapter uses those values to build JSON Schema.

```rbel code=integer-record-properties
(def json-schema/integer-record-properties (fields)
  (map (fn ((name . rules))
         (if (no (get 'integer rules)) (err 'unsupported-schema-field)
             (list (nom name) (prs (std/field rules 'minimum))
                   (if (get 'required rules) "required" "optional"))))
       fields))
```


```rbel example=integer-record-properties
(json-schema/integer-record-properties
  '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0))))
=> (("sides" "1" "required") ("seed" "0" "optional"))
```
