# Address a derived field

A hyphen belongs to the field name. A UUID in a path segment still
fails, even when its first character is a letter.

```rbel example=hyphenated-entity-path
(do
  (require "entity.rbel.md")
  (list (record/get
          (cwp/parse--entity-ref 'cwp://01940000-0000-7000-8000-000000000032/remaining-count)
          'path)
        (try reason
          (cwp/parse--entity-ref 'cwp://01940000-0000-7000-8000-000000000032/abcdef00-0000-7000-8000-000000000032)
          reason 'unexpected-success)))
=> ((remaining-count) invalid-entity-ref)
```
