# YAML for generated configuration

Use `(std/yaml/encode value)` to produce one YAML document with a final
newline. Preserve types first, then field order and readable scripts.
Use the same explicit shapes as the JSON writer at the output boundary.
An ordered `(object (key value) ...)` holds unique string keys and an
`(array item ...)` holds a sequence. Empty text is `nil`, an empty mapping
is `(object)` and an empty sequence is `(array)`. Scalars also include
integers, `t`, `false` and `null`. This subset has no aliases or tags.

## Scalars

JSON quoting keeps names like `true`, `on` and `01` as strings. Quote keys
too. Use literal blocks for scripts with line feeds. The explicit two-space
indent preserves leading spaces on the first line. Keep all trailing line
feeds with `+` or strip the one added by the writer with `-`. Fall back to
quotes for control characters such as carriage returns. Reject DEL, C1
controls and Unicode line and paragraph separators because JSON can emit
them literally and YAML readers may reject or normalize them. Decode the ranges
once per document so library setup has no character table to build.
Quote even a literal block first to reject unpaired surrogates before
returning text that a file writer cannot encode.

```rbel code=yaml-text
(namespace nil)
(def std/yaml/excluded-characters ()
  (rbel/json
    (list 'decode
      (append "\"\\u007f"
              "\\u0080\\u0081\\u0082\\u0083\\u0084\\u0085\\u0086\\u0087"
              "\\u0088\\u0089\\u008a\\u008b\\u008c\\u008d\\u008e\\u008f"
              "\\u0090\\u0091\\u0092\\u0093\\u0094\\u0095\\u0096\\u0097"
              "\\u0098\\u0099\\u009a\\u009b\\u009c\\u009d\\u009e\\u009f"
              "\\u2028\\u2029\\ufffe\\uffff\""))))

(def std/yaml/check-text (text excluded)
  (if (some (fn (ch) (mem ch text)) excluded)
      (err 'unsupported-yaml-character)))

(def std/yaml/quote (value)
  (rbel/json (list 'encode value)))

(def std/yaml/block? (text)
  (and (mem \lf text)
       (let controls (bel/first 32 chars)
         (no (some (fn (ch)
                     (and (no (id ch \lf))
                          (std/json/reader/control-character? ch controls)))
                   text)))))

(def std/yaml/literal (text indent)
  (withs (keep (id (last text) \lf)
          result nil
          start t)
    (each ch text
      (if (and start (no (id ch \lf)))
          (set result (append (rev indent) result)))
      (set result (cons ch result))
      (set start (id ch \lf)))
    (append (if keep "|2+" "|2-") (list \lf)
            (rev (if keep (cdr result) result)))))
```

## Collections

Each child starts on a new line for a nonempty collection. Empty collections
and scalar values fit beside their key or dash. At the root there is no
prefix. Check each field before writing it so a repeated key fails even
when its first value is empty.

```rbel code=yaml-collections
(def std/yaml/children (value indent excluded)
  (withs (object (caris value 'object)
          seen nil)
    (apply append
      (map (cdr value)
        (fn (item)
          (if object
              (do (if (no (and (proper item) (= (len item) 2) (string (car item))))
                      (err 'invalid-yaml-field))
                  (std/yaml/check-text (car item) excluded)
                  (if (> (len (std/yaml/quote (car item))) 1024)
                      (err 'yaml-key-too-long))
                  (if (mem (car item) seen) (err 'duplicate-yaml-key))
                  (set seen (cons (car item) seen))
                  (std/yaml/node (cadr item) indent
                    (append (std/yaml/quote (car item)) ":") excluded))
              (std/yaml/node item indent "-" excluded)))))))

(def std/yaml/node (value indent prefix excluded)
  (withs (object (caris value 'object)
          collection (or object (caris value 'array))
          child (if prefix (append indent "  ") indent)
          line (list \lf))
    (if (and collection (no (proper value))) (err 'invalid-yaml-collection))
    (if (and collection (cdr value))
        (append indent prefix (if prefix line)
                (std/yaml/children value child excluded))
        (append indent prefix (if prefix " ")
                (if collection (if object "{}" "[]")
                    (string value)
                    (let quoted (std/yaml/quote value)
                      (std/yaml/check-text value excluded)
                      (if (std/yaml/block? value)
                          (std/yaml/literal value (append indent "  "))
                          quoted))
                    (in value t 'false 'null) (std/yaml/quote value)
                    (int value) (std/yaml/quote (std/json/writer/integer value))
                    (err 'unsupported-yaml-value))
                line))))

(def std/yaml/encode (value)
  (std/yaml/node value nil nil (std/yaml/excluded-characters)))
```

```rbel example=yaml-types
(= (std/yaml/encode '(object ("on" "true") ("steps" (array))))
   (append "\"on\": \"true\"" (list \lf) "\"steps\": []" (list \lf)))
=> t
```
