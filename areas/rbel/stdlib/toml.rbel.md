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
(namespace std)
(def quote-text (text)
  (if (contains? text (rbel/char-from-codepoint 127))
      (err 'unsupported-toml-character))
  (rbel/json (list 'encode text)))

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
(def table-fields (table)
  (unless (and (caris table 'object) (list? table))
    (err 'expected-toml-table))
  (let seen nil
    (each field (bel/cdr table)
      (unless (and (list? field) (= (bel/len field) 2) (string? (bel/car field)))
        (err 'invalid-toml-field))
      (if (contains? seen (bel/car field)) (err 'duplicate-toml-key))
      (set seen (bel/cons (bel/car field) seen))))
  (bel/cdr table))
```

Keep arrays and nested tables on one line. Strings, booleans and signed
64-bit integers cover the scalar settings in the Wrangler and Cargo files.
Use `nil` for empty text, `(array)` for an empty array and `(object)` for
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
      (in value t 'false) (if (id value t) "true" "false")
      (integer? value)
      (do (unless (and (<= (rbel/integer/from-text "-9223372036854775808") value)
                       (<= value (rbel/integer/from-text "9223372036854775807")))
            (err 'toml-integer-out-of-range))
          (rbel/json (list 'encode (std/json/writer/integer value))))
      (and (caris value 'array) (list? value))
      (append "[" (comma-list (map (bel/cdr value) format-value)) "]")
      (caris value 'object)
      (let fields (table-fields value)
        (if fields
            (append "{ " (comma-list (map fields assignment)) " }")
            "{}"))
      (err 'unsupported-toml-value)))
```

## Document layout

Each table header changes the scope of the settings that follow it. Emit
the root settings first, then separate each named table with a blank line.

```rbel code=toml-document
(def lines (fields)
  (apply append
    (map fields (fn (field) (append (assignment field) (list \lf))))))

(def toml/document (value)
  (withs (fields (table-fields value)
          table? (fn (field) (caris (second field) 'object))
          settings (lines (bel/keep (fn (field) (not (table? field))) fields))
          tables (bel/keep table? fields)
          line (list \lf))
    (append settings
      (apply append
        (map tables
          (fn (field)
            (append (if (or settings (not (id field (bel/car tables)))) line)
                    "[" (format-key (bel/car field)) "]" line
                    (lines (table-fields (second field))))))))))
(export toml/document)
```
