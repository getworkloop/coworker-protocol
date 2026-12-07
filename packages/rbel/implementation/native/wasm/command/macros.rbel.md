# Finding templates in macro source

A backquote in executable source needs expansion. A backquote inside quoted data remains data.

```rbel code
; Static macro calls are resolved before the linker collects binding sites.
; Expansion sees raw operands and returns ordinary source in the caller's scope.
; A macro and the ordinary helpers it executes are registered in source order.
(def mx-static-host (op args env ctx fuel)
  (if (id op 'mx-unbound) (err (car args))
    (err op)))
(def mx-static-ctx (bindings)
  (mx-list (join nil bindings) mx-static-host nil))
(def mx-has-template (x)
  (if (mx-pair x)
    (if (mx-member (car x) '(quote lit)) nil
        (id (car x) 'bquote) t
        (mx-string x) nil
        (mx-has-template (car x)) t
        (mx-has-template-tail (cdr x))) nil))
(def mx-has-template-tail (xs)
  (if (mx-pair xs)
    (if (mx-has-template (car xs)) t (mx-has-template-tail (cdr xs))) nil))
(def mx-has-meta (rows)
  (if rows
    (let form (car (car rows))
      (if (if (mx-pair form) (id (car form) 'mac) nil) t
          (mx-has-template form) t
          (mx-has-meta (cdr rows))))
    nil))
; Compile a quasiquoted template to ordinary expression code. Fold a pair of
; constants so entirely literal branches retain the normal quoted-data shape.
(def mx-qq-pair (head tail)
  (if (if (mx-pair head) (id (car head) 'quote) nil)
    (if (if (mx-pair tail) (id (car tail) 'quote) nil)
      (mx-list 'quote (join (mx-second head) (mx-second tail)))
      (mx-list '(lit prim join) head tail))
    (mx-list '(lit prim join) head tail)))
(def mx-qq-wrap (tag value)
  (mx-qq-pair (mx-list 'quote tag) (mx-qq-pair value (mx-list 'quote nil))))
(def mx-qq-code (x nesting)
  (if (mx-pair x)
    (if (id (car x) 'bquote)
          (mx-qq-wrap 'bquote (mx-qq-code (mx-unary-form x) (join t nesting)))
        (mx-member (car x) '(comma comma-at))
          (let inner (mx-unary-form x)
            (if nesting
              (if (if (cdr nesting) nil (mx-splice inner))
                (mx-qq-pair (mx-list 'quote (car x)) (mx-unary-form inner))
                (mx-qq-wrap (car x) (mx-qq-code inner (cdr nesting))))
              (if (id (car x) 'comma) inner (err 'splice-outside-list))))
        (let tail (if (if nesting nil (mx-splice (cdr x)))
                      (mx-list '(fn (xs) (if ((lit prim id) ((lit prim type) xs) 'pair)
                           (if ((lit prim cdr) xs) ((lit prim err) 'splice-tail-requires-one-item)
                             ((lit prim car) xs))
                           ((lit prim err) 'splice-tail-requires-one-item)))
                        (mx-unary-form (cdr x)))
                      (mx-qq-code (cdr x) nesting))
          (if (if nesting nil (mx-splice (car x)))
            (mx-list '(fn (copy xs tail) (copy copy xs tail))
              '(fn (self xs tail)
                 (if xs ((lit prim join) ((lit prim car) xs) (self self ((lit prim cdr) xs) tail)) tail))
              (mx-unary-form (car x)) tail)
            (mx-qq-pair (mx-qq-code (car x) nesting) tail))))
    (mx-list 'quote x)))
(def mx-params (params bound)
  (if (mx-pair params) (mx-params (cdr params) (join (car params) bound))
    (if params (join params bound) bound)))
(def mx-expand-list (xs bound ctx fuel)
  (if (mx-pair xs)
    (join (mx-expand (car xs) bound ctx fuel) (mx-expand-list (cdr xs) bound ctx fuel))
    xs))
(def mx-macro (name bound ctx)
  (if (if (id (type name) 'symbol) (if (mx-member name bound) nil t) nil)
    (let binding (mx-assoc name (mx-globals ctx))
      (if (mx-tag (cdr binding) 'mac) (mx-third (cdr binding)) nil))
    nil))
(def mx-expand (form bound ctx fuel)
  (if (mx-pair form)
    (let op (car form)
      (if (mx-member op '(quote lit)) form
          (sc-chars form) form
          (let expander (mx-macro op bound ctx)
            (if expander
              (mx-expand (mx-call expander (cdr form) nil ctx (mx-next fuel)) bound ctx (mx-next fuel))
              (if (id op 'bquote) (if (mx-member op bound) nil (id (mx-assoc op (mx-globals ctx)) nil)) nil)
                (mx-expand (mx-qq-code (mx-unary-form form) nil) bound ctx (mx-next fuel))
              (id op 'fn)
                (join 'fn (join (mx-second form)
                  (mx-expand-list (cdr (cdr form)) (mx-params (mx-second form) bound) ctx fuel)))
              (id op 'let)
                (join 'let (join (mx-second form) (join (mx-expand (mx-third form) bound ctx fuel)
                  (mx-expand-list (cdr (cdr (cdr form))) (join (mx-second form) bound) ctx fuel))))
              (id op 'try)
                (if (if (sc-three form) (sc-three (mx-third form)) nil)
                  (let handler (mx-third form)
                    (mx-list 'try (mx-expand (mx-second form) bound ctx fuel)
                      (mx-list (car handler) (mx-second handler)
                        (mx-expand (mx-third handler) (join (mx-second handler) bound) ctx fuel))))
                  form)
              (mx-expand-list form bound ctx fuel))))) form))
(def mx-located-expand (form bound ctx origin)
  (try (mx-expand form bound ctx (mx-fuel))
    (catch problem (mod-fail origin "macro expansion failed" problem))))
(def mx-unit-info (unit rows)
  (if (mx-has-meta rows) (mx-stage unit rows nil nil nil)
    (mod-info-start unit rows)))
(def mx-stage (unit rows bindings macros out)
  (if rows
    (let row (car rows)
      (let form (car row)
        (if (if (mx-pair form) (mx-member (car form) '(def mac)) nil)
          (mx-stage-definition unit (cdr rows) row form bindings macros out)
          (if (if (mx-pair form) (id (car form) 'code) nil)
            (let expanded (mx-located-expand (mx-third form) nil (mx-static-ctx bindings) (mx-second row))
              (mx-stage unit (cdr rows) bindings macros
                (join (mx-list (mx-list 'code (mx-second form) expanded) (mx-second row)) out)))
            (mx-stage unit (cdr rows) bindings macros (join row out))))))
    (let emitted (mx-reverse out nil)
      (mx-append (mod-info-start unit emitted) (mx-list (mx-static-ctx bindings) emitted)))))
(def mx-stage-definition (unit rows row form bindings macros out)
  (let name (mx-second form)
    (let origin (mx-second row)
      (if (mod-at-least form '(t t t t))
        (if (mod-binding name)
          (if (mx-assoc name bindings)
            (mod-fail origin "duplicate definition" name)
            (let params (mx-third form)
              (let body (cdr (cdr (cdr form)))
                (let closure (mx-closure params body nil)
                  (if (id (car form) 'mac)
                    (mx-stage unit rows
                      (join (join name (mx-list 'lit 'mac closure)) bindings) t (join row out))
                    (let expanded
                      (if (if macros t (mx-has-template form)) (mx-located-expand (join 'fn (join params body)) nil
                        (mx-static-ctx bindings) origin) (join 'fn (join params body)))
                      (mx-stage unit rows (join (join name closure) bindings) macros
                        (join (mx-list (join 'def (join name (cdr expanded))) origin) out))))))))
          (mod-fail origin "invalid definition name" name))
        (mod-fail origin "definition requires parameters and body" nil)))))
(def mx-info-ctx (info)
  (car (cdr (cdr (cdr (cdr (cdr (cdr info))))))))
(def mx-info-rows (info)
  (mx-second (cdr (cdr (cdr (cdr (cdr (cdr info))))))))
(def mx-example (form info origin)
  (let ctx (mx-info-ctx info)
    (if ctx (mx-located-expand form nil ctx origin)
      (mx-has-template form) (mx-located-expand form nil (mx-static-ctx nil) origin) form)))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(mx-has-template '(quote (bquote x)))
=>
nil
```
