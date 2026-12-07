"""Reuse successful validation of the same symbol or pair within an active call."""


def lower(code, function, hook):
    original = function(code, "value-kind")
    core = original.replace('$value-kind (export "value_kind")', '$internal-value-kind')
    proxy = """(memory $known-values 1)
 (func $value-kind (export "value_kind")(param $x i32)(result i32)
   (local $tag i32)(local $slot i32)(local $kind i32)
   (if (i32.eqz (local.get $x))(then (return (i32.const 1))))
   (local.set $tag (i32.and (local.get $x)(i32.const 7)))
   (if (i32.and (global.get $busy)(i32.le_u (local.get $tag)(i32.const 1)))
    (then
     (local.set $slot (i32.and (i32.shr_u (local.get $x)(i32.const 1))(i32.const 65532)))
     (if (i32.eq (local.get $x)(i32.load $known-values (local.get $slot)))
       (then (return (i32.sub (i32.const 4)(i32.shl (local.get $tag)(i32.const 1))))))
     (local.set $kind (call $internal-value-kind (local.get $x)))
     (if (local.get $kind)(then (i32.store $known-values (local.get $slot)(local.get $x))))
     (return (local.get $kind))))
   (call $internal-value-kind (local.get $x)))
 """
    code = code.replace(original, core + proxy, 1)
    reset = '(memory.fill $known-values (i32.const 0)(i32.const 0)(i32.const 65536))'
    for name in ('gc', 'public-begin'):
        code = hook(code, name, reset)
    return code
