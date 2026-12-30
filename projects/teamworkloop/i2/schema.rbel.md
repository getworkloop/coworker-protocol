# Deriving i2 fields

Pass the composed pack's `entity_schema` to `i2/describe--schema`. Each
struct key carries its owner's revision and CWP kind through i2's
description metadata. A symbol retains its own wrapper type. The root
field takes the local integer key of a graph reference.

```rbel code
(namespace i2)

(define-function identifier (name)
  (let text (symbol-to-text name)
    (unless (and text (not (contains? "0123456789" (first text)))
                 (all? text (function (c)
                   (contains? "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_0123456789" c))))
      (error 'unsupported-i2-name))
    text))

(define-function describe--key (name target revision kind)
  (append "  " (identifier name) ": " target " @description(\""
          revision " " kind "\")" (list \lf)))
```

A relationship contributes two keys. Each names the field at the far
end so a query can check both directions even if a graph reuses a pin.

```rbel code
(define-function describe--link (link revision direction opposite end)
  (with (target (identifier (first (record/get link end)))
         pin (record/get link 'pin)
         entity (append "Cwp_" target))
    (describe--key (record/get link direction)
      (if (identical? direction 'ordered-many) (append "Array<" entity ">") entity)
      revision
      (append (symbol-to-text direction) " " (identifier (first pin)) " "
              (rbel/integer/to-text (second pin)) " " target " "
              (identifier (record/get link opposite))))))

(define-function describe--type (name definition links)
  (with (pin (record/get definition 'pin)
         revision (rbel/integer/to-text (second pin))
         keys (map (record/get definition 'fields)
                (function ((field kind))
                  (describe--key field (if (identical? kind 'text) "String" "CwpSymbol")
                                 revision (identifier kind)))))
    (each link links
      (when (= pin (record/get link 'from))
        (bel/push (describe--link link revision 'ordered-many 'inverse-one 'to) keys))
      (when (= pin (record/get link 'to))
        (bel/push (describe--link link revision 'inverse-one 'ordered-many 'from) keys)))
    (append "struct Cwp_" (identifier name) " {" (list \lf) (apply append keys) "}" (list \lf))))
```

The second source declares root lookups. Only CWR implements them.

```rbel code
(define-function describe--schema (schema)
  (with (types (record/get schema 'types) links (record/get schema 'relationships))
    (list
      (append "struct CwpSymbol(String)" (list \lf)
        (apply append (map types (function ((name definition))
          (describe--type name definition links)))))
      (append "import { iso } from \"./__isograph/iso\";" (list \lf)
        (apply append (map types (function ((name definition))
          (let key (identifier name)
            (append "export const lookup_" key " = iso(`field Root.lookup_" key
                    "(id: Number) to Cwp_" key
                    "`)(() => { throw Error(\"graph store only\"); });" (list \lf))))))))))
(export describe--schema)
```
