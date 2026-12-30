# Typed fields at a checkpoint

A loan records a required card holder and an optional sponsor as links.
It also records a borrower and a book as typed references. The holder
and borrower can be the same person. The graph registers the schema at runtime.
The loan arrives before the book in the same checkpoint. A read fills
the missing note without adding it to the stored data.

Replaying those checkpoints must check the same participant bindings.
A different graph without the borrower must reject the same rows.
Bad writes leave the checkpoint unchanged, and malformed field kinds
fail before a schema can be installed. Finally the library publishes a
new book definition. A loan pinned to the first definition can still
point to the original copy. It cannot switch to a newly published copy.

```rbel example=entity-typed-fields
(do
  (require "~@/areas/cwp/compile-entity.rbel.md")
  (require "entity-index.rbel.md")
  (set authored '((name ~loan)
                  (fields ((phase (enum open closed)) (paid boolean)
                           (borrower (ref ~person)) (copy (ref ~book))
                           (note (optional text))))
                  (relationships ((holder (one ~person)) (sponsor (optional-one ~person))
                                  (title (one ~book) (inverse (ordered-many history))))))
       publication
         '((types
             ((loan ((publisher library)
                     (pin ((type_ref cwp://01940000-0000-7000-8000-000000000001)
                           (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011)))))
              (book ((publisher library)
                     (pin ((type_ref cwp://01940000-0000-7000-8000-000000000002)
                           (definition_ref cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012)))
                     (fields ((name text)))))
              (person ((publisher team)
                       (pin ((type_ref cwp://01940000-0000-7000-8000-000000000003)
                             (definition_ref cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)))
                       (participant t) (fields nil)))))
           (relationships nil))
       supply '((title ((logical "01940000-0000-7000-8000-000000000004")
                        (revision "01940000-0000-7000-8000-000000000014")))
                (holder ((logical "01940000-0000-7000-8000-000000000005")
                         (revision "01940000-0000-7000-8000-000000000015")))
                (sponsor ((logical "01940000-0000-7000-8000-000000000006")
                          (revision "01940000-0000-7000-8000-000000000016"))))
       allocate (function (owner key purpose) (record/get (record/get supply key) purpose))
       schema (cwp/compile--entity authored publication allocate)
       definition (record/get (record/get schema 'types) 'loan)
       graph (cwr/initialize--graph
               '((ref local) (runtime_ref here) (bindings ((lee app)))
                 (grants ((edit lee (define-entities write-entities read-resource))))))
       lee (cwr/open--session graph 'lee)
       data '((phase open) (paid nil) (borrower lee) (copy (local book 8)) (holder lee)
              (title (local book 8))))
  (cwr/define--entities lee schema '(edit))
  (cwr/write--entities lee
    (list (list '(local loan 1) data '(lee))
          '((local book 8) ((name "Poems") (history ((local loan 1)))) (lee))) '(edit))
  (list (record/get (record/get definition 'fields) 'borrower)
        (record/get (first (record/get schema 'relationships)) 'ordered-many)
        (record/get (record/get definition 'relationships) 'holder)
        (record/get (record/get ((cwr/open--entity-index lee '(edit)) 'read '(local loan 1)) 'data) 'phase)))
=> ((ref cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)
    history (one cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)
    open)

(cwp/project--entity-fields data (record/create 'fields (cwp/entity-columns definition)))
=> ((phase open) (paid nil) (borrower lee) (copy (local book 8)) (note nil)
    (holder lee) (sponsor nil))

(do
  (set before (cwr/get--graph-state graph)
       initial (cwr/get--graph-state (cwr/initialize--graph (first graph)))
       replay (cwr/index--changes 'local initial before '((lee app))))
  (list (= replay before)
        (= data (third (rest (first (cwr/latest-entry graph '(local loan 1))))))
        (try reason (cwr/index--changes 'local initial before '((sam app))) reason 'unexpected)
        (try reason (cwp/project--entity-fields nil '((fields ((paid boolean))))) reason 'unexpected)))
=> (t t invalid-entity-reference invalid-entity-field)

(do
  (map '((phase overdue) (paid yes) (borrower pat) (copy (local loan 1))
         (copy (local book 9)) (copy (other book 8)) (note 42)
         (holder nil) (holder pat) (sponsor (lee pat)) (sponsor pat) (title nil) (title (local book 9)))
    (function ((key value))
      (try reason
        (cwr/write--entities lee
          (list (list '(local loan 1) (record/with data key value) '(lee))) '(edit))
        reason 'unexpected))))
=> (invalid-entity-field invalid-entity-field invalid-entity-reference invalid-entity-reference
    invalid-entity-reference invalid-entity-reference invalid-entity-field
    invalid-entity-field invalid-entity-reference invalid-entity-field invalid-entity-reference
    invalid-entity-field invalid-entity-reference)

(identical? before (cwr/get--graph-state graph))
=> t

(map '((many ~person) (one ~person extra) (one ~missing))
  (function (link)
    (try reason
      (cwp/compile--entity
        (record/with authored 'relationships
          (record/with (record/get authored 'relationships) 'holder link))
        publication allocate)
      reason 'unexpected)))
=> (invalid-entity-relationship invalid-entity-relationship missing-entity-name)

(map '((enum) (enum open open) (optional text symbol) (optional (optional text))
       (ref ~missing) (ref ~book excess))
  (function (kind)
    (try reason
      (cwp/compile--entity (record/with authored 'fields (record/create 'key kind)) publication allocate)
      reason 'unexpected)))
=> (invalid-entity-schema invalid-entity-schema invalid-entity-schema invalid-entity-schema
    missing-entity-name invalid-entity-schema)

(list (= schema (cwp/compile--entity
                  (record/with authored 'relationships (reverse (record/get authored 'relationships)))
                  publication
                  (function (owner key purpose) (error 'unexpected-allocation)) schema))
      (= (cwp/relationship-pin definition 'title)
         (record/get (first (record/get schema 'relationships)) 'pin))
      (length (unique (map '(title holder sponsor)
                       (function (key) (cwp/relationship-pin definition key)))))
      (try reason
        (cwp/compile--entity authored publication
          (function (owner key purpose) (allocate owner 'holder purpose)))
        reason 'unexpected))
=> (t t 3 conflicting-entity-definition)

(do
  (set book (record/get (record/get schema 'types) 'book)
       pin (record/get book 'pin)
       later (record/with pin 'definition_ref
               'cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000022))
  (cwr/define--entities lee
    (record/create 'replaces (record/create 'book (record/get pin 'definition_ref))
                   'types (record/create 'book (record/with book 'pin later))
                   'relationships nil)
    '(edit))
  (cwr/write--entities lee
    '(((local book 9) ((name "New Poems")) (lee))) '(edit))
  (list (cwr/write--entities lee (list (list '(local loan 1) data '(lee))) '(edit))
        (try reason
          (cwr/write--entities lee
            (list (list '(local loan 1) (record/with data 'copy '(local book 9)) '(lee)))
            '(edit))
          reason 'unexpected)))
=> (5 invalid-entity-reference)

(do
  (set types (record/get publication 'types)
       loan (record/get types 'loan)
       revised (record/with loan 'pin (record/with (record/get loan 'pin) 'definition_ref
                 'cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000021))
       replaces (record/create 'loan (cwp/revision-ref loan) 'book (cwp/revision-ref book))
       next (record/with publication 'replaces replaces
              'types (record/with types 'loan revised 'book (record/with book 'pin later)))
       upgrade (cwp/compile--entity authored next
                 (function (owner key purpose)
                   (unless (= purpose 'revision) (error 'unexpected-allocation))
                   (record/get '((title "01940000-0000-7000-8000-000000000024")
                                 (holder "01940000-0000-7000-8000-000000000025")
                                 (sponsor "01940000-0000-7000-8000-000000000026")) key))
                 schema)
       previous (cwp/published-relationship definition 'title)
       current (first (record/get upgrade 'relationships)))
  (list (= (cwp/logical-ref previous) (cwp/logical-ref current))
        (not (= (cwp/revision-ref previous) (cwp/revision-ref current)))
        (= (record/get current 'from) (record/get later 'definition_ref))
        (= (record/get current 'to) (cwp/revision-ref revised))
        (= previous (cwp/pinned-relationship upgrade (cwp/revision-ref previous)))
        (= current (cwp/pinned-relationship upgrade (cwp/revision-ref current)))))
=> (t t t t t t)
```
