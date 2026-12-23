# TOML configuration

Use `(std/toml/encode value)` to write a configuration file from an ordered
record like the ones used for YAML. Preserve values first
and keep the layout predictable for people reviewing changes. Write root
settings before tables, keeping the original order within each group.

## Names and strings

Use bare keys for simple names. Quote other keys so a dot stays part of the
name. JSON string escaping covers TOML basic strings except that a literal
DEL is invalid in TOML. Reject that character in keys and values.

```rbel code=toml-text
(namespace std)
(def quote-text (text)
  (if (contains? text (rbel/char-from-codepoint 127))
      (error 'unsupported-toml-character))
  (json/encode text '(("type" "string"))))

(def format-key (key)
  (let bare "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-"
    (if (and key (all? key (fn (ch) (contains? bare ch))))
        key
        (quote-text key))))
```

## Fields and values

Check each table independently. A field with an empty string still counts
when looking for duplicate names.

```rbel code=toml-fields
(def table? (value)
  (or (identical? value 'empty-record)
      (and (pair? value) (pair? (first value)) (string? (first (first value))))))

(def table-fields (table)
  (unless (table? table)
    (error 'expected-toml-table))
  (let seen nil
    (each field (unless (identical? table 'empty-record) table)
      (unless (and (list? field) (= (bel/len field) 2) (string? (bel/car field)))
        (error 'invalid-toml-field))
      (if (contains? seen (bel/car field)) (error 'duplicate-toml-key))
      (set seen (bel/cons (bel/car field) seen))))
  (unless (identical? table 'empty-record) table))
```

Keep arrays and nested tables on one line. Strings, booleans and signed
64-bit integers cover the scalar settings in the Wrangler and Cargo files.
A list beginning with a text-keyed field is a table. Other lists are arrays.
Use `nil` for empty text, `empty-list` for an empty array and `empty-record` for
an empty table. Reject unsupported values such as `null`.

```rbel code=toml-values
(def comma-list (parts)
  (if parts
      (append (bel/car parts)
              (apply append (map (bel/cdr parts) (fn (part) (append ", " part)))))))

; Inline tables and assignments call each other.
(set format-value nil)
(def assignment ((key value))
  (append (format-key key) " = " (format-value value)))

(def format-value (value)
  (if (string? value) (quote-text value)
      (bel/in value t 'false) (if (identical? value t) "true" "false")
      (integer? value)
      (do (unless (and (<= (rbel/integer/from-text "-9223372036854775808") value)
                       (<= value (rbel/integer/from-text "9223372036854775807")))
            (error 'toml-integer-out-of-range))
          (json/encode value '(("type" "integer"))))
      (identical? value 'empty-list) "[]"
      (table? value)
      (let fields (table-fields value)
        (if fields
            (append "{ " (comma-list (map fields assignment)) " }")
            "{}"))
      (and (list? value) (not (number? value)))
      (append "[" (comma-list (map value format-value)) "]")
      (error 'unsupported-toml-value)))
```

## Document layout

Each table header changes the scope of the settings that follow it. Emit
the root settings first, then separate each named table with a blank line.

```rbel code=toml-document
(def lines (fields)
  (apply append
    (map fields (fn (field) (append (assignment field) (list \lf))))))

(def toml/document (value)
  (bel/withs (fields (table-fields value)
          table-field? (fn (field) (table? (second field)))
          settings (lines (bel/keep (fn (field) (not (table-field? field))) fields))
          tables (bel/keep table-field? fields)
          line (list \lf))
    (append settings
      (apply append
        (map tables
          (fn (field)
            (append (if (or settings (not (identical? field (bel/car tables)))) line)
                    "[" (format-key (bel/car field)) "]" line
                    (lines (table-fields (second field))))))))))
(export toml/document)
```
