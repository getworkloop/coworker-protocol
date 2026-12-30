# Deriving i2 fields

Pass the composed pack's `entity_schema` to `i2/describe--schema`. Each
struct key carries its owner's revision and CWP kind through i2's
description metadata. A symbol retains its own wrapper type. The root
field takes the local integer key of a graph reference.

```rbel code
(namespace i2)
(require "~cwp")

(define-function identifier (name)
  (let text (symbol-to-text name)
    (unless (and text (not (contains? "0123456789" (first text)))
                 (all? text (function (c)
                   (contains? "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_0123456789" c))))
      (error 'unsupported-i2-name))
    text))

(define-function describe--ref (pin)
  (unless (cwp/entity-pin? pin) (error 'invalid-i2-pin))
  (symbol-to-text (record/get pin 'definition_ref)))

(define-function describe--key (name target revision kind)
  (append "  " (identifier name) ": " target " @description(\""
          revision " " kind "\")" (list \lf)))
```

A relationship contributes two keys. Each names the field at the far
end so a query can check both directions even if a graph reuses a pin.

```rbel code
(define-function describe--link (schema link revision direction opposite end)
  (with (target (identifier (cwp/definition-kind schema (record/get link end)))
         pin (record/get link 'pin)
         entity (append "Cwp_" target))
    (describe--key (record/get link direction)
      (if (identical? direction 'ordered-many) (append "Array<" entity ">") entity)
      revision
      (append (symbol-to-text direction) " " (describe--ref pin) " " target " "
              (identifier (record/get link opposite))))))

(define-function describe--type (schema name definition links)
  (with (pin (record/get definition 'pin)
         revision (describe--ref pin)
         keys (map (record/get definition 'fields)
                (function ((field kind))
                  (describe--key field (if (identical? kind 'text) "String" "CwpSymbol")
                                 revision (identifier kind)))))
    (each link links
      (when (= (record/get pin 'definition_ref) (record/get link 'from))
        (bel/push (describe--link schema link revision 'ordered-many 'inverse-one 'to) keys))
      (when (= (record/get pin 'definition_ref) (record/get link 'to))
        (bel/push (describe--link schema link revision 'inverse-one 'ordered-many 'from) keys)))
    (append "struct Cwp_" (identifier name) " {" (list \lf) (apply append keys) "}" (list \lf))))
```

## Root operations

Each named mutation takes the local key followed by the declared inputs.
Its return type is the entity itself. Keep participants distinct from
arbitrary symbols. CWR checks membership and the current policy.

```rbel code
(define-function root (name parameters target metadata)
  (append "export const " name " = iso(`field Root." name
          "(id: Number" parameters ") to Cwp_" target metadata
          "`)(() => { throw Error(\"graph store only\"); });" (list \lf)))

(define-function describe--mutation (target name spec)
  (with (operation (identifier name) inputs (record/get spec 'input)
         parameters nil
         description (append (identifier (record/get spec 'mode)) " " target " " operation))
    (each entry inputs
      (with ((key kind) entry
             type (record/get '((text "String") (symbol "CwpSymbol")
                                (participant "CwpParticipant")) kind))
        (unless type (error 'unsupported-i2-input))
        (set parameters (append parameters ", input_" (identifier key) ": " type)
             description (append description " " (identifier key) " " (identifier kind)))))
    (root (append "mutate_" target "_" operation) parameters target
          (append " @description(\"" description "\")"))))

(define-function describe--roots (name definition)
  (with (target (identifier name)
         actions (record/get (record/get definition 'policy) 'mutations)
         roots (root (append "lookup_" target) nil target nil))
    (each action actions
      (set roots (append roots (describe--mutation target (first action) (second action)))))
    roots))
```

The two sources contain the types and the root operations respectively.

```rbel code
; A relationship to an older revision cannot describe the new target.
; Leave it available to already compiled operations only.
(define-function describe--schema (schema)
  (with (types (record/get schema 'types)
         links (filter (record/get schema 'relationships)
                 (function (link)
                   (all? '(from to)
                     (function (end)
                       (with (pin (record/get link end)
                              kind (cwp/definition-kind schema pin))
                         (= pin (cwp/revision-ref (record/get types kind)))))))))
    (list
      (append "struct CwpSymbol(String)" (list \lf)
              "struct CwpParticipant(String)" (list \lf)
        (apply append (map types (function ((name definition))
          (describe--type schema name definition links)))))
      (append "import { iso } from \"./__isograph/iso\";" (list \lf)
        (apply append (map types (function ((name definition))
          (describe--roots name definition))))))))
(export describe--schema)
```
