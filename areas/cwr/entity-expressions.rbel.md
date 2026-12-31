# Evaluate entity expressions

CWR runs the [checked expressions](../cwp/entity-expressions.rbel.md)
with the previous row, validated inputs and the authenticated actor.
The session supplies the two permission checks. No operation comes
from an input or a stored value.

```rbel code
(namespace cwr)
(require "~cwp-entities/entity-expressions.rbel.md")

(define-function evaluate--expression (form data input actor participant? can-append? (optional totals))
  (if (identical? form 'actor) actor
      (and form (symbol? form)) (record/get data form)
      (and (pair? form) (list? form))
      (with (op (first form) args (rest form) arg (first args) count (length args)
             value (function (item)
                     (evaluate--expression item data input actor participant? can-append? totals)))
        (if (and (= count 1) (= op 'constant)) arg
            (and (= count 1) (= op 'count) (get form totals)) (record/get totals form)
            (and (= count 1) (= op 'input)) (record/get input arg)
            (and (= count 2) (contains? '(= !=) op))
            (let same (= (value arg) (value (second args)))
              (if (= op '=) same (not same)))
            (and (>= count 2) (= op 'and)) (all? args value)
            (and (= count 1) (= op 'participant?) participant?)
            (let ref (value arg) (if (and ref (participant? ref)) t nil))
            (and (= count 3) (= op 'can-append?) (= arg 'actor) can-append?)
            (if (can-append? actor (value (second args)) (third args)) t nil)
            (error 'invalid-entity-expression)))
      (error 'invalid-entity-expression)))
(export evaluate--expression)
```

## Project only visible values

A false result is present as a pair whose value is nil. An inaccessible
result has no pair at all. Track the names separately so a missing
optional field can participate as nil while a hidden field blocks every
calculation that depends on it. Ignore any stored copies of derived keys.

```rbel code
(define-function projection-order (fields derived wanted)
  (let order (cwp/derived-order fields derived)
    (if (not wanted) order
        (with (needed (list wanted) selected nil)
          (each item (reverse order)
            (when (contains? needed (first item))
              (bel/push item selected)
              (set needed (append needed (third item)))))
          selected))))

(define-function project--derived (fields derived visible-data visible? (optional count-related) (optional wanted))
  (with (available (filter (map fields first) visible?)
         stored (filter visible-data
                  (function ((key item))
                    (and (not (get key derived))
                         (or (not (get key fields)) (contains? available key)))))
         absent (filter fields
                  (function ((key kind))
                    (and (pair? kind) (= (first kind) 'optional)
                         (contains? available key) (not (get key stored)))))
         projected (append stored (map absent (function ((key kind)) (list key nil))))
         data projected)
    (each (key form deps) (projection-order fields derived wanted)
      (when (visible? key)
        (with (totals nil allowed t)
          (each dep deps
            (if (pair? dep)
                (let result (and count-related (count-related (second dep)))
                  (if result (bel/push (list dep (first result)) totals) (set allowed nil)))
                (unless (and (contains? available dep) (get dep data)) (set allowed nil))))
          (when allowed
            (set data (record/with data key (evaluate--expression form data nil nil nil nil totals)))
            (bel/push key available)))))
    (append projected
            (map (filter derived (function ((key spec)) (get key data)))
                 (function ((key spec)) (get key data))))))
(export project--derived)
```

## Count a complete authorized collection

The runtime checks membership and both ends of every link at the
requested checkpoint and checks continued access. It records each
candidate for live queries. For each child, project only authorized
columns and the requested predicate with its dependencies. A missing
predicate invalidates the entire count. A present false value contributes
zero. Wrap a successful total in a list so an empty collection is distinct
from an inaccessible one.

```rbel code
(require "entity-count.rbel.md")

(define-function contribution (graph actor checkpoint dependencies path predicate item)
  (with ((child definition data current) item
         columns (cwr/select--columns actor definition data current)
         visible (filter data (function ((name value)) (get name columns)))
         row (cwr/derive--columns actor definition data current visible
               graph child checkpoint dependencies predicate path)
         entry (get predicate row))
    (when entry
      (if (identical? t (second entry)) 1
          (not (second entry)) 0))))

(export contribution)

(define-function member-bit (tree ref)
  (when (and (pair? ref) (pair? (rest ref))
             (cwr/local-reference? ref (first ref)))
    (let entry (cwr/find--entry tree (cwr/key-path (third ref)))
      (when (and entry (= ref (second entry))) (first entry)))))
(export member-bit)

(define-function save-bit (tree ref bit)
  (cwr/with-entry tree (cwr/key-path (third ref)) (list bit ref)))

; The second dependency slot belongs only to a direct live projection.
; Stage replacements until the complete projection has succeeded. A
; nested traversal needs its own dependency set, so keep the scan there.
(define-function evaluate--count (graph actor checkpoint dependencies step path context previous subset)
  (with ((ref field predicate) step
         before (first dependencies)
         children (cwr/derived-children graph actor ref checkpoint field dependencies subset))
    (when children
      (with (total 0 complete t entries nil members (first dependencies)
             nested (prepend path step))
        (set children (rest children))
        (while children
          (with (item (bel/pop children)
                 bit (contribution graph actor checkpoint dependencies nested predicate item))
            (if bit
                (if context (bel/push (list (first item) bit) entries)
                    (= bit 1) (set total (+ total 1)))
                (set complete nil))))
        (when complete
          (if (not context) (list total)
              ; An indexed reader also depends on grant postings. A bit
              ; per child cannot represent those dependencies. Retain
              ; the full scan and its watches, including empty postings.
              (let next (and (identical? members (first dependencies))
                             (not (find members (function (item) (= 4 (length item)))))
                              (cwr/maintain--count previous entries member-bit save-bit))
                (if next
                    (do (bel/xar dependencies before)
                        (bel/xar context (prepend (first context) (list step next)))
                        (list (first next)))
                    (unless previous
                      (while entries (set total (+ total (second (bel/pop entries)))))
                      (list total))))))))))

(define-function count--related (graph actor ref checkpoint dependencies filter-form path)
  (with ((op field predicate) filter-form step (list ref field predicate)
         context (and (not path) (second dependencies)
                      (cwr/plan--count (list 'count filter-form)) (second dependencies))
         previous (when context (record/get (second context) step))
         hit (and (not path) (cwr/aggregate-rules (cwr/entity-plan (cwr/get--graph-state graph)))
                  (cwr/lookup--aggregate graph actor ref checkpoint dependencies filter-form)))
    (when (contains? path step) (error 'cyclic-derived-field))
    (if hit (first hit)
        (or (when previous
              (let touched (filter (third context)
                             (function (key) (member-bit (second previous) key)))
                (evaluate--count graph actor checkpoint dependencies step path context previous
                                 (list touched))))
            (evaluate--count graph actor checkpoint dependencies step path context nil nil)))))
(export count--related)
```
