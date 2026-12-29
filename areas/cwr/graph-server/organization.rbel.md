# Coworker Labs organization pack

Each instance is one authority. The directory owns its division entries.
Each division owns its own teams. No directory entry is a grant or a
reference to another room. Only the host supplies entity UUIDs.

```rbel code
(namespace labs)
(require "~@/areas/cwr/runtime.rbel.md")

(set company "Coworker Labs, PBC")
(set standards "coworkerprotocol.org")
(set product "Workloop")

(define-function valid? (input)
  (contains? (map (list company standards product)
               (function (name) (record/create 'name name 'pack "coworker-labs")))
             input))
(export valid?)

(define-function directory ((root protocol workloop))
  (list (list root "organization" company)
        (list protocol "division" standards root)
        (list workloop "division" product root)))

(define-function abc (name (a b c))
  (list (list a "team" "@prod" "A" "delivery")
        (append (list b "team" "@eng" "B" "engineering")
                (when (= name product) (list c)))
        (list c "team" "@infra" "C" "infrastructure")))

(define-function reader (actor)
  (cwp/define--coworker
    (record/create 'ref actor 'integrations (list (list actor 'rbel-session 'session))
                   'default_integration actor)))

(define-function entries (rows)
  (list (list 'root (first rows)) (list 'second-entry (second rows)) (list 'third-entry (third rows))))
(define-function pack (input ids)
  (unless (and (valid? input) (= 3 (length ids)) (= 3 (length (unique ids))))
    (error 'invalid-organization))
  (let name (record/get input 'name)
    (let rows (if (= name company) (directory ids) (abc name ids))
      (cwp/define--pack
        (record/create 'ref 'coworker-labs 'parameters nil
          'coworkers (map '(member visitor) reader)
          'capabilities '(read-resource)
          'resources (map (entries rows) (function ((slot row))
            (list slot (record/create 'readers (if (= name company) '(member visitor) '(member))
                                      'data row)))))))))
(export pack)

(define-function open (input ids)
  (cwr/create--graph (pack input ids) 'member
    (record/create 'ref 'organization 'runtime_ref 'local 'parameters nil
      'resource_refs (entries ids)
      'grants '((local-reader member (read-resource)) (guest visitor (read-resource)))
      'execution_grants nil)
    '((rbel-session session nil))))
(export open)

(define-function instantiate (input ids)
  (let session (cwr/open--session (open input ids) 'member)
    (map ids (function (id) (cwr/read--resource session id)))))
(export instantiate)
```
