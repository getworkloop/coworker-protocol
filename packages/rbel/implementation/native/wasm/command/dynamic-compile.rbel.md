# Putting source chunks back together

The compiler stores source in a tree of short strings. Joining the leaves from left to right recovers the original text.

```rbel code
; A standalone Bel program may install new meanings for fn, def, and mac.
; Its bindings are runtime values. Compile the evaluator into the emitted
; Wasm module and keep source forms in that instance, in declaration order.
; Ordinary linked modules take the direct compiler path.
(def dc-source-text (tree tail)
  (if (id (type (car tree)) 'char) (n-append tree tail)
    (dc-source-text (car tree) (dc-source-text (cdr tree) tail))))
(def dc-read-units (units seen)
  (if units
    (let unit (car units)
      (if (mod-unit-valid unit)
        (if (sc-member (car unit) seen) (mod-fail (mod-unknown) "duplicate source unit" (car unit))
          (let rows (mod-read-unit unit)
            (join (sc-l3 unit rows (dc-unit-kind rows nil nil))
              (dc-read-units (cdr units) (join (car unit) seen)))))
        (mod-fail (mod-unknown) "invalid source unit" nil))) nil))
(def dc-world-graph (records found)
  (if records
    (let kind (sc-third (car records))
      (if (id kind 'module) nil
        (dc-world-graph (cdr records) (if (id kind 'world) t found)))) found))
(def dc-unit-infos (records dynamic)
  (if records
    (let unit (car (car records))
      (let rows (sc-second (car records))
        (join (if dynamic
          (sc-l6 (car unit) (sc-second unit) nil (mod-scan-rows rows) nil (dc-body-rows rows nil))
          (mx-unit-info unit rows))
          (dc-unit-infos (cdr records) dynamic)))) nil))
(def dc-example-form (row info origin)
  (let source (mod-read-example (mod-fourth row) origin)
    (if (mx-info-ctx info) (mx-example source info origin) source)))
(def dc-example-world (rows units staged)
  (if rows
    (let row (car rows)
      (if (mod-example-valid row)
        (let unit (mod-info (car row) units)
          (if unit
            (if (if (if staged (mx-info-ctx unit) t)
                  (let origin (mod-origin (mod-second unit) (mod-second row) (mod-third row))
                    (dc-runtime-expression (dc-example-form row unit origin) nil (mx-info-ctx unit))) nil)
              t (dc-example-world (cdr rows) units staged))
            (mod-fail (mod-unknown) "example owner is absent" (car row))))
        (mod-fail (mod-unknown) "invalid example metadata/source" nil))) nil))
(def dc-select-world (records bundle checking)
  (if (dc-world-graph records nil) t
    (if checking (dc-world-graph records t) nil)
      (dc-example-world (mod-fifth bundle) (mod-third bundle) nil) nil))
(def dc-expanded-world (infos)
  (if infos
    (let info (car infos)
      (if (if (mx-info-ctx info) (dc-unit-kind (mod-sixth info) nil (mx-info-ctx info)) nil) t
        (dc-expanded-world (cdr infos)))) nil))
(def dc-compile-world (bundle infos checking)
  (if (mod-graph-valid bundle infos)
    (let roots (mod-second bundle)
      (let ordered (dc-order roots infos (mod-fourth bundle) (sc-l2 nil nil))
        (dc-compile bundle infos (sc-reverse (sc-second ordered) nil)
          (dc-root-entry roots infos) checking))) nil))
(def dc-dispatch (bundle checking)
  (if (mod-bundle-valid bundle)
    (let records (dc-read-units (mod-third bundle) nil)
      (if (dc-select-world records bundle checking)
        (dc-compile-world bundle (dc-unit-infos records t) checking)
        (let infos (dc-unit-infos records nil)
          ; A staged macro can synthesize special forms absent from its source.
          ; Keep the already-expanded definitions and their unit-local contexts.
          (if (if (dc-world-graph records t)
                (if (dc-expanded-world infos) t
                  (if checking (dc-example-world (mod-fifth bundle) infos t) nil)) nil)
            (dc-compile-world bundle infos checking)
            (mod-compile-linked bundle (mod-link-infos bundle infos checking) checking))))) nil))
(def dc-pattern (params)
  (if (mx-pair params)
    (if (id (car params) 't) t (mx-pair (car params)) t (dc-pattern (cdr params))) nil))
(def dc-lambda-world (params body bound ctx)
  (if (dc-pattern params) t
    (dc-runtime-body body (mx-params params bound) ctx)))
(def dc-template-world (x bound nesting ctx)
  (if (mx-pair x)
    (if (id (car x) 'bquote) (dc-template-world (sc-second x) bound (join t nesting) ctx)
        (sc-member (car x) '(comma comma-at))
          (if nesting (dc-template-world (sc-second x) bound (cdr nesting) ctx)
            (dc-runtime-expression (sc-second x) bound ctx))
        (dc-template-world (car x) bound nesting ctx) t
        (dc-template-world (cdr x) bound nesting ctx)) nil))
(def dc-runtime-expression (x bound ctx)
  (if (mx-pair x)
    (let op (car x)
      (if (id op 'quote) nil
          (id op 'lit) (id (sc-integer x) nil)
          (id op 'bquote) (dc-template-world (sc-second x) bound nil ctx)
          (id op 'fn) (dc-lambda-world (sc-second x) (cdr (cdr x)) bound ctx)
          (id op 'let) (if (mx-pair (sc-second x)) t
            (dc-runtime-expression (sc-third x) bound ctx) t
            (dc-runtime-body (cdr (cdr (cdr x))) (join (sc-second x) bound) ctx))
          (if (id op 'try) (sc-three (sc-third x)) nil)
            (if (dc-runtime-expression (sc-second x) bound ctx) t
              (dc-runtime-expression (sc-third (sc-third x)) (join (sc-second (sc-third x)) bound) ctx))
          (sc-member op '(dyn after ccc where thread set macro))
            (if (sc-member op bound) (dc-runtime-body (cdr x) bound ctx) t)
          ; Static quasiquote uses primitive literals as operators. In data
          ; positions Bel code can inspect the same literal's pair structure.
          (if ctx (mod-literal-primitive op) nil) (dc-runtime-body (cdr x) bound ctx)
          (if ctx (mx-macro op bound ctx) nil) (dc-runtime-body (cdr x) bound ctx)
          (dc-runtime-body x bound ctx)))
    (if (sc-member x '(scope globe ops cls stat rdb wrb)) (id (sc-member x bound) nil)
      (if ctx (mx-macro x bound ctx) nil))))
(def dc-runtime-body (xs bound ctx)
  (if (mx-pair xs)
    (if (dc-runtime-expression (car xs) bound ctx) t (dc-runtime-body (cdr xs) bound ctx)) nil))
(def dc-unit-kind (rows found ctx)
  (if rows
    (let form (car (car rows))
      (if (mx-pair form)
        (if (sc-member (car form) '(module export string code)) 'module
          (id (car form) 'import) (dc-unit-kind (cdr rows) found ctx)
          (dc-unit-kind (cdr rows)
            (if found t
                (id (car form) 'mac) (if (sc-member (sc-second form) '(fn def mac let do set bquote)) t
                  (dc-runtime-body (cdr (cdr (cdr form))) (mx-params (sc-third form) nil) ctx))
                (id (car form) 'def) (dc-lambda-world (sc-third form) (cdr (cdr (cdr form))) nil ctx)
                t) ctx))
        (dc-unit-kind (cdr rows) t ctx))) (if found 'world nil)))
(def dc-body-rows (rows out)
  (if rows
    (let form (car (car rows))
      (dc-body-rows (cdr rows)
        (if (if (mx-pair form) (id (car form) 'import) nil) out (join (car rows) out))))
    (sc-reverse out nil)))
(def dc-dependencies (imports owner edges)
  (if imports
    (join (mod-third (mod-edge owner (car (car imports)) edges))
      (dc-dependencies (cdr imports) owner edges)) nil))
; Graph validation has already excluded cycles and checked each authored edge.
; Emit each unit once, after its imports, preserving authored order for siblings.
; State holds initialized unit ids and the reversed rows accumulated so far.
(def dc-order (ids infos edges state)
  (if ids
    (let owner (car ids)
      (if (sc-member owner (car state)) (dc-order (cdr ids) infos edges state)
        (let info (mod-info owner infos)
          (let previous (dc-order (dc-dependencies (mod-fourth info) owner edges) infos edges state)
            (dc-order (cdr ids) infos edges
              (sc-l2 (join owner (car previous)) (sc-reverse (if (mx-info-ctx info) (dc-body-rows (mx-info-rows info) nil) (mod-sixth info))
                              (sc-second previous))))))))
    state))
(def dc-root-entry (roots infos)
  (if roots
    (let name (dc-first-definition (mod-sixth (mod-info (car roots) infos)))
      (if name name (dc-root-entry (cdr roots) infos))) nil))
(def dc-first-definition (rows)
  (if rows
    (let form (car (car rows))
      (if (if (id (type form) 'pair) (id (car form) 'def) nil)
        (sc-second form) (dc-first-definition (cdr rows)))) nil))
(def dc-quoted (value) (sc-l2 'quote value))
(def dc-load-name (ordinal) (sym (n-append "bw-load-" ordinal)))
; Use a separate definition per source form. Each evaluation keeps its
; original location and can tail-call the next one on the Wasm trampoline.
(def dc-loaders (rows ordinal out)
  (if rows
    (let expression (sc-l4 'bf-run-eval (dc-datum-code (car (car rows))) nil 'ctx)
      (let body (if (cdr rows)
                  (sc-l3 'do expression (sc-l2 (dc-load-name (sc-increment ordinal)) 'ctx))
                  expression)
        (dc-loaders (cdr rows) (sc-increment ordinal)
          (join (sc-l4 'def (dc-load-name ordinal) '(ctx) body) out))))
    (sc-reverse out nil)))
(def dc-state-form ()
  (sc-l4 'def 'bw-instance nil
    (sc-l4 'let 'slot '(quote (nil))
      (sc-l4 'if '(car slot) '(car slot)
        ; Last top-level value is retained for expression-only programs.
        ; Publish the world only after every initialization form succeeds.
        (sc-l4 'let 'ctx
          (sc-l2 'bw-context (sc-l4 'bw-character-table (dc-quoted (dc-characters)) "00000000" nil))
          '(xar slot (join ctx (bw-load-0 ctx))))))))
(def dc-entry (name)
  (if name
    (sc-l4 'def 'bw-entry 'args
      (sc-l4 'let 'ctx '(car (bw-instance))
        (sc-l5 'bf-run-call (sc-l5 'mx-lookup (dc-quoted name) nil 'ctx t) 'args nil 'ctx)))
    '(def bw-entry args (cdr (bw-instance)))))
(def dc-examples (rows infos ordinal)
  (if rows
    (let row (car rows)
      (if (mod-example-valid row)
        (let info (mod-info (car row) infos)
          (if info
            (let origin (mod-origin (mod-second info) (mod-second row) (mod-third row))
              (join (let expression (sc-l4 'bf-run-eval (dc-datum-code (dc-example-form row info origin))
                                      nil '(car (bw-instance)))
                      (mod-test-row row (sym (n-append "mod-example-" ordinal))
                        (if (id (mod-sixth row) 'show) expression
                          (sc-l3 'rbel-internal-equal expression
                            (dc-datum-code (mod-read-example (mod-fifth row) origin)))) t))
                (dc-examples (cdr rows) infos (sc-increment ordinal))))
            (mod-fail (mod-unknown) "example owner is absent" (car row))))
        (mod-fail (mod-unknown) "invalid example metadata/source" nil))) nil))
; Inline the private accessors of the embedded runtime, which run on every
; machine transition. The generated primitive expressions evaluate each
; operand exactly once and in the original left-to-right order.
(def dc-inline-cdrs (form count)
  (if count (dc-inline-cdrs (sc-l2 'cdr form) (cdr count)) (sc-l2 'car form)))
(def dc-inline-list (args)
  (if args (sc-l3 'join (car args) (dc-inline-list (cdr args))) nil))
(def dc-inline-call (op args bound)
  (if (sc-member op bound) (join op args)
      (if (id op 'mx-list) (id (sc-member 'join bound) nil) nil) (dc-inline-list args)
      (sc-one args)
        (if (if (id op 'mx-pair) (if (sc-member 'id bound) nil (id (sc-member 'type bound) nil)) nil)
              (sc-l3 'id (sc-l2 'type (car args)) '(quote pair))
            (if (sc-member 'car bound) t (sc-member 'cdr bound)) (join op args)
            (id op 'mx-second) (dc-inline-cdrs (car args) '(t))
            (id op 'mx-third) (dc-inline-cdrs (car args) '(t t))
            (id op 'mx-fourth) (dc-inline-cdrs (car args) '(t t t))
            (id op 'mx-fifth) (dc-inline-cdrs (car args) '(t t t t))
            (join op args))
      (join op args)))
(def dc-inline-many (forms bound)
  (if forms (join (dc-inline-expr (car forms) bound) (dc-inline-many (cdr forms) bound)) nil))
(def dc-inline-expr (form bound)
  (if (id (type form) 'pair)
    (let op (car form)
      (if (sc-member op '(quote lit)) form
          (id (type op) 'char) form
          (sc-member op '(def fn))
            (let spec (if (id op 'def) (cdr form) form)
              (let params (sc-second spec)
                (let rest (join params (dc-inline-many (cdr (cdr spec))
                                        (sc-append (sc-param-names params) bound)))
                  (join op (if (id op 'def) (join (car spec) rest) rest)))))
          (id op 'let)
            (join op (join (sc-second form) (join (dc-inline-expr (sc-third form) bound)
              (dc-inline-many (cdr (cdr (cdr form))) (join (sc-second form) bound)))))
          (id op 'try)
            (let handler (sc-third form)
              (sc-l3 'try (dc-inline-expr (sc-second form) bound)
                (sc-l3 'catch (sc-second handler)
                  (dc-inline-expr (sc-third handler) (join (sc-second handler) bound)))))
          (dc-inline-call (dc-inline-expr op bound) (dc-inline-many (cdr form) bound) bound))) form))

; Hosts exchange bits with a named file in this instance through ordinary
; rooted calls. File names and streams in the program share this filesystem.
(def dc-file-export (label function)
  (sc-l5 "(func (export \"" label "\") (param $args i32)(result i32)(call $invoke-value "
    (sc-function-value function) " (local.get $args)))"))
(def dc-file-exports ()
  (sc-l4 (dc-file-export "file_get" 'bw-file-get) (dc-file-export "file_put" 'bw-file-put)
    (dc-file-export "repl_eval" 'bw-repl-eval) ""))
; Use the evaluator's already-rooted literal. The symbol table and source
; positions can differ between emitted modules.
(def dc-argument-symbol (name literals)
  (if literals
    (if (id name (cdr (car literals)))
      (sc-l5 "(func $argument-" (nom name) " (result i32)" (sc-global (car (car literals))) ")")
      (dc-argument-symbol name (cdr literals)))
    (sc-reject)))
(def dc-world-step (d forms identity)
  (let step (if (sc-member (car d) '(u-mx-binding u-bw-global u-bf-arguments u-bf-bind u-bf-evaluate))
              (sc-step-layout d forms identity (sc-descriptor-layout d) "slow-")
              (sc-step-forms d forms identity))
    (if (id (car d) 'u-bw-live-symbols)
          (sc-l4 step "(func $live-symbols (result i32)"
            (sc-global (car (car (sc-literals (sc-third d) (sc-descriptor-path d))))) ")")
        (id (car d) 'u-bf-arguments)
          (sc-l2 step (dc-argument-symbol 'quote (sc-literals (sc-third d) (sc-descriptor-path d))))
        (id (car d) 'u-mx-tag)
          (sc-l2 step (dc-argument-symbol 'lit (sc-literals (sc-third d) (sc-descriptor-path d))))
        (id (car d) 'u-mx-uvar)
          (sc-l2 step (dc-argument-symbol 'vmark (sc-literals (sc-third d) (sc-descriptor-path d))))
        (id (car d) 'u-bf-atom)
          (let literals (sc-literals (sc-third d) (sc-descriptor-path d))
            (sc-l3 step (dc-argument-symbol 'o literals) (dc-argument-symbol 'apply literals)))
        step)))
(def dc-compile-forms (forms origins rows)
  (sc-compile-steps forms origins (sc-l4 (dc-file-exports) (dc-binding-runtime) (dc-argument-runtime) (dc-live-runtime rows)) nil dc-world-step "20480"))
(def dc-compile (bundle infos rows entry checking)
  (let library (dc-inline-many (mx-dynamic-library) nil)
    (let forms (join (dc-entry entry)
                 (join (dc-state-form) (n-append library (dc-loaders rows "0" nil))))
      (let origins (join (mod-unknown) (join (mod-unknown)
                     (n-append (sc-default-origins library) (dc-origins rows nil))))
        (if checking
          (if (mod-fifth bundle)
            (dc-compile-forms
              (rbel-test-module forms (dc-examples (mod-fifth bundle) infos "0"))
              (rbel-test-origins origins bundle) rows)
            (mod-fail (mod-unknown) "check requires examples" nil))
          (dc-compile-forms forms origins rows))))))
(def dc-origins (rows out)
  (if rows (dc-origins (cdr rows) (join (mod-second (car rows)) out))
    (sc-reverse out nil)))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(dc-source-text '("ab" . "cd") nil)
=>
"abcd"
```
