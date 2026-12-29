# Check the local reader policy

Use synthetic IDs here. The manager test exercises generated UUIDs and
the separate room authorities.

```rbel code
(namespace nil)
(require "~@/areas/cwr/graph-server/organization.rbel.md")

(define-function check-readers (name ids public)
  (with (input (record/create 'name name 'pack "coworker-labs")
         graph (labs/open input ids)
         member (cwr/open--session graph 'member)
         guest (cwr/open--session graph 'visitor)
         grants (cwr/get--session-grants guest))
    (unless grants (error 'expected-read-grant))
    (each id ids
      (let row (cwr/read--resource member id)
        (unless (= id (first row)) (error 'wrong-resource))
        (unless (= (when public row) (safe (cwr/read--resource guest id)))
          (error 'wrong-visibility))
        (unless (= (when public row)
                   (safe (record/get (cwr/read--resource-version guest id 0 grants) 'data)))
          (error 'wrong-historical-visibility))))
    (when (safe (cwr/read--resource member "outside")) (error 'foreign-resource))))

(check-readers "Coworker Labs, PBC" '("company" "standards" "product") t)
(check-readers "coworkerprotocol.org" '("a" "b" "c") nil)
(check-readers "Workloop" '("d" "e" "f") nil)
(when (safe (labs/open '((name "Workloop") (pack "coworker-labs")) '("a" "a" "c")))
  (error 'duplicate-ids))
(rbel/write-text "Organization reader checks passed" rbel/stdout)
```
