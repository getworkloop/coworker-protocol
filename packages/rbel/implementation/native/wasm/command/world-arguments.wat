;; Collect up to two ordinary operands in locals. Unknown forms return to the
;; Bel collector before any observable evaluation, allocation, or cache fill.
(func $argument-value (param $form i32) (param $env i32) (param $ctx i32) (result i32)
  (local $cell i32) (local $tail i32) (local $kind i32)
  (local.set $kind (call $value-kind (local.get $form)))
  (if (i32.eq (local.get $kind) (i32.const 4)) (then
    (if (i32.ne (i32.load (local.get $form)) (call $argument-quote)) (then (return (i32.const -1))))
    (local.set $tail (i32.load offset=4 (local.get $form)))
    (if (i32.eqz (call $pairp (local.get $tail))) (then (return (i32.const -1))))
    (if (i32.load offset=4 (local.get $tail)) (then (return (i32.const -1))))
    (local.set $cell (call $argument-marker (local.get $ctx)))
    (if (i32.or (i32.eq (local.get $cell) (i32.const -1))
                (i32.eq (local.get $cell) (call $argument-quote))) (then (return (i32.const -1))))
    (return (i32.load (local.get $tail)))))
  (if (i32.eqz (local.get $kind)) (then (return (i32.const -1))))
  (if (i32.ne (local.get $kind) (i32.const 2)) (then (return (local.get $form))))
  (if (i32.or (i32.eq (local.get $form) (i32.const 1))
        (i32.or (i32.eq (local.get $form) (call $argument-o))
                (i32.eq (local.get $form) (call $argument-apply))))
    (then (return (local.get $form))))
  (local.set $cell (call $binding-find (local.get $form) (local.get $env) (local.get $ctx)))
  (if (i32.eqz (call $pairp (local.get $cell))) (then (return (i32.const -1))))
  (i32.load offset=4 (local.get $cell)))

(func $argument-field (param $list i32) (param $steps i32) (result i32)
  ;; All callers skip at least one cell.
  (loop $next
    (if (i32.eqz (call $pairp (local.get $list))) (then (return (i32.const -1))))
    (local.set $list (i32.load offset=4 (local.get $list)))
    (local.set $steps (i32.sub (local.get $steps) (i32.const 1)))
    (br_if $next (local.get $steps)))
  (if (result i32) (call $pairp (local.get $list))
    (then (i32.load (local.get $list))) (else (i32.const -1))))

;; A marker can be any Bel value. -2 means a previously observed absent
;; binding. -1 sends a cold lookup or custom hook through ordinary evaluation.
(func $argument-marker (param $ctx i32) (result i32)
  (local $cell i32)
  (local.set $cell (call $argument-field (local.get $ctx) (i32.const 3)))
  (if (i32.eqz (call $pairp (local.get $cell))) (then (return (i32.const -1))))
  (local.set $cell (i32.load offset=4 (local.get $cell)))
  (if (i32.eqz (local.get $cell)) (then
    (if (i32.ne (call $argument-field (local.get $ctx) (i32.const 1)) (global.get $fun-u-bw-hook))
      (then (return (i32.const -1))))
    (if (i32.eqz (call $self-target (global.get $fun-u-bw-hook) (global.get $code-u-bw-hook)))
      (then (return (i32.const -1))))
    (local.set $cell (call $binding-global (call $argument-vmark) (local.get $ctx)))
    (if (i32.eqz (local.get $cell)) (then (return (i32.const -2))))))
  (if (result i32) (call $pairp (local.get $cell))
    (then (i32.load offset=4 (local.get $cell))) (else (i32.const -1))))

(func $step-u-bf-arguments (param $env i32) (param $args i32) (result i32)
  (local $forms i32) (local $prefix i32) (local $left i32) (local $right i32)
  (local $count i32) (local $rest i32) (local $ctx i32) (local $values i32)
  (block $slow
    (br_if $slow (i32.eqz (call $binding-headroom)))
    (br_if $slow (i32.eqz (global.get $arg-ddddddp)))
    (br_if $slow (i32.eqz (call $self-target (global.get $fun-u-bf-call) (global.get $code-u-bf-call))))
    (local.set $ctx (global.get $arg-dddp))
    (local.set $forms (global.get $arg-dp))
    (local.set $prefix (global.get $arg-ddddp))
    ;; A suspended operand may have supplied part or all of the prefix.
    (if (local.get $prefix) (then
      (br_if $slow (i32.eqz (call $pairp (local.get $prefix))))
      (local.set $left (i32.load (local.get $prefix)))
      (local.set $rest (i32.load offset=4 (local.get $prefix)))
      (local.set $count (i32.const 1))
      (if (local.get $rest) (then
        (br_if $slow (i32.eqz (call $pairp (local.get $rest))))
        (br_if $slow (i32.load offset=4 (local.get $rest)))
        (local.set $right (local.get $left))
        (local.set $left (i32.load (local.get $rest)))
        (local.set $count (i32.const 2))))))
    (if (local.get $forms) (then
      ;; A returning err handler needs the original resumable operand frame.
      (br_if $slow (call $argument-field (local.get $ctx) (i32.const 2)))
      (loop $next
        (br_if $slow (i32.ge_u (local.get $count) (i32.const 2)))
        (br_if $slow (i32.eqz (call $pairp (local.get $forms))))
        (local.set $rest (call $argument-value (i32.load (local.get $forms))
                                (global.get $arg-ddp) (local.get $ctx)))
        (br_if $slow (i32.lt_s (local.get $rest) (i32.const 0)))
        (if (local.get $count) (then (local.set $right (local.get $rest)))
          (else (local.set $left (local.get $rest))))
        (local.set $count (i32.add (local.get $count) (i32.const 1)))
        (local.set $forms (i32.load offset=4 (local.get $forms)))
        (br_if $next (local.get $forms)))))
    (br_if $slow (i32.eqz (local.get $count)))
    ;; Allocate only the fresh forward spine that the existing call task owns.
    ;; The headroom check covers both joins; neither can trigger collection.
    (if (i32.eq (local.get $count) (i32.const 2))
      (then (local.set $values (call $join (local.get $right) (i32.const 0)))))
    (global.set $arg-dp (call $join (local.get $left) (local.get $values)))
    (global.set $arg-ddddp (global.get $arg-dddddp))
    (return (call $step-u-bf-call (i32.const 0) (i32.const 0))))
  (call $slow-u-bf-arguments (local.get $env) (local.get $args)))

;; Read the current formals at application time, after operands and scheduling.
;; The ordinary binder handles destructuring, defaults, rest, and cold lookups.
(func $argument-parameter (param $params i32) (param $marker i32) (result i32)
  (local $name i32)
  (if (i32.eqz (call $pairp (local.get $params))) (then (return (i32.const 0))))
  (local.set $name (i32.load (local.get $params)))
  (if (i32.ne (call $value-kind (local.get $name)) (i32.const 2)) (then (return (i32.const 0))))
  (i32.eqz (i32.or (i32.eq (local.get $name) (local.get $marker))
    (i32.or (i32.eq (local.get $name) (i32.const 1))
      (i32.or (i32.eq (local.get $name) (call $argument-lit))
        (i32.or (i32.eq (local.get $name) (call $argument-o))
                (i32.eq (local.get $name) (call $argument-apply))))))))

(func $step-u-bf-bind (param $env i32) (param $args i32) (result i32)
  (local $params i32) (local $values i32) (local $param-tail i32) (local $value-tail i32)
  (local $ctx i32) (local $marker i32) (local $bound i32)
  (block $slow
    (br_if $slow (i32.eqz (call $binding-headroom)))
    (br_if $slow (i32.eqz (global.get $arg-dddddp)))
    (local.set $params (global.get $arg-p))
    (local.set $values (global.get $arg-dp))
    (br_if $slow (i32.eqz (call $pairp (local.get $params))))
    (br_if $slow (i32.eqz (call $pairp (local.get $values))))
    (local.set $ctx (global.get $arg-dddp))
    (local.set $marker (call $argument-marker (local.get $ctx)))
    (br_if $slow (i32.eq (local.get $marker) (i32.const -1)))
    (br_if $slow (i32.eqz (call $argument-parameter (local.get $params) (local.get $marker))))
    (local.set $param-tail (i32.load offset=4 (local.get $params)))
    (local.set $value-tail (i32.load offset=4 (local.get $values)))
    (if (local.get $param-tail) (then
      (br_if $slow (i32.eqz (call $argument-parameter (local.get $param-tail) (local.get $marker))))
      (br_if $slow (i32.eqz (call $pairp (local.get $value-tail))))
      (br_if $slow (i32.or (i32.load offset=4 (local.get $param-tail))
                           (i32.load offset=4 (local.get $value-tail)))))
      (else (br_if $slow (local.get $value-tail))))
    (br_if $slow (i32.eqz (call $self-target (global.get $fun-u-bf-eval) (global.get $code-u-bf-eval))))
    (local.set $bound (call $join
      (call $join (i32.load (local.get $params)) (i32.load (local.get $values)))
      (global.get $arg-ddp)))
    (if (local.get $param-tail) (then
      (local.set $bound (call $join
        (call $join (i32.load (local.get $param-tail)) (i32.load (local.get $value-tail)))
        (local.get $bound)))))
    (global.set $arg-p (global.get $arg-ddddddp))
    (global.set $arg-dp (local.get $bound))
    (global.set $arg-ddp (local.get $ctx))
    (global.set $arg-dddp (global.get $arg-ddddp))
    (return (call $step-u-bf-eval (i32.const 0) (i32.const 0))))
  (call $slow-u-bf-bind (local.get $env) (local.get $args)))
