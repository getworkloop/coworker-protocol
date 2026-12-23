# YAML for generated configuration

Use [`(std/yaml/encode value)`](../stdlib.rbel.md#yaml-output) to produce one YAML document with a final
newline. Preserve types first, then field order and readable scripts.
Use ordered records for mappings and ordinary lists for sequences.
A list beginning with a text-keyed field is a mapping. Keep that rule in
mind when representing rows of two strings. Use `empty-record` for `{}`,
`empty-list` for `[]` and `nil` for empty text. Scalars also include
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

Check each character against the short exclusion list. For a literal block,
collect the output in reverse order, adding spaces only at the start of
nonempty lines. Leave the final line feed to the enclosing node.

```rbel code=yaml-text
(namespace std)
(def yaml/excluded-characters ()
  (json/decode (append "\"\\u007f"
              "\\u0080\\u0081\\u0082\\u0083\\u0084\\u0085\\u0086\\u0087"
              "\\u0088\\u0089\\u008a\\u008b\\u008c\\u008d\\u008e\\u008f"
              "\\u0090\\u0091\\u0092\\u0093\\u0094\\u0095\\u0096\\u0097"
              "\\u0098\\u0099\\u009a\\u009b\\u009c\\u009d\\u009e\\u009f"
              "\\u2028\\u2029\\ufffe\\uffff\"")))
(export yaml/excluded-characters)

(def check-text (text excluded)
  (if (any? text (fn (ch) (bel/mem ch excluded identical?)))
      (error 'unsupported-yaml-character)))

(def quote-text (value)
  (json/encode value '(("type" "string"))))

(def block? (text)
  (and (contains? text \lf)
       (let controls (bel/first 32 bel/chars)
         (not (any? text
                   (fn (ch)
                     (and (not (identical? ch \lf))
                          (std/json/reader/control-character? ch controls))))))))

(def literal-lines (text indent start result)
  (if (not text) (reverse result)
      (and (not (bel/cdr text)) (identical? (bel/car text) \lf)) (reverse result)
      (identical? (bel/car text) \lf)
      (literal-lines (bel/cdr text) indent t (bel/cons \lf result))
      (literal-lines (bel/cdr text) indent nil
        (bel/cons (bel/car text) (if start (append indent result) result)))))

(def literal (text indent)
  (let keep (identical? (last text) \lf)
    (append (if keep "|2+" "|2-") (list \lf)
            (literal-lines text indent t nil))))
```

## Collections

Each child starts on a new line for a nonempty collection. Empty collections
and scalar values fit beside their key or dash. At the root there is no
prefix. Check each field before writing it so a repeated key fails even
when its first value is empty.

Collect characters in reverse until only the last child remains. Share
that final string as the tail. This keeps a large first child from forcing
a long prefix through the recursive fallback for `append`.

```rbel code=yaml-collections
(def reverse-onto (text tail)
  (if text (reverse-onto (bel/cdr text) (bel/cons (bel/car text) tail)) tail))

(def join-children (parts reversed)
  (if (bel/cdr parts)
      (join-children (bel/cdr parts) (reverse-onto (bel/car parts) reversed))
      (reverse-onto reversed (bel/car parts))))

; A collection can contain another collection.
(set yaml/node nil)
(def children (value mapping indent excluded)
  (let seen nil
    (join-children
      (map value
        (fn (item)
          (if mapping
              (do (if (not (and (list? item) (= (bel/len item) 2) (string? (bel/car item))))
                      (error 'invalid-yaml-field))
                  (check-text (bel/car item) excluded)
                  (if (> (bel/len (quote-text (bel/car item))) 1024)
                      (error 'yaml-key-too-long))
                  (if (contains? seen (bel/car item)) (error 'duplicate-yaml-key))
                  (set seen (bel/cons (bel/car item) seen))
                  (yaml/node (second item) indent
                    (append (quote-text (bel/car item)) ":") excluded))
              (yaml/node item indent "-" excluded))))
      nil)))

(def yaml/node (value indent prefix excluded)
  (bel/withs (collection (and (pair? value) (not (string? value))
                               (not (number? value)))
          mapping (and collection (pair? (first value)) (string? (first (first value))))
          child (if prefix (append indent "  ") indent)
          line (list \lf))
    (if (and collection (not (list? value))) (error 'invalid-yaml-collection))
    (if collection
        (append indent prefix (if prefix line)
                (children value mapping child excluded))
        (append indent prefix (if prefix " ")
                (if (identical? value 'empty-record) "{}"
                    (identical? value 'empty-list) "[]"
                    (string? value)
                    (let quoted (quote-text value)
                      (check-text value excluded)
                      (if (block? value)
                          (literal value (append indent "  "))
                          quoted))
                    (identical? value t) "true"
                    (identical? value 'false) "false"
                    (identical? value 'null) "null"
                    (integer? value) (json/encode value '(("type" "integer")))
                    (error 'unsupported-yaml-value))
                line))))
(export yaml/node)
```
