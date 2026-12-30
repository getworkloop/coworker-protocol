# Check entity expressions

Run these examples with `coworkers/bin/rbel test --dir areas/cwr
entity-expression-types entity-expression-relationships entity-derived-access
entity-derived-reads entity-expression-pins entity-derived-collection`.

## Validate before evaluation

A mutation reads its actor from the session. The input cannot override
that actor. The type checker verifies both the target kind and the enum
literal, even when an earlier condition would stop execution.

```rbel example=entity-expression-types
(do
  (require "entity-expressions.rbel.md")
  (set fields '((status (enum ready done)))
       inputs '((to (ref person)) (project (ref group)))
       guard '(and (= status (constant ready)) (participant? (input to)))
       allow '(can-append? actor (input project) backlog))
  (define-function check (form kind)
    (try reason (cwp/check--expression form fields inputs kind
                  (function (ref) (= ref '(ref person))))
         reason t))
  (list (check guard 'boolean) (check allow 'boolean)
        (check 'actor '(ref person)) (check '(constant done) (record/get fields 'status))
        (check '(input to) '(optional (ref person)))))
=> (t t t t t)

(map '(actor (input missing) (participant? (input project)) (= status (constant typo))
       (and (= status (constant ready)) status) (can-append? (input to) (input project) backlog)
       (eval status) (= status) (constant arbitrary))
  (function (form) (check form 'boolean)))
=> (invalid-entity-expression invalid-entity-expression invalid-entity-expression
    invalid-entity-expression invalid-entity-expression invalid-entity-expression
    invalid-entity-expression invalid-entity-expression invalid-entity-expression)

(do
  (define-function run (form state)
    (cwr/evaluate--expression form (record/create 'status state)
      '((actor pat) (to sam) (project release)) 'lee
      (function (ref) (= ref 'sam))
      (function (actor ref field) (= (list actor ref field) '(lee release backlog)))))
  (list (run allow 'ready) (run guard 'ready) (run guard 'done)
        (run 'actor 'ready) (run '(input to) 'ready)
        (try reason (run '(eval status) 'ready) reason 'unexpected)))
=> (t t nil lee sam invalid-entity-expression)
```

## Check committed relationship targets

The relationship environment contains participant reference kinds.
A forged input with the same name cannot replace the committed target.
An absent optional relationship does not identify a participant.

```rbel example=entity-expression-relationships
(do
  (require "entity-expressions.rbel.md")
  (set links '((editor (ref person)) (reviewer (optional (ref person))))
       form '(and (= actor editor) (participant? reviewer)))
  (define-function admitted (row)
    (cwr/evaluate--expression form row '((editor lee) (reviewer pat)) 'lee
      (function (person) (= person 'pat)) nil))
  (list (cwp/check--expression form links nil 'boolean (function (kind) (= kind '(ref person))))
        (admitted '((editor lee) (reviewer pat)))
        (admitted '((editor sam) (reviewer pat)))
        (admitted '((editor lee)))))
=> (t t nil nil)
```

## Hide derived values with their sources

The first field depends on the second. A reader must see both fields and
their shared source. Neither a stored copy nor a constant can bypass the
visibility check.

```rbel example=entity-derived-access
(do
  (require "entity-expressions.rbel.md")
  (set fields '((status (enum ready done)))
       derived '((closed? ((type boolean) (value (= pending? (constant nil)))))
                  (pending? ((type boolean) (value (!= status (constant done)))))))
  (define-function project (hidden)
    (cwr/project--derived fields derived
      (if (= hidden 'status) '((closed? t)) '((status done) (pending? t)))
      (function (key) (not (= hidden key)))))
  (map '(nil status pending? closed?) project))
=> (((status done) (closed? t) (pending? nil)) nil ((status done)) ((status done) (pending? nil)))

(cwr/project--derived fields derived nil (function (key) t))
=> nil

(do
  (define-function optional-view (allowed)
    (cwr/project--derived '((owner (optional (ref person))) (paid boolean))
      '((vacant? ((type boolean) (value (= owner (constant nil))))))
      '((paid nil)) (function (key) (contains? allowed key))))
  (map '((paid owner vacant?) (paid vacant?) (owner) nil) optional-view))
=> (((paid nil) (owner nil) (vacant? t)) ((paid nil)) ((owner nil)) nil)

(map '(((first? ((type boolean) (value second?))) (second? ((type boolean) (value first?))))
       ((bad ((type boolean) (value missing))))
       ((bad ((type boolean) (value (= actor actor)))))
       ((status ((type boolean) (value (constant t)))))
       ((bad ((type boolean) (value (input value))))))
  (function (spec) (try reason (cwp/check--derived fields spec) reason 'unexpected)))
=> (cyclic-derived-field invalid-entity-expression invalid-entity-expression
    invalid-entity-expression invalid-entity-expression)
```

## Read a changing row

A graph stores the phase and the owner. Both the checked query and the
resource read derive the flag at the selected checkpoint. Only the owner
can see the phase. When ownership changes, even the historical flag
disappears for the former owner.

```rbel example=entity-derived-reads
(do
  (require "entity-query.rbel.md")
  (set graph (cwr/initialize--graph
               '((ref local) (runtime_ref here) (bindings ((lee app)))
                 (grants ((edit lee (define-entities write-entities read-resource))))))
       session (cwr/open--session graph 'lee)
       pin 'cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0
       schema '((types ((release ((publisher local)
                 (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913)
                       (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0)))
                 (fields ((phase symbol) (owner symbol)))
                 (policy ((read readers) (fields ((phase (owner))))))
                 (derived ((open? ((type boolean) (value (!= phase (constant shipped)))))))))))
                (relationships nil)))
  (define-function flag ()
    (cwr/execute--entity-query session '(edit)
      (list 'entity-query '(id integer) (list pin '(open? boolean))) '((id 7))))
  (cwr/define--entities session schema '(edit))
  (cwr/commit--entities graph '(((local release 7) ((phase ready) (owner lee)) (lee))))
  (flag))
=> ((open? t))

(do
  (cwr/commit--entities graph '(((local release 7) ((phase shipped) (owner lee)) (lee))))
  (list (flag)
        (record/get (cwr/read--resource-version session '(local release 7) 2 '(edit)) 'data)
        (cwr/read--resource session '(local release 7) '(edit))))
=> (((open? nil)) ((phase ready) (owner lee) (open? t)) ((phase shipped) (owner lee) (open? nil)))

(do
  (cwr/commit--entities graph '(((local release 7) ((phase shipped) (owner sam)) (lee))))
  (list (flag)
        (record/get (cwr/read--resource-version session '(local release 7) 2 '(edit)) 'data)
        (cwr/read--resource session '(local release 7) '(edit))))
=> (nil ((owner lee)) ((owner sam)))
```

## Select a published relationship

An editor can see whether a proof has a reviewer. The reviewer may see
the title. Even though the reviewer has a rule for the derived flag,
the source relationship is private. The publisher allocates identities
from a saved pool keyed by name. The authored proof supplies no pins.

```rbel example=entity-expression-pins
(do
  (require "~@/areas/cwp/compile-entity.rbel.md")
  (require "entity-query.rbel.md")
  (set proof
    '((name ~proof) (fields ((title text)))
      (relationships ((editor (one ~person)) (reviewer (optional-one ~person))))
      (derived ((vacant? ((type boolean) (value (= reviewer (constant nil)))))))
      (read-policy ((allow (editor reviewer))
                    (fields (((title vacant?) (editor reviewer))))
                    (links ((editor (editor)) (reviewer (editor)))))))
    publication
    '((types
       ((proof ((publisher press)
                (pin ((type_ref cwp://01940000-0000-7000-8000-000000000001)
                      (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011)))))
        (person ((publisher press) (fields nil) (participant t)
                 (pin ((type_ref cwp://01940000-0000-7000-8000-000000000002)
                       (definition_ref cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012))))))))
    pool '((editor ((logical "01940000-0000-7000-8000-000000000003")
                    (revision "01940000-0000-7000-8000-000000000013")))
           (reviewer ((logical "01940000-0000-7000-8000-000000000004")
                      (revision "01940000-0000-7000-8000-000000000014"))))
    schema (cwp/compile--entity proof publication
             (function (owner key purpose) (record/get (record/get pool key) purpose)))
    definition (record/get (record/get schema 'types) 'proof)
    pin (cwp/revision-ref definition)
    person (cwp/revision-ref (record/get (record/get schema 'types) 'person))
    editor (cwp/revision-ref (cwp/published-relationship definition 'editor))
    reviewer (cwp/revision-ref (cwp/published-relationship definition 'reviewer))
    graph (cwr/initialize--graph
            '((ref local) (runtime_ref here) (bindings ((lee app) (pat app)))
              (grants ((inspect lee (read-resource define-entities)) (review pat (read-resource))))) schema)
    lee (cwr/open--session graph 'lee) pat (cwr/open--session graph 'pat))
  (define-function select-proof (session grant column)
    (cwr/execute--entity-query session (list grant)
      (list 'entity-query '(id integer)
            (list pin column '(vacant? boolean) '(title text))) '((id 7))))
  (set column (list 'reviewer (list 'optional-one person) reviewer))
  (cwr/commit--entities graph '(((local proof 7) ((title "Draft") (editor lee)) (lee))))
  (select-proof lee 'inspect column))
=> ((reviewer nil) (vacant? t) (title "Draft"))

(do
  (cwr/commit--entities graph
    '(((local proof 7) ((title "Draft") (editor lee) (reviewer pat)) (lee pat))))
  (list (select-proof lee 'inspect column) (select-proof pat 'review column)))
=> (((reviewer pat) (vacant? nil) (title "Draft")) ((title "Draft")))

(list (try reason (select-proof lee 'inspect (list 'reviewer (list 'optional-one person) editor))
           reason 'unexpected)
      (try reason (select-proof lee 'inspect (list 'reviewer 'inverse-one reviewer nil (list person)))
           reason 'unexpected))
=> (incompatible-query-link incompatible-query-link)

; After a new owner publication the saved query keeps its original
; revision. Substituting the newer relationship pin must fail.
(do
  (set metadata (record/get (record/get publication 'types) 'proof)
       replaces (record/create 'proof pin)
       next-pin (record/with (record/get metadata 'pin) 'definition_ref
                  'cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000021)
       next-types (record/with (record/get publication 'types) 'proof (record/with metadata 'pin next-pin))
       later (cwp/compile--entity proof (record/with publication 'types next-types 'replaces replaces)
               (function (owner key purpose)
                 (unless (= purpose 'revision) (error 'unexpected-allocation))
                 (record/get '((editor "01940000-0000-7000-8000-000000000023")
                               (reviewer "01940000-0000-7000-8000-000000000024")) key))
               schema)
       newer (cwp/published-relationship (record/get (record/get later 'types) 'proof) 'reviewer))
  (cwr/define--entities lee (record/with later 'replaces replaces) '(inspect))
  (list (select-proof lee 'inspect column)
        (try reason
          (select-proof lee 'inspect (list 'reviewer (list 'optional-one person) (cwp/revision-ref newer)))
          reason 'unexpected)))
=> (((reviewer pat) (vacant? nil) (title "Draft")) incompatible-query-link)
```

## Count across a collection

A folder counts the unfinished folders inside it. Both readers can see
the parent. One child is private to Lee. Pat must receive no count,
even though that child would add zero. A change to the public child
changes the current count without rewriting the parent.

```rbel example=entity-derived-collection
(do
  (require "~@/areas/cwp/compile-entity.rbel.md")
  (require "entity-query.rbel.md")
  (set publication
    '((types ((folder ((publisher files)
              (pin ((type_ref cwp://01940000-0000-7000-8000-000000000001)
                    (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011))))))))
    folder '((name ~folder) (fields ((phase symbol)))
             (relationships ((parent (optional-one ~folder) (inverse (ordered-many children)))))
             (derived ((open? ((type boolean) (value (!= phase (constant closed)))))
                       (remaining ((type integer) (value (count (filter children open?))))))))
    allocate (function (owner key purpose)
               (record/get '((logical "01940000-0000-7000-8000-000000000002")
                             (revision "01940000-0000-7000-8000-000000000012")) purpose))
    schema (cwp/compile--entity folder publication allocate)
    graph (cwr/initialize--graph
            '((ref local) (runtime_ref here) (bindings ((lee app) (pat app)))
              (grants ((inspect lee (read-resource)) (review pat (read-resource))))) schema)
    lee (cwr/open--session graph 'lee) pat (cwr/open--session graph 'pat)
    root '(local folder 1))
  (cwr/commit--entities graph
    '(((local folder 1) ((phase active) (children nil)) (lee pat))))
  (get 'remaining (cwr/read--resource pat root '(review))))
=> (remaining 0)

(do
  (cwr/commit--entities graph
    '(((local folder 1) ((phase active) (children ((local folder 2) (local folder 3)))) (lee pat))
      ((local folder 2) ((phase active) (parent (local folder 1))) (lee pat))
      ((local folder 3) ((phase closed) (parent (local folder 1))) (lee))))
  (list (get 'remaining (cwr/read--resource lee root '(inspect)))
        (get 'remaining (cwr/read--resource pat root '(review)))))
=> ((remaining 1) nil)

(do
  (cwr/commit--entities graph
    '(((local folder 2) ((phase closed) (parent (local folder 1))) (lee pat))))
  (list (get 'remaining (record/get (cwr/read--resource-version lee root 2 '(inspect)) 'data))
        (get 'remaining (cwr/read--resource lee root '(inspect)))
        (get 'remaining (cwr/read--resource pat root '(review)))))
=> ((remaining 1) (remaining 0) nil)

; Reject a non-boolean predicate, an undeclared direction and a dependency
; cycle that crosses the relationship and returns through a local field.
(do
  (define-function reject (key form)
    (with (fields (record/get folder 'derived)
           spec (record/with (record/get fields key) 'value form)
           changed (record/with folder 'derived (record/with fields key spec)))
      (try reason (cwp/compile--entity changed publication allocate) reason 'unexpected)))
  (list (reject 'remaining '(count (filter children phase)))
        (reject 'remaining '(count (filter parent open?)))
        (reject 'open? '(!= remaining (constant 0)))))
=> (invalid-entity-expression invalid-entity-expression cyclic-derived-field)
```
