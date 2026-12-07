"""Emit guarded Wasm for first-order Bel reads and tail calls."""

import re


def op(path, i):
    return 'a' + 'd' * i + path


def get(local):
    return '(local.get $' + local + ')'


class Decline(Exception):
    pass


class ReadCompiler:
    """Lower one pure helper. Record every callee inlined into its Wasm guard."""


    def __init__(self, name, defs, literals):
        self.name, self.defs, self.literals = name, defs, literals
        self.locals = []
        self.requires = set()
        self.tails = 0

    def temp(self, body, lines):
        label = 'vr' + str(len(self.locals))
        self.locals.append(label)
        lines.append(f'(local.set ${label} {body})')
        return get(label)

    def args(self, name):
        ps = self.defs[name][2] or []
        if not isinstance(ps, list) or len(ps) > 6 or (not all(isinstance(x, str) for x in ps)):
            raise Decline
        return ps

    def expr(self, x, path, env, lines, cached, chain):
        if x is None:
            return '(i32.const 0)'
        if x == 't':
            return '(i32.const 1)'
        if isinstance(x, str):
            if x not in env:
                raise Decline
            return env[x]
        if isinstance(x, dict) and 'char' in x:
            return f"(i32.const {ord(x['char']) << 3 | 2})"
        if not isinstance(x, list) or not x or (not isinstance(x[0], str)):
            raise Decline
        h = x[0]
        if h in ('lit', 'quote'):
            key = 'literal-' + path
            if key not in self.literals:
                raise Decline
            return f'(global.get ${key})'
        if h == "if":
            terms = x[1:]
            if len(terms) > 3:
                raise Decline
            if len(terms) <= 1:
                value = self.expr(terms[0], op(path, 0), env, lines, cached, chain) if terms else "(i32.const 0)"
                return self.temp(value, lines)
            condition = self.expr(terms[0], op(path, 0), env, lines, cached, chain)
            yes, no = [], []
            left = self.expr(terms[1], op(path, 1), env, yes, cached.copy(), chain)
            right = (self.expr(terms[2], op(path, 2), env, no, cached.copy(), chain)
                     if len(terms) == 3 else "(i32.const 0)")
            value = f"(if (result i32) {condition}(then {''.join(yes)}{left})(else {''.join(no)}{right}))"
            return self.temp(value, lines)
        if h == 'let' and len(x) == 4 and isinstance(x[1], str):
            v = self.expr(x[2], 'i' + path, env, lines, cached, chain)
            return self.expr(x[3], 'b' + path, {**env, x[1]: v}, lines, cached, chain)
        args = [self.expr(t, op(path, i), env, lines, cached, chain) for i, t in enumerate(x[1:])]
        key = (h, *args)
        if key in cached:
            return cached[key]
        if h in ('car', 'cdr') and len(args) == 1:
            v = self.temp(f'(call $validated-{h} {args[0]})', lines)
            lines.append(f'(br_if $vr-miss (i32.eq {v}(i32.const -1)))')
        elif h == 'id' and len(args) == 2:
            v = self.temp(f'(i32.eq {args[0]}{args[1]})', lines)
        elif h == 'type' and len(args) == 1:
            v = self.temp(f'(call $validated-type {args[0]})', lines)
        elif h in self.defs and h not in chain and (len(chain) < 10) and (len(args) == len(self.args(h))):
            if len(self.defs[h]) != 4:
                raise Decline
            self.requires.add(h)
            v = self.expr(self.defs[h][3], '_u-' + h, dict(zip(self.args(h), args)), lines, cached, chain | {h})
        else:
            raise Decline
        cached[key] = v
        return v

    def tail(self, x, path, env, lines, cached):
        h = x[0] if isinstance(x, list) and x else None
        if h == 'if':

            def branch(i, lines, cached):
                if i >= len(x):
                    self.tail(None, path, env, lines, cached)
                    return
                if i == len(x) - 1:
                    self.tail(x[i], op(path, i - 1), env, lines, cached)
                    return
                test = self.expr(x[i], op(path, i - 1), env, lines, cached, {self.name})
                yes = []
                no = []
                self.tail(x[i + 1], op(path, i), env, yes, dict(cached))
                branch(i + 2, no, dict(cached))
                lines.append(f"(if {test}(then {''.join(yes)})(else {''.join(no)}))")
            branch(1, lines, cached)
        elif h == 'let' and len(x) == 4 and isinstance(x[1], str):
            v = self.expr(x[2], 'i' + path, env, lines, cached, {self.name})
            self.tail(x[3], 'b' + path, {**env, x[1]: v}, lines, cached)
        elif h == self.name:
            if len(x) - 1 != len(self.args(h)):
                raise Decline
            self.tails += 1
            self.requires.add(h)
            holds = [self.temp(self.expr(arg, op(path, i), env, lines, cached, {h}), lines) for i, arg in enumerate(x[1:])]
            lines.extend((f'(local.set $vr-p{i} {hold})' for i, hold in enumerate(holds)))
            lines.append('(br $vr-loop)')
        else:
            v = self.expr(x, path, env, lines, cached, {self.name})
            lines.append(f'(global.set $output {v})(global.set $args-staged (i32.const 0))(return (i32.const 0))')

    def build(self):
        params = self.args(self.name)
        if len(self.defs[self.name]) != 4:
            raise Decline
        core = []
        self.tail(self.defs[self.name][3], '_u-' + self.name, {key: get('vr-p' + str(i)) for i, key in enumerate(params)}, core, {})
        declarations = ''.join((f'(local ${v} i32)' for v in [*self.locals, *(f'vr-p{i}' for i in range(len(params))), 'vr-budget']))
        setup = ['(block $vr-miss (br_if $vr-miss (global.get $error-pending))(br_if $vr-miss (i32.eqz (call $binding-headroom)))']
        for n in sorted(self.requires):
            setup.append(f'(br_if $vr-miss (i32.eqz (call $self-target (global.get $fun-u-{n})(global.get $code-u-{n}))))')
        for i in range(len(params)):
            setup.extend([f"(local.set $vr-p{i} (global.get $arg-{'d' * i}p))", f'(br_if $vr-miss (i32.eqz (call $value-kind (local.get $vr-p{i}))))'])
        if self.tails:
            setup.append('(local.set $vr-budget (i32.const 8192))(loop $vr-loop (br_if $vr-miss (i32.eqz (local.tee $vr-budget (i32.sub (local.get $vr-budget)(i32.const 1)))))')
        return declarations + ''.join(setup) + ''.join(core) + (')' if self.tails else '') + ')'


def lower(s, defs, hook):
    # Literal handles are the sampler-visible objects in the original module.
    fields = set(re.findall('\\(global \\$(literal-[^ ()]+)', s))
    names = set(re.findall('\\(func \\$read-body-u-([^ ()]+)', s))
    names.update(n for n in defs if f"(func $step-u-{n} " in s)
    for name in sorted(names):
        if name not in defs:
            continue
        try:
            code = ReadCompiler(name, defs, fields).build()
        except Decline:
            continue
        target = ('read-body-u-' if '(func $read-body-u-' + name + ' ' in s else 'step-u-') + name
        s = hook(s, target, code)
    # Every argument has already passed value-kind. The emitter assigns fixed
    # ABI symbol handles to pair (9), symbol (17), char (25), and stream (153).
    helpers = """(func $validated-type (param $v i32)(result i32)
       (if (local.get $v)(then
          (if (i32.eqz (i32.and (local.get $v)(i32.const 7)))(then (return (i32.const 9))))
          (if (i32.eq (i32.and (local.get $v)(i32.const 7))(i32.const 2))(then (return (i32.const 25))))
          (if (i32.eq (i32.and (local.get $v)(i32.const 7))(i32.const 3))(then (return (i32.const 153))))))
       (i32.const 17))
    """
    for nm, off in [('car', 0), ('cdr', 4)]:
        helpers += f"""(func $validated-{nm} (param $v i32)(result i32)
         (if (i32.eqz (local.get $v))(then (return (i32.const 0))))
         (if (i32.and (local.get $v)(i32.const 7))(then (return (i32.const -1))))
         (local.set $v (i32.load offset={off} (local.get $v)))
         (if (result i32) (call $value-kind (local.get $v))(then (local.get $v))(else (i32.const -1))))"""
    s = s.replace("(func $live-aot", helpers + "\n(func $live-aot", 1)
    return s
