# TOML configuration

Use `(std/toml/encode value)` to write a configuration file from an ordered
`(object (key value) ...)` like the ones used for YAML. Preserve values first
and keep the layout predictable for people reviewing changes. Write root
settings before tables, keeping the original order within each group.

## Names and strings

Use bare keys for simple names. Quote other keys so a dot stays part of the
name. JSON string escaping covers TOML basic strings except that a literal
DEL is invalid in TOML. Reject that character in keys and values.

```rbel code=toml-text
(namespace nil)
(def std/toml/quote (text)
  (if (mem (rbel/char-from-codepoint 127) text)
      (err 'unsupported-toml-character))
  (rbel/json (list 'encode text)))

(def std/toml/key (key)
  (let bare "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-"
    (if (and key (all (fn (ch) (mem ch bare)) key))
        key
        (std/toml/quote key))))
```

## Fields and values

Check each table independently. A field with an empty string still counts
when looking for duplicate names.

```rbel code=toml-fields
(def std/toml/fields (table)
  (unless (and (caris table 'object) (proper table))
    (err 'expected-toml-table))
  (let seen nil
    (each field (cdr table)
      (unless (and (proper field) (= (len field) 2) (string (car field)))
        (err 'invalid-toml-field))
      (if (mem (car field) seen) (err 'duplicate-toml-key))
      (set seen (cons (car field) seen))))
  (cdr table))
```

Keep arrays and nested tables on one line. Strings, booleans and signed
64-bit integers cover the scalar settings in the Wrangler and Cargo files.
Use `nil` for empty text, `(array)` for an empty array and `(object)` for
an empty table. Reject unsupported values such as `null`.

```rbel code=toml-values
(def std/toml/comma-list (parts)
  (if parts
      (append (car parts)
              (apply append (map (cdr parts) (fn (part) (append ", " part)))))))

(def std/toml/assignment ((key value))
  (append (std/toml/key key) " = " (std/toml/value value)))

(def std/toml/value (value)
  (if (string value) (std/toml/quote value)
      (in value t 'false) (if (id value t) "true" "false")
      (int value)
      (do (unless (and (<= (rbel/integer/from-text "-9223372036854775808") value)
                       (<= value (rbel/integer/from-text "9223372036854775807")))
            (err 'toml-integer-out-of-range))
          (rbel/json (list 'encode (std/json/writer/integer value))))
      (and (caris value 'array) (proper value))
      (append "[" (std/toml/comma-list (map (cdr value) std/toml/value)) "]")
      (caris value 'object)
      (let fields (std/toml/fields value)
        (if fields
            (append "{ " (std/toml/comma-list (map fields std/toml/assignment)) " }")
            "{}"))
      (err 'unsupported-toml-value)))
```

## Document layout

Each table header changes the scope of the settings that follow it. Emit
the root settings first, then separate each named table with a blank line.

```rbel code=toml-document
(def std/toml/lines (fields)
  (apply append
    (map fields (fn (field) (append (std/toml/assignment field) (list \lf))))))

(def std/toml/document (value)
  (withs (fields (std/toml/fields value)
          table? (fn (field) (caris (cadr field) 'object))
          settings (std/toml/lines (keep (fn (field) (no (table? field))) fields))
          tables (keep table? fields)
          line (list \lf))
    (append settings
      (apply append
        (map tables
          (fn (field)
            (append (if (or settings (no (id field (car tables)))) line)
                    "[" (std/toml/key (car field)) "]" line
                    (std/toml/lines (std/toml/fields (cadr field))))))))))
```
