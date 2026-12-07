"""Lower the evaluator's checked Bel library operations to direct Wasm calls."""

import json
import re
import subprocess

from shapes import unpack_pairs


SOURCES = ("bel-values.rbel.md", "bel-frames.rbel.md", "bel-fast.rbel.md", "bel-fast-char.rbel.md", "bel-world.rbel.md")
HELPERS = set("""
    bf-fast bf-fast-extra bf-fast-scope mx-third mx-second mx-fourth mx-fifth
    mx-member mx-assoc mx-count-is bf-fast-equal bf-fast-tree bf-fast-mul
    bf-fast-product bf-fast-proper mx-reverse bf-return bf-task bf-fast-factor
    bf-fast-factors bf-fast-quotient mx-append bf-fast-div bf-fast-real-ratio
    bf-fast-number bf-fast-shape bf-fast-units bf-fast-unit-elements bf-fast-list
    bf-fast-proper-test bf-fast-no bf-fast-prefix bf-fast-drop mx-tag
    bf-fast-lists-ok bf-fast-div-ok bf-fast-snap-ok
""".split())
PRIMITIVES = {"car": "lk_head", "cdr": "lk_tail", "id": "lk_id", "type": "lk_type",
              "join": "lk_cons", "mx-pair": "lk_pair"}
MISS = "lk_missing()"


def name(label):
    return "lk_" + re.sub(r"[^a-zA-Z0-9_]", lambda m: "_" + format(ord(m[0]), "x"), label)


def operand(path, index):
    # These paths name the original literal globals in the self-hosted emitter.
    return "a" + "d" * index + path


class Library:
    def __init__(self, definitions):
        self.definitions = definitions
        self.literals = {}

    def signature(self, label):
        params = self.definitions[label][2] or []
        args = ",".join(f"V p{i}" for i in range(len(params))) or "void"
        return f"static V {name(label)}({args})"

    def expression(self, form, path, env):
        if form is None:
            return "0"
        if form == "t":
            return "1"
        if isinstance(form, dict):
            return str((ord(form["char"]) << 3) | 2)
        if isinstance(form, str):
            return env.get(form, MISS)
        if not form:
            return "0"
        head = form[0]
        if isinstance(head, dict) or head in ("quote", "lit"):
            literal = "lconst_" + ("literal-" + path).encode().hex()
            self.literals[literal] = True
            return literal + "()"
        if not isinstance(head, str):
            return MISS
        if head == "let":
            _, var, value, body = form
            local = "v_" + path.split("_u-")[0]
            rhs = self.expression(value, "i" + path, env)
            result = self.expression(body, "b" + path, {**env, var: local})
            return f"({{V {local}={rhs};{result};}})"
        args = [self.expression(arg, operand(path, i), env) for i, arg in enumerate(form[1:])]
        if head == "if":
            value = args[-1] if len(args) % 2 else "0"
            for i in reversed(range(len(args) // 2)):
                value = f"({args[2*i]}?{args[2*i+1]}:{value})"
            return value
        if head == "do":
            return "(" + ",".join(args) + ")"
        if head == "mx-list":
            tail = "0"
            for arg in reversed(args):
                tail = f"lk_cons({arg},{tail})"
            return tail
        # Resolve guards against the same live bindings as the evaluator.
        if head == "bf-fast-plan":
            return "rh(rfastslot())"
        if head == "bf-fast-equality-ok":
            return "certified()"
        if head == "bf-fast-guard":
            return f"lk_guard({args[0]},{args[1]},{args[2]},{args[3]})"
        if head == "bf-fast-number-ok":
            return f'lk_guard_text("number-predicate",{args[1]})'
        if head in ("bw-global", "mx-global-binding"):
            return f"lk_gcell({args[0]})"
        if path == "ib_u-bf-fast" and form == ["mx-assoc", "function", ["car", "cache"]]:
            return "lk_match"
        definition = self.definitions.get(head)
        if not args and definition and len(definition) == 4 and not definition[2]:
            body = definition[3]
            if isinstance(body, list) and body and body[0] in ("quote", "lit"):
                return self.expression(body, "_u-" + head, {})
        if head in PRIMITIVES:
            return f"{PRIMITIVES[head]}({','.join(args)})"
        if head in HELPERS and len(args) == len(self.definitions[head][2] or []):
            return f"{name(head)}({','.join(args)})"
        return MISS

    def body(self, label):
        params = self.definitions[label][2] or []
        lines = [self.signature(label) + "{", "again: if(lk_failed || ++lk_work>16000)return lk_missing();"]

        def tail(form, path, env, pad=" "):
            head = form[0] if isinstance(form, list) and form else None
            if head == "if":
                terms = form[1:]
                for i in range(0, len(terms) - 1, 2):
                    test = self.expression(terms[i], operand(path, i), env)
                    lines.append(pad + f"if({test}){{")
                    tail(terms[i + 1], operand(path, i + 1), env, pad + " ")
                    lines.append(pad + "}")
                if len(terms) % 2:
                    tail(terms[-1], operand(path, len(terms) - 1), env, pad)
                else:
                    lines.append(pad + "return 0;")
            elif head == "let":
                _, var, value, body = form
                local = "v_" + path.split("_u-")[0]
                lines.append(pad + f"V {local}=" + self.expression(value, "i" + path, env) + ";")
                tail(body, "b" + path, {**env, var: local}, pad)
            elif head == label:
                for i, arg in enumerate(form[1:]):
                    lines.append(pad + f"V temp{i}=" + self.expression(arg, operand(path, i), env) + ";")
                lines.extend(pad + f"p{i}=temp{i};" for i in range(len(params)))
                lines.append(pad + "goto again;")
            else:
                lines.append(pad + "return " + self.expression(form, path, env) + ";")

        tail(self.definitions[label][3], "_u-" + label, {p: f"p{i}" for i, p in enumerate(params)})
        return "\n".join([*lines, "}"])

    def render(self):
        bodies = [self.body(label) for label in sorted(HELPERS)]
        imports = [f"extern V {literal}(void);" for literal in self.literals]
        declarations = [self.signature(label) + ";" for label in sorted(HELPERS)]
        return "\n".join([*imports, *declarations, *bodies])


def read_definitions(compiler, sources):
    definitions = {}
    for filename in SOURCES:
        forms = unpack_pairs(json.loads(subprocess.check_output([compiler, "read", sources / filename])))
        definitions.update({f[1]: f for f in forms if isinstance(f, list) and f and f[0] == "def"})
    return definitions


def generate(compiler, sources, output):
    definitions = read_definitions(compiler, sources)
    output.write_text(Library(definitions).render())
    return definitions
