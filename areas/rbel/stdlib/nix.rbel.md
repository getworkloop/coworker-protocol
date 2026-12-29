# Nix packaging expressions

A Nix package definition combines data such as a version with code that
selects tools and builds the package. RBel generators can use this encoder
to keep data literal even when it contains Nix interpolation syntax.

From a document in `areas/rbel`, use `(require "stdlib/nix.rbel.md")`.
The [checked examples](../test-nix.rbel.md) build a small package.

```rbel code=nix-namespace
(namespace nix)
```

## Literal strings and trusted code

Nix evaluates `${name}` inside double quotes. Escape the dollar sign only
when it starts interpolation so that paths like `$out/bin` stay readable.

```rbel code=nix-strings
(define-function escape-first (text)
  (let ch (first text)
    (if (starts-with? text "${") "\\$"
        (identical? ch (first "\"")) "\\\""
        (identical? ch (first "\\")) "\\\\"
        (identical? ch \lf) "\\n"
        (identical? ch \cr) "\\r"
        (identical? ch \tab) "\\t"
        (identical? ch (rbel/char-from-codepoint 0)) (error 'nix-null-byte)
        (list ch))))

(define-function quote-text (text)
  (let parts nil
    (while text
      (set parts (prepend parts (escape-first text)))
      (set text (rest text)))
    (append "\"" (apply append (reverse parts)) "\"")))
```

Use `nix/trusted` only for Nix source you control. The tag keeps code
distinct from ordinary strings until `nix/encode` produces the final text.

```rbel code=nix-expressions
(define-function trusted (source)
  (unless (and source (string? source)) (error 'expected-nix-source))
  (list 'nix-expression source))
(export trusted)

(define-function source-text (value)
  (unless (and (pair? value) (identical? (first value) 'nix-expression))
    (error 'expected-nix-expression))
  (second value))

(define-function encode (value)
  (if (string? value) (quote-text value) (source-text value)))
(export encode)
```

## Lists and bindings

A Nix list keeps its items in order. Put parentheses around a trusted
function call so Nix reads it as one item.

```rbel code=nix-items
(define-function items (values)
  (trusted
    (append "[" (apply append (map values (function (value) (append " " (encode value)))))
            (if values " ]" "]"))))
(export items)
```

Simple names stay bare. Other names become quoted keys, so a literal dot
stays in the name. Use a trusted path for a nested assignment such as
`cargoLock.lockFile`.

```rbel code=nix-bindings
(define-function key (name)
  (let initial "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_"
    (if (not (string? name)) (source-text name)
        (and name (contains? initial (first name))
             (all? name (function (ch) (contains? (append initial "0123456789'-") ch)))
             (not (contains? '("if" "then" "else" "assert" "with" "let" "in" "rec" "inherit" "or") name)))
        name
        (quote-text name))))

(define-function binding (name value)
  (trusted (append (key name) " = " (encode value) ";")))
(export binding)
```

## Attribute sets and files

Each level adds two spaces to every line, including continuations in
trusted source. A trusted statement such as `inherit root;` can sit
alongside the named bindings.

```rbel code=nix-layout
(set newline (list \lf))

(define-function indented (statement)
  (append "  "
    (apply append (map (source-text statement)
      (function (ch) (if (identical? ch \lf) (list \lf \sp \sp) (list ch)))))
    newline))

(define-function attrs (bindings)
  (trusted (if bindings
               (append "{" newline (apply append (map bindings indented)) "}")
               "{}")))
(export attrs)

(define-function document (bindings result)
  (append "let" newline (apply append (map bindings indented))
          "in " (encode result) newline))
(export document)
```
