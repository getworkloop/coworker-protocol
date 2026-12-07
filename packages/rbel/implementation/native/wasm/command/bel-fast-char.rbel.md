# Finding bindings for the fast path

Binding checks include helpers whose behavior matters to optimized evaluation. The candidate set includes the evaluator entry point.

```rbel code
; PG's character decoder searches the live chars table with some and = for
; every bit. Keep the original table, comparison order, and returned list
; tail. A changed predicate or macro must run through the ordinary evaluator.
(def bf-fast-extra-names () '(= some list no binding ev literal variable))

(def bf-fast-macro-candidates (names cells)
  (if names
    (let value (cdr (mx-assoc (car names) cells))
      (let more (bf-fast-macro-candidates (cdr names) cells)
        (if (if (mx-tag value 'mac) (mx-count-is value '(t t t)) nil)
          (if (mx-tag (mx-third value) 'clo) (join (join (mx-third value) (car names)) more) more)
          more))) nil))

; The single-body fn macro builds this expansion every time a function
; literal is evaluated. Produce the same fresh syntax and let the evaluator
; resolve list and scope in the caller, including any lexical replacements.
(def bf-fast-fn-binding ()
  '(fn lit mac (lit clo nil (parms . body)
    (if (no (cdr body))
      `(list 'lit 'clo scope ',parms ',(car body))
      `(list 'lit 'clo scope ',parms '(do ,@body))))))
(def bf-fast-function-template (args ctx k cache)
  (if (if (bf-fast-guard 'fn-template
            (join (bf-fast-fn-binding)
              '((no lit clo nil (x) (id x nil)) (vmark nil)
                (id lit prim id) (car lit prim car) (cdr lit prim cdr))) ctx cache)
        (bf-fast-shape (cdr (mx-op-binding 'bquote nil ctx))
                       '(lit mac (lit prim mx-bquote))) nil)
    (bf-return (mx-list 'list (mx-list 'quote 'lit) (mx-list 'quote 'clo) 'scope
                        (mx-list 'quote (car args)) (mx-list 'quote (mx-second args))) ctx k)
    nil))

(def bf-fast-template-bindings (names cells templates)
  (if names
    (let cell (mx-assoc (car names) cells)
      (let saved (mx-assoc (cdr cell) templates)
        (if (bf-fast-shape (cdr saved) '(bquote lit mac (lit prim mx-bquote)))
          (bf-fast-template-bindings (cdr names) cells templates) nil))) t))
(def bf-fast-templates (names ctx)
  (let templates (car (mx-fourth ctx))
    (if (bf-fast-table-ok templates)
      (bf-fast-template-bindings names (mx-globals ctx) templates) nil)))

(def bf-fast-equality-ok (ctx cache)
  (let known (mx-assoc 'tree-comparison (cdr cache))
    (if known (cdr known)
      (let valid (if (bf-fast-lists-ok ctx cache)
        (if (bf-fast-bindings
          (join (bf-fast-fn-binding) '((type lit prim type)
            (list lit clo nil args (append args nil))
            (vmark nil)
            (uvar lit clo nil nil (list vmark))
            (atom lit clo nil (x) (no (id (type x) 'pair)))
            (some lit clo nil (f xs)
              (if (no xs) nil (f (car xs)) xs (some f (cdr xs))))
            (all lit clo nil (f xs)
              (if (no xs) t (f (car xs)) (all f (cdr xs)) nil))
            (map lit clo nil (f . ls)
              (if (no ls) nil (some no ls) nil
                  (no (cdr ls)) (cons (f (car (car ls))) (map f (cdr (car ls))))
                  (cons (apply f (map car ls)) (apply map f (map cdr ls)))))
            (let lit mac (lit clo nil (parms val . body)
              `((fn (,parms) ,@body) ,val)))
            (or lit mac (lit clo nil args
              (if (no args) nil (let v (uvar)
                `(let ,v ,(car args) (if ,v ,v (or ,@(cdr args))))))))
            (and lit mac (lit clo nil args (reduce (fn es (cons 'if es)) (or args '(t)))))
            (= lit clo nil args
              (if (no (cdr args)) t
                  (some atom args) (all (fn (_) (id _ (car args))) (cdr args))
                  (and (apply = (map car args)) (apply = (map cdr args))))))) ctx)
          (if (mx-assoc 'scope (mx-globals ctx)) nil (bf-fast-templates '(fn let or and) ctx))
          nil) nil)
        (do (xdr cache (join (join 'tree-comparison valid) (cdr cache))) valid)))))

; Return unknown when a tree exceeds the budget. In particular, an identical
; pair address cannot short-circuit the source's traversal of a cyclic tree.
(def bf-fast-tree (x y pending fuel)
  (if (mx-pair x)
    (if (mx-pair y)
      (if fuel (bf-fast-tree (car x) (car y) (join (join (cdr x) (cdr y)) pending) (cdr fuel)) 'unknown)
      nil)
    (id x y)
      (if pending (bf-fast-tree (car (car pending)) (cdr (car pending)) (cdr pending) fuel) t)
    nil))
(def bf-fast-equal (x y)
  (bf-fast-tree x y nil "............................................................"))

(def bf-fast-search (xs key field identity ctx k)
  (if xs
    (let item (car xs)
      (if (if item (mx-pair item) t)
        (let value (if (id field 'car) (car item) (cdr item))
          (let same (if identity (id value key) (bf-fast-equal value key))
            (if (id same 'unknown) nil
                same (bf-return xs ctx k)
                (bf-fast-search (cdr xs) key field identity ctx k)))) nil))
    (bf-return nil ctx k)))

; A caller can construct a literal closure and its environment by hand.
; Decline malformed or long environments before looking up the predicate.
(def bf-fast-environment (xs fuel)
  (if xs
    (if (if fuel (if (mx-pair xs) (mx-pair (car xs)) nil) nil)
      (bf-fast-environment (cdr xs) (cdr fuel)) nil) t))

(def bf-fast-some (pred xs ctx k cache)
  (if (if (mx-pair xs) (if (mx-tag pred 'clo) (mx-count-is pred '(t t t t t)) nil) nil)
    (let body (mx-fifth pred)
      (let field (if (bf-fast-shape body '(f (car _) k)) 'car
                   (if (bf-fast-shape body '(f (cdr _) v)) 'cdr nil))
        (if (if field (bf-fast-shape (mx-fourth pred) '(_)) nil)
          (let captured (mx-third pred)
            (if (bf-fast-environment captured "................")
              (let key (mx-assoc (if (id field 'car) 'k 'v) captured)
                (let compare (cdr (mx-assoc 'f captured))
                  (let identity (bf-fast-shape compare '(lit prim id))
                    (if (if key (if (mx-assoc field captured) nil
                              (if identity t (id compare (cdr (mx-assoc '= (mx-globals ctx)))))) nil)
                      (if (if (bf-fast-equality-ok ctx cache) (bf-fast-proper xs xs) nil)
                        (bf-fast-search xs (cdr key) field identity ctx k) nil) nil))))
              nil)) nil))) nil))

; Expand the published macros using their bootstrap bquote. Reuse the
; original operand objects and copy every list spine the template splices.
(def bf-fast-case-ok (ctx cache)
  (bf-fast-guard 'case-implementation
    '((cadr lit clo nil (x) (car (cdr x))) (cddr lit clo nil (x) (cdr (cdr x)))
      (case lit mac (lit clo nil (expr . args)
        (if (no (cdr args)) (car args)
          (let v (uvar) `(let ,v ,expr (if (= ,v ',(car args)) ,(cadr args) (case ,v ,@(cddr args)))))))))
    ctx cache))
(def bf-fast-or (args ctx)
  (if args
    (let v (mx-list (cdr (bw-global 'vmark ctx)))
      (mx-list 'let v (car args) (mx-list 'if v v (join 'or (mx-append (cdr args) nil))))) nil))
(def bf-fast-and (reversed rest)
  (if reversed (bf-fast-and (cdr reversed) (mx-list 'if (car reversed) rest)) rest))
(def bf-fast-case (expr args ctx)
  (if (cdr args)
    (let v (mx-list (cdr (bw-global 'vmark ctx)))
      (mx-list 'let v expr
        (mx-list 'if (mx-list '= v (mx-list 'quote (car args))) (mx-second args)
          (join 'case (join v (mx-append (cdr (cdr args)) nil)))))) (car args)))
(def bf-fast-with-ok (ctx cache)
  (bf-fast-guard 'with-implementation
    '((cadr lit clo nil (x) (car (cdr x))) (cddr lit clo nil (x) (cdr (cdr x)))
      (hug lit clo nil (xs (o f list))
        (if (no xs) nil (no (cdr xs)) (list (f (car xs)))
            (cons (f (car xs) (cadr xs)) (hug (cddr xs) f))))
      (with lit mac (lit clo nil (parms . body)
        (let ps (hug parms) `((fn ,(map car ps) ,@body) ,@(map cadr ps)))))) ctx cache))
(def bf-fast-with (pairs body names values)
  (if pairs (bf-fast-with (cdr (cdr pairs)) body (join (car pairs) names) (join (mx-second pairs) values))
    (join (join 'fn (join (mx-reverse names nil) (mx-append body nil))) (mx-reverse values nil))))
(def bf-fast-macro (name args ctx k cache)
  (if (if (bf-fast-shape (mx-fifth ctx) '(bquote lit mac (lit prim mx-bquote)))
        (if (bf-fast-proper args args) (bf-fast-equality-ok ctx cache) nil) nil)
    (if (id name 'let) (if (cdr args)
          (bf-return (mx-list (join 'fn (join (mx-list (car args)) (mx-append (cdr (cdr args)) nil)))
                    (mx-second args)) ctx k) nil)
        (id name 'or) (bf-return (bf-fast-or args ctx) ctx k)
        (id name 'and)
          (if args (let rev (mx-reverse args nil) (bf-return (bf-fast-and (cdr rev) (car rev)) ctx k))
            (bf-return t ctx k))
        (id name 'with)
          (if (if args (if (bf-fast-proper (car args) (car args)) (bf-fast-with-ok ctx cache) nil) nil)
            (bf-return (bf-fast-with (car args) (cdr args) nil nil) ctx k) nil)
        (if (if args (bf-fast-case-ok ctx cache) nil) (bf-return (bf-fast-case (car args) (cdr args) ctx) ctx k) nil)) nil))

; PG's binding maps the entire evaluator stack before consulting get. Scan
; every frame even after the first match and return that same association.
(def bf-fast-binding-ok (ctx cache)
  (let checked (mx-assoc 'stack-binding (cdr cache))
    (if checked (cdr checked)
      (let valid
        (if (bf-fast-equality-ok ctx cache)
          (if (bf-fast-bindings
            '((smark nil)
              (cadr lit clo nil (x) (car (cdr x)))
              (cddr lit clo nil (x) (cdr (cdr x)))
              (caddr lit clo nil (x) (car (cddr x)))
              (keep lit clo nil (f xs)
                (if (no xs) nil (f (car xs)) (cons (car xs) (keep f (cdr xs))) (keep f (cdr xs))))
              (begins lit clo nil (xs pat (o f =))
                (if (no pat) t (atom xs) nil
                    (f (car xs) (car pat)) (begins (cdr xs) (cdr pat) f) nil))
              (aif lit mac (lit clo nil args `(iflet it ,@args)))
              (iflet lit mac (lit clo nil (var . args)
                (if (no (cdr args)) (car args)
                  (let v (uvar) `(let ,v ,(car args)
                    (if ,v (let ,var ,v ,(cadr args)) (iflet ,var ,@(cddr args))))))))
              (find lit clo nil (f xs) (aif (some f xs) (car it)))
              (get lit clo nil (k kvs (o f =)) (find (fn (_) (f (car _) k)) kvs))
              (binding lit clo nil (v s)
                (get v (map caddr (keep (fn (_) (begins _ (list smark 'bind) id)) (map car s))) id)))
            ctx)
            (bf-fast-templates '(aif iflet) ctx) nil) nil)
        (do (xdr cache (join (join 'stack-binding valid) (cdr cache))) valid)))))
(def bf-fast-binding-entry (frame mark)
  (if (mx-count-is frame '(t t))
    (let expr (car frame)
      (if (if (mx-pair expr) (id (car expr) mark) nil)
        (let fields (cdr expr)
          (if (mx-pair fields)
            (if (id (car fields) 'bind)
              (if (if (mx-count-is (cdr fields) '(t)) (mx-pair (mx-second fields)) nil)
                (mx-second fields) 'malformed)
              nil)
            'malformed))
        nil))
    'malformed))
(def bf-fast-binding-scan (key stack mark found ctx k)
  (if stack
    (let entry (bf-fast-binding-entry (car stack) mark)
      (if (id entry 'malformed) nil
        (bf-fast-binding-scan key (cdr stack) mark
          (if found found (if entry (if (id (car entry) key) entry nil) nil)) ctx k)))
    (bf-return found ctx k)))
(def bf-fast-binding (args ctx k cache)
  (if (if (mx-count-is args '(t t)) (bf-fast-binding-ok ctx cache) nil)
    (let stack (mx-second args)
      (if (bf-fast-proper stack stack)
        (bf-fast-binding-scan (car args) stack (cdr (bw-global 'smark ctx)) nil ctx k) nil)) nil))


; The two in tests in literal return a fresh tail of their argument list.
; Keep that value even when callers use it outside a predicate position.
(def bf-fast-literal-ok (ctx cache)
  (if (bf-fast-equality-ok ctx cache)
    (bf-fast-guard 'literal-predicate
        '((in lit clo nil (x . ys) (mem x ys))
          (mem lit clo nil (x ys (o f =)) (some (fn (_) (f _ x)) ys))
          (begins lit clo nil (xs pat (o f =))
            (if (no pat) t (atom xs) nil (f (car xs) (car pat)) (begins (cdr xs) (cdr pat) f) nil))
          (caris lit clo nil (x y (o f =)) (begins x (list y) f))
          (pair lit clo nil (x) (= (type x) 'pair))
          (char lit clo nil (x) (= (type x) 'char))
          (proper lit clo nil (x) (or (no x) (and (pair x) (proper (cdr x)))))
          (string lit clo nil (x) (and (proper x) (all char x)))
          (literal lit clo nil (e)
            (or (in e t nil o apply) (in (type e) 'char 'stream) (caris e 'lit) (string e)))
          (variable lit clo nil (e) (if (atom e) (no (literal e)) (id (car e) vmark)))) ctx cache)
    nil))
(def bf-fast-scalar-literal (e)
  (if (id e t) (mx-list t nil 'o 'apply)
      (id e nil) (mx-list nil 'o 'apply)
      (id e 'o) (mx-list 'o 'apply)
      (id e 'apply) (mx-list 'apply)
      (id (type e) 'char) (mx-list 'char 'stream)
      (id (type e) 'stream) (mx-list 'stream)
      nil))
(def bf-fast-literal (name args ctx k cache)
  (if (if (mx-count-is args '(t)) (bf-fast-literal-ok ctx cache) nil)
    (let e (car args)
      (if (mx-pair e)
        (if (id name 'variable) (bf-return (id (car e) (cdr (bw-global 'vmark ctx))) ctx k)
            (id (car e) 'lit) (bf-return t ctx k)
            (bf-fast-proper e e) (bf-return (mx-string e) ctx k) nil)
        (let matched (bf-fast-scalar-literal e)
          (bf-return (if (id name 'variable) (id matched nil) matched) ctx k))))
    nil))

(def bf-fast-extra (name function args env ctx k cache)
  (if (mx-count-is args '(t t))
    (if (id name '=)
          (if (bf-fast-equality-ok ctx cache)
            (let same (bf-fast-equal (car args) (mx-second args))
              (if (id same 'unknown) nil (bf-return same ctx k))) nil)
        (id name 'some) (bf-fast-some (car args) (mx-second args) ctx k cache)
        (id name 'binding) (bf-fast-binding args ctx k cache)
        (id name 'fn) (bf-fast-function-template args ctx k cache)
        nil) nil))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(mx-member 'ev (bf-fast-extra-names))
=>
t
```
