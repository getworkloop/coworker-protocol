# Installing the planning pack

Including the [planning pack](pack.rbel.md) twice shares its type pins.
A second pack that changes the task definition under the same name
cannot replace the installed type.

```rbel example=planning-pack
(do
  (require "pack.rbel.md")
  (set planning-pack (planning/define--pack)
       schema (record/get planning-pack 'entity_schema)
       includes (record/create 'work planning-pack 'review planning-pack)
       bundle (cwp/define--pack (record/create 'ref 'team 'includes includes)))
  (= schema (record/get (cwp/compose--pack bundle) 'entity_schema)))
=> t

(try reason
  (let other (cwp/define--pack
               '((ref other) (entity_schema ((types ((task ((publisher planning) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d))) (fields nil)))))
                                             (relationships nil)))))
    (cwp/define--pack
      (record/create 'ref 'team 'includes (record/with includes 'other other))))
  reason 'unexpected)
=> conflicting-entity-definition
```
