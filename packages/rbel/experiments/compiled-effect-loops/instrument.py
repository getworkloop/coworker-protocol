"""Let the build-time evaluator stop just before a primitive coin call."""


def instrument(s):
    from link import function, globals_in, hook, replace_one

    world = globals_in(s, "bw-instance", r"global.get \$(literal-[^ )]*_u-bw-instance)")[0]
    exports = [f'(func (export "stage_context") (result i32) '
               f'(i32.load (i32.load (global.get ${world}))))']
    for name in ("bf-run-call", "bf-run", "bf-expand"):
        exports.append(f'(func (export "{name}") (param i32) (result i32) '
                       f'(call $invoke-value (global.get $fun-u-{name}) (local.get 0)))')
    # Inspect the scheduler before it consumes the next primitive. Parallel
    # queues and unexpected effect calls decline state merging.
    exports.append('''
    (func (export "stage_pair_base")(result i32)(global.get $pair-base))
    (func (export "stage_pair_cap")(result i32)(global.get $pair-cap))
    (global $capture-real (export "observed")(mut i32)(i32.const 0))
    (global $capture-q (export "queue")(mut i32)(i32.const 0))
    (global $capture-on (mut i32)(i32.const 0))
    (global $capture-coin (mut i32)(i32.const 0))
    (global $capture-bits (mut i32)(i32.const 0))
    (global $capture-limit (mut i32)(i32.const 0))
    (global $capture-pos (export "used")(mut i32)(i32.const 0))
    (global $capture-stopped (export "stopped")(mut i32)(i32.const 0))
    (global $capture-bad (export "unseen")(mut i32)(i32.const 0))
    (global $capture-steps (export "steps")(mut i32)(i32.const 0))
    (func (export "capture")(param $fn i32)(param $bits i32)(param $depth i32)
     (global.set $capture-q(i32.const 0))(global.set $capture-real(i32.const 0))(global.set $capture-on(i32.const 1))(global.set $capture-coin(local.get $fn))
     (global.set $capture-bits(local.get $bits))(global.set $capture-limit(local.get $depth))
     (global.set $capture-pos(i32.const 0))(global.set $capture-stopped(i32.const 0))
     (global.set $capture-steps(i32.const 0))(global.set $capture-bad(i32.const 0)))
    (func $stage-task (param $task i32)(param $q i32)(result i32)
     (local $cmd i32)(local $source i32)
     (if(i32.eqz(global.get $capture-q))(then(global.set $capture-q(local.get $q))))
     (if(i32.ne(global.get $capture-q)(local.get $q))(then(global.set $capture-bad(i32.const 4))(return(i32.const 1))))
     (global.set $capture-steps(i32.add(global.get $capture-steps)(i32.const 1)))
     (if(i32.or(i32.load(local.get $q))(i32.load offset=4(local.get $q)))
      (then(global.set $capture-bad(i32.const 1))(return(i32.const 1))))
     (if(i32.gt_u(global.get $capture-steps)(i32.const 1500000))
      (then(global.set $capture-bad(i32.const 2))(return(i32.const 1))))
     (local.set $cmd(i32.load offset=4(i32.load offset=4(local.get $task))))
     (if(i32.eq(i32.load(local.get $cmd))(global.get $ls-call))(then
      (local.set $source(i32.load offset=4(local.get $cmd)))
      (if(i32.and(i32.eq(i32.load(local.get $source))(global.get $capture-coin))
         (i32.eqz(i32.load(i32.load offset=4(local.get $source)))))(then
       (if(i32.eq(global.get $capture-limit)(global.get $capture-pos))(then
        (global.set $capture-stopped(i32.const 1))(return(i32.const 1))))
       (global.set $capture-pos(i32.add(global.get $capture-pos)(i32.const 1)))))))
     (i32.const 0))
    ''')
    # The step function owns a root frame. Leave it through the normal calling convention.
    s = hook(s, 'coin', '''(if(global.get $capture-on)(then
     (global.set $capture-real(i32.add(global.get $capture-real)(i32.const 1)))
     (if(i32.ne(global.get $capture-pos)(global.get $capture-real))(then(global.set $capture-bad(i32.const 3))))
     (return(i32.and(i32.const 1)(i32.shr_u(global.get $capture-bits)
       (i32.sub(global.get $capture-pos)(i32.const 1)))))))''')
    scheduler = function(s, 'step-u-bc-run')
    capture = '''(loop $self (if(global.get $capture-on)(then
     (if(call $stage-task(i32.load(local.get $rp))(i32.load(local.get $rdp)))(then
      (global.set $output(i32.load(local.get $rp)))
      (call $frame-leave(local.get $frame))(return(i32.const 0)))))) '''
    s = replace_one(s, scheduler, replace_one(scheduler, '(loop $self ', capture))
    s = hook(s, 'step-u-bf-evaluate', '''(if(global.get $capture-on)(then
     (return(call $slow-u-bf-evaluate(local.get $env)(local.get $args)))))''')
    end = s.rindex(")")
    return s[:end] + '\n'.join(exports) + s[end:]
