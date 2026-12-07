"""Check a library macro's expanded code with opaque callback results.

A successful check establishes a fresh result spine in callback order for each
admitted trip count. An unknown branch, read of an opaque result, escaping
location or observable mutation excludes the macro from this optimization.
"""

from dataclasses import dataclass
from functools import lru_cache
import gzip
import json
import sys


class Unsupported(ValueError):
    pass


@dataclass(eq=False)
class Pair:
    head: object
    tail: object


@dataclass(eq=False)
class Output:
    index: int


@dataclass(frozen=True)
class Global:
    name: str


@dataclass(eq=False)
class Closure:
    params: list
    body: list
    env: dict


def pairs(items, tail=None):
    for value in reversed(items):
        tail = Pair(value, tail)
    return tail


def elements(xs):
    values = []
    while isinstance(xs, Pair):
        values.append(xs.head)
        xs = xs.tail
    if xs is not None:
        raise Unsupported("improper list or inspection of an opaque result")
    return values


def field(x, tail):
    if x is None:
        return None
    if isinstance(x, Pair):
        return x.tail if tail else x.head
    raise Unsupported("field read on an opaque value")


def truth(x):
    if isinstance(x, Output):
        raise Unsupported("branch on a callback result")
    return x is not None


class Library:
    def __init__(self, reference):
        graph = json.loads(gzip.decompress(reference.read_bytes()))
        self.roots, self.symbols, self.nodes = graph["roots"], graph["symbols"], graph["pairs"]

    @lru_cache(maxsize=None)
    def datum(self, word):
        if word < 0:
            return Pair(*(self.datum(child) for child in self.nodes[~word]))
        if word == 0:
            return None
        if word & 7 == 1:
            return self.symbols[word >> 3]
        raise Unsupported("unknown library literal")

    def resolve(self, name):
        if name == "t":
            return name
        if name == "apply":
            return Global(name)
        if name not in self.roots:
            raise Unsupported("unbound variable: " + name)
        word = self.roots[name]
        if word >= 0:
            return self.datum(word)
        head, tail = self.nodes[~word]
        if tail < 0 and self.datum(head) == "lit":
            tag = self.nodes[~tail][0]
            if self.datum(tag) in ("clo", "prim"):
                return Global(name)
        raise Unsupported("unknown global value: " + name)

    def integer(self, index):
        fields = elements(self.datum(~index))
        if len(fields) != 4 or fields[:2] != ["lit", "num"]:
            raise Unsupported("non-numeric constant")
        real, imag = elements(fields[2]), elements(fields[3])
        if (len(real) != 3 or len(imag) != 3 or real[0] != "+" or
                imag[:2] != ["+", None] or elements(real[2]) != ["t"] or elements(imag[2]) != ["t"]):
            raise Unsupported("non-integer constant")
        magnitude = elements(real[1])
        if any(x != "t" for x in magnitude):
            raise Unsupported("non-unary magnitude")
        return len(magnitude)

    @lru_cache(maxsize=None)
    def procedure(self, name):
        word = self.roots.get(name)
        fields = []
        while word is not None and word < 0 and len(fields) < 6:
            child, word = self.nodes[~word]
            fields.append(child)
        if (len(fields) != 5 or word != 0 or fields[2] or
                self.datum(fields[0]) != "lit" or self.datum(fields[1]) != "clo"):
            raise Unsupported("unknown library function: " + name)
        return self.datum(fields[3]), self.datum(fields[4])


class Evaluation:
    def __init__(self, library, count):
        self.library, self.count = library, count
        self.outputs, self.locations = [], set()
        self.bound_reads = self.writes = self.locked = 0

    def bind(self, env, pattern, value):
        if isinstance(pattern, str):
            cell = Pair(pattern, value)
            env[pattern] = cell
            self.locations.add(cell)
        elif isinstance(pattern, list):
            values = elements(value)
            if len(values) != len(pattern):
                raise Unsupported("destructuring arity")
            for name, item in zip(pattern, values):
                self.bind(env, name, item)
        else:
            raise Unsupported("parameter pattern")

    def apply(self, fn, values):
        if isinstance(fn, Closure):
            env = fn.env.copy()
            self.bind(env, fn.params, pairs(values))
            return self.body(fn.body, env)
        if not isinstance(fn, Global):
            raise Unsupported("unknown call")
        name = fn.name
        if name == "apply" and len(values) >= 2:
            return self.apply(values[0], values[1:-1] + elements(values[-1]))
        if name == "join" and len(values) == 2:
            return Pair(*values)
        if name in ("car", "cdr") and len(values) == 1:
            return field(values[0], name == "cdr")
        if name == "xdr" and len(values) == 2 and isinstance(values[0], Pair) and values[0] in self.locations:
            values[0].tail = values[1]
            self.writes += 1
            return values[1]
        if name == "id" and len(values) == 2:
            if any(isinstance(v, (Global, Closure, Output, int)) for v in values):
                raise Unsupported("unresolved identity")
            a, b = values
            return "t" if a is b or (type(a) is str and a == b) else None
        if name == "=" and len(values) == 2 and all(type(v) is str for v in values):
            return "t" if values[0] == values[1] else None
        if name in ("+", "<=") and len(values) == 2 and all(type(v) is int for v in values):
            if name == "+":
                return sum(values)
            return "t" if values[0] <= values[1] else None
        params, body = self.library.procedure(name)
        if isinstance(params, str):
            env = {params: pairs(values)}
        else:
            names = elements(params)
            if len(names) != len(values) or any(type(n) is not str for n in names):
                raise Unsupported("library parameters")
            env = dict(zip(names, values))
        return self.library_form(body, env)

    def conditional(self, arms, evaluate):
        for i in range(0, len(arms) - 1, 2):
            if truth(evaluate(arms[i])):
                return evaluate(arms[i + 1])
        return evaluate(arms[-1]) if len(arms) % 2 else None

    def library_form(self, expr, env):
        if expr is None:
            return None
        if isinstance(expr, str):
            return env[expr] if expr in env else self.library.resolve(expr)
        op, *args = elements(expr)
        if op == "if":
            return self.conditional(args, lambda a: self.library_form(a, env))
        if op == "quote" and len(args) == 1:
            return args[0]
        return self.apply(self.library_form(op, env), [self.library_form(a, env) for a in args])

    def body(self, forms, env):
        result = None
        for form in forms:
            result = self.form(form, env)
        return result

    def form(self, expr, env):
        if expr is None:
            return None
        if isinstance(expr, str):
            if expr in env:
                return env[expr].tail
            if expr == "lock" and self.locked:
                raise Unsupported("observable dynamic binding")
            if expr in ("hole0", "hole1"):
                if self.locked:
                    raise Unsupported("callback under a dynamic binding")
                if expr == "hole0":
                    self.bound_reads += 1
                    return self.count
                if self.bound_reads != 1:
                    raise Unsupported("callback before trip count")
                result = Output(len(self.outputs))
                self.outputs.append(result)
                if len(self.outputs) > self.count:
                    raise Unsupported("too many callbacks")
                return result
            return self.library.resolve(expr)
        if isinstance(expr, dict):
            if "q" in expr and type(expr["q"]) is str:
                return expr["q"]
            if "ref" in expr:
                return self.library.integer(expr["ref"])
            raise Unsupported("unknown datum")
        op, *args = expr
        if isinstance(op, str) and op not in env:
            if op in ("fn", "rfn"):
                recursive = op == "rfn"
                params, *body = args[int(recursive):]
                closure = Closure(params or [], body, env.copy())
                if recursive:
                    self.bind(closure.env, args[0], closure)
                return closure
            if op == "if":
                return self.conditional(args, lambda a: self.form(a, env))
            if op == "do":
                return self.body(args, env)
            if op in ("let", "with", "withs"):
                flat, body = (args[:2], args[2:]) if op == "let" else (args[0] or [], args[1:])
                if len(flat) % 2:
                    raise Unsupported("unpaired binding")
                inner = env.copy()
                for name, form in zip(flat[::2], flat[1::2]):
                    value = self.form(form, inner if op == "withs" else env)
                    self.bind(inner, name, value)
                return self.body(body, inner)
            if op == "dyn" and len(args) == 3 and args[:2] == ["lock", "t"]:
                self.locked += 1
                result = self.form(args[2], env)
                self.locked -= 1
                return result
            if op == "where" and len(args) == 1 and type(args[0]) is str and args[0] in env:
                return pairs([env[args[0]], "d"])
        return self.apply(self.form(op, env), [self.form(arg, env) for arg in args])


def generate(expansion, reference, output, limit=32):
    lib = Library(reference)
    macro = json.loads(expansion.read_text())
    sys.setrecursionlimit(max(12000, sys.getrecursionlimit()))
    for count in range(limit + 1):
        run = Evaluation(lib, count)
        result = elements(run.form(macro["expression"], {}))
        if (run.bound_reads != 1 or len(result) != count or len(run.outputs) != count or
                any(x is not y for x, y in zip(result, run.outputs)) or bool(run.writes) != bool(count)):
            raise Unsupported("loop result, effects or evaluation order")
    deps = sorted(set(macro["dependencies"]) & set(lib.symbols))
    flags = ",".join(f"[{lib.symbols.index(dep)}]=1" for dep in deps)
    output.write_text(f"#define AC_MACRO {~lib.roots[macro['name']]}\n#define AC_LIMIT {limit}\n"
                      f"static const char ac_dependency[SR_COUNT] = {{{flags}}};\n")
