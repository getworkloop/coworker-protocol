;; Fast reads for the embedded evaluator's mx-binding and bw-global.
;; Read only ordinary live Bel pairs. A negative result requests the original
;; Bel step, including its diagnostics, cache population, and custom hooks.
(func $binding-headroom (result i32)
  (i32.and (global.get $args-staged)
    (i32.and (i32.ge_u (i32.sub (global.get $root-cap) (global.get $root-top)) (i32.const 1024))
      (i32.and (i32.ge_u (i32.sub (global.get $call-limit) (global.get $call-depth)) (i32.const 16))
               (i32.ge_u (i32.sub (global.get $pair-cap) (global.get $live)) (i32.const 128))))))

;; A cell address is positive. Zero means the list ended without a match.
(func $binding-assoc (param $key i32) (param $rows i32) (result i32)
  (local $cell i32) (local $left i32)
  (local.set $left (i32.const 128))
  (loop $scan
    (if (i32.eqz (local.get $rows)) (then (return (i32.const 0))))
    (if (i32.or (i32.eqz (local.get $left)) (i32.eqz (call $pairp (local.get $rows))))
      (then (return (i32.const -1))))
    (local.set $cell (i32.load (local.get $rows)))
    (if (i32.eqz (call $pairp (local.get $cell))) (then (return (i32.const -1))))
    (if (i32.eq (i32.load (local.get $cell)) (local.get $key)) (then (return (local.get $cell))))
    (local.set $rows (i32.load offset=4 (local.get $rows)))
    (local.set $left (i32.sub (local.get $left) (i32.const 1)))
    (br $scan))
  (i32.const -1))

;; bw-global normally copies the symbol's name to select a bucket by its
;; initial. Use the same initial when the ordinary copy would succeed. Long
;; names and damaged symbol data retain ordinary evaluation.
(func $binding-initial (param $key i32) (result i32)
  (local $p i32) (local $initial i32) (local $left i32) (local $ch i32)
  (local.set $p (call $symbol-find (local.get $key)))
  (if (i32.eqz (local.get $p)) (then (return (i32.const -1))))
  (local.set $p (i32.load offset=4 (local.get $p)))
  (local.set $left (i32.const 32))
  (loop $name
    (if (i32.eqz (local.get $p)) (then (return (local.get $initial))))
    (if (i32.or (i32.eqz (local.get $left)) (i32.eqz (call $pairp (local.get $p))))
      (then (return (i32.const -1))))
    (local.set $ch (i32.load (local.get $p)))
    (if (i32.ne (call $value-kind (local.get $ch)) (i32.const 3)) (then (return (i32.const -1))))
    (if (i32.eqz (local.get $initial)) (then (local.set $initial (local.get $ch))))
    (local.set $p (i32.load offset=4 (local.get $p)))
    (local.set $left (i32.sub (local.get $left) (i32.const 1)))
    (br $name))
  (i32.const -1))

(func $binding-global (param $key i32) (param $ctx i32) (result i32)
  (local $p i32) (local $initial i32)
  (block $slow
    (local.set $initial (call $binding-initial (local.get $key)))
    (br_if $slow (i32.lt_s (local.get $initial) (i32.const 0)))
    (br_if $slow (i32.eqz (call $pairp (local.get $ctx))))
    (local.set $p (i32.load (local.get $ctx)))
    (br_if $slow (i32.eqz (call $pairp (local.get $p))))
    (local.set $p (i32.load (local.get $p)))
    (br_if $slow (i32.eqz (call $pairp (local.get $p))))
    (local.set $p (call $binding-assoc (local.get $initial) (i32.load offset=4 (local.get $p))))
    (br_if $slow (i32.le_s (local.get $p) (i32.const 0)))
    (local.set $p (call $binding-assoc (local.get $key) (i32.load offset=4 (local.get $p))))
    (br_if $slow (i32.le_s (local.get $p) (i32.const 0)))
    ;; A cached miss has nil as its value.
    (local.set $p (i32.load offset=4 (local.get $p)))
    (br_if $slow (i32.eqz (call $value-kind (local.get $p))))
    (return (local.get $p)))
  (i32.const -1))

(func $binding-find (param $key i32) (param $lexical i32) (param $ctx i32) (result i32)
  (local $p i32) (local $hook i32)
  (block $slow
    (br_if $slow (i32.eqz (call $pairp (local.get $ctx))))
    (local.set $p (i32.load offset=4 (local.get $ctx)))
    (br_if $slow (i32.eqz (call $pairp (local.get $p))))
    (local.set $hook (i32.load (local.get $p)))
    (local.set $p (i32.load offset=4 (local.get $p)))
    (br_if $slow (i32.eqz (call $pairp (local.get $p))))
    (local.set $p (call $binding-assoc (local.get $key) (i32.load (local.get $p))))
    (if (local.get $p) (then (return (local.get $p))))
    (local.set $p (call $binding-assoc (local.get $key) (local.get $lexical)))
    (if (local.get $p) (then (return (local.get $p))))
    (br_if $slow (i32.ne (local.get $hook) (global.get $fun-u-bw-hook)))
    (br_if $slow (i32.eqz (call $self-target (local.get $hook) (global.get $code-u-bw-hook))))
    (return (call $binding-global (local.get $key) (local.get $ctx))))
  (i32.const -1))

(func $step-u-mx-binding (param $env i32) (param $args i32) (result i32)
  (local $cell i32)
  (if (call $binding-headroom) (then
    (local.set $cell (call $binding-find (global.get $arg-p) (global.get $arg-dp) (global.get $arg-ddp)))
    (if (i32.ge_s (local.get $cell) (i32.const 0)) (then
      (global.set $args-staged (i32.const 0)) (global.set $output (local.get $cell)) (return (i32.const 0))))))
  (call $slow-u-mx-binding (local.get $env) (local.get $args)))

(func $step-u-bw-global (param $env i32) (param $args i32) (result i32)
  (local $cell i32)
  (if (call $binding-headroom) (then
    (local.set $cell (call $binding-global (global.get $arg-p) (global.get $arg-dp)))
    (if (i32.ge_s (local.get $cell) (i32.const 0)) (then
      (global.set $args-staged (i32.const 0)) (global.set $output (local.get $cell)) (return (i32.const 0))))))
  (call $slow-u-bw-global (local.get $env) (local.get $args)))
