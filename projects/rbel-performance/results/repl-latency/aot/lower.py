import json
from itertools import chain
from pathlib import Path

root = Path(__file__).parent
paths = ("areas/rbel/repl.rbel.md", "areas/rbel/repl-reader.rbel.md")
compiled = frozenset("""
repl-line repl-plain-run repl-text-word repl-words
repl-run-example repl-finish-example repl-example-result repl-render-loaded
repl-reverse-onto repl-reverse repl-skip-space repl-space
repl-break-character repl-break repl-word-span repl-consumed-text
repl-expectation-marker repl-read-example repl-read-forms repl-read
reader-ok reader-error reader-skip-comment reader-skip reader-word
reader-more reader-done reader-accept reader-open reader-in-list reader-dispatch
reader-step reader-iterate reader-form
""".split())
fallback = frozenset("""reader-close reader-deliver reader-character reader-string
repl-render rbel-evaluate-form repl-finish-example""".split())
named_chars = {r"\lf": r"\n", r"\tab": r"\t", r"\cr": r"\r", r"\bel": r"\x07", r"\sp": " "}

def tokens(source):
    i = 0
    while i < len(source):
        c = source[i]
        if c.isspace():
            i += 1
        elif c == ";":
            j = source.find("\n", i)
            i = len(source) if j < 0 else j
        elif c == chr(92) and i + 1 < len(source) and not source[i+1].isalpha():
            yield source[i:i+2]
            i += 2
        elif c in "()":
            yield c
            i += 1
        elif c == '"':
            j = i + 1
            while source[j] != '"':
                j += 2 if source[j] == chr(92) else 1
            yield source[i:j+1]
            i = j + 1
        else:
            j = i + 1
            while j < len(source) and not source[j].isspace() and source[j] not in "();":
                j += 1
            yield source[i:j]
            i = j

def parse(items):
    tok = next(items)
    if tok != "(":
        assert tok != ")"
        return tok
    children = []
    while (tok := next(items)) != ")":
        children.append(parse(chain([tok], items)) if tok == "(" else tok)
    return children

def read_defs():
    sources = [(root / file).read_text() for file in paths]
    for name in sorted(compiled):
        matches = [s[s.index("(def " + name + " ("):] for s in sources if "(def " + name + " (" in s]
        assert len(matches) == 1, name
        definition, actual, params, body = parse(iter(tokens(matches[0])))
        assert definition == "def" and actual == name
        yield name, params, body

def lower_if(clauses):
    if len(clauses) <= 1:
        return clauses[0] if clauses else "nil"
    return ["rbel-branch", clauses[0], clauses[1], lower_if(clauses[2:])]

def call_name(op):
    return op.replace("-", "_")

def text_literal(token):
    return json.dumps(json.loads(token), ensure_ascii=False)

symbol_indices = {}

def constant(name):
    return f"constant({symbol_indices.setdefault(name, len(symbol_indices))})"

def includes(form, value):
    return any(includes(arg, value) for arg in form) if isinstance(form, list) else form == value

def replace_form(form, old, new):
    if form == old:
        return new
    return [replace_form(arg, old, new) for arg in form] if isinstance(form, list) else form

class Lower:
    def __init__(self, name, params):
        self.name = name
        self.params = {arg: f"v_{i}" for i, arg in enumerate(params)}
        self.index = len(self.params)

    def slot(self):
        result = f"v_{self.index}"
        self.index += 1
        return result

    def borrow(self, form, slots):
        return "&" + slots[form] if isinstance(form, str) and form in slots else "&(" + self.expr(form, slots) + ")"

    def expr(self, form, slots):
        if isinstance(form, str):
            if form in slots:
                return slots[form] + ".clone()"
            if form == "nil":
                return "Value::Nil"
            if form == "t":
                return constant("t")
            if form[0] == "'":
                return constant(form[1:])
            if form[0] == '"':
                return f"super::super::text_value({text_literal(form)})"
            if form in named_chars:
                return f"Value::Character('{named_chars[form]}')"
            if form.startswith(chr(92)) and len(form) == 2:
                char = form[1].replace(chr(92), chr(92)*2).replace("'", chr(92)+"'")
                return f"Value::Character('{char}')"
            raise ValueError(form)

        op, *args = form
        sub = lambda item: self.expr(item, slots)
        ref = lambda item: self.borrow(item, slots)
        cond = lambda item: self.test(item, slots)
        if op == "if":
            return sub(lower_if(args))
        if op == "rbel-branch":
            test, yes, no = args
            return f"if {cond(test)} {{ {sub(yes)} }} else {{ {sub(no)} }}"
        if op in ("car", "cdr"):
            return f"{op}({ref(args[0])})?"
        if op == "cadr":
            return f"car(&cdr({ref(args[0])})?)?"
        if op == "join":
            return f"Value::pair({', '.join(map(sub, args))})"
        if op == "list":
            return f"list([{', '.join(map(sub, args))}])"
        if op == "repl-host" and args[0] == "'space":
            return f"space({ref(args[1])})"
        if op == "repl-host":
            vs = ", ".join(map(sub, args))
            return f"host(evaluator, &[{vs}])?"
        if op in compiled and op not in fallback and op not in slots:
            vals = ", ".join(map(sub, args))
            values = self.slot()
            return f"{{ let {values} = [{vals}]; {call_name(op)}(evaluator, &{values})? }}"
        if op in fallback and op not in slots:
            vals = ", ".join(map(sub, args))
            values = self.slot()
            return f"{{ let {values} = vec![{vals}]; evaluator.runtime_call(\"{op}\", {values})? }}"
        if op in ("no", "id"):
            return f"truth({cond(form)})"
        raise ValueError((op, form))

    def test(self, form, slots):
        if isinstance(form,list):
            op, *args = form
            if op in ("and", "or"):
                return "(" + (" && " if op=="and" else " || ").join(self.test(arg,slots) for arg in args) + ")"
            if op == "no":
                return f"!({self.test(args[0], slots)})"
            if op == "id":
                a, b = args
                if isinstance(b, str) and b.startswith("'"):
                    return f"matches!({self.borrow(a,slots)}, Value::Symbol(name) if name.as_ref() == {json.dumps(b[1:])})"
                return f"identical({self.borrow(a,slots)}, {self.borrow(b,slots)})"
        return f"!matches!({self.borrow(form,slots)}, Value::Nil)"

    def emit(self, form, slots, indent):
        line = lambda txt: "    " * indent + txt
        if isinstance(form, list) and form[0] == "if":
            form = lower_if(form[1:])
        if isinstance(form, list) and form[0] == "let":
            _, name, expression, body = form
            slot = self.slot()
            return [line(f"let {slot} = {self.expr(expression, slots)};"),
                    *self.emit(body, {**slots, name: slot}, indent)]
        if isinstance(form, list) and form[0] == "repl-let":
            _, names, value, body = form
            cursor = self.slot()
            out = [line(f"let {cursor} = {self.expr(value, slots)};")]
            nested = slots.copy()
            for index, name in enumerate(names):
                slot = self.slot()
                nested[name] = slot
                out.append(line(f"let {slot} = car(&{cursor})?;"))
                if index+1 < len(names):
                    rest = self.slot()
                    out.append(line(f"let {rest} = cdr(&{cursor})?;"))
                    cursor = rest
            return out + self.emit(body, nested, indent)
        if isinstance(form, list) and form[0] == "rbel-branch":
            _, condition, yes, no = form
            return [line("if " + self.test(condition, slots) + " {"),
                    *self.emit(yes, slots, indent+1), line("} else {"),
                    *self.emit(no, slots, indent+1), line("}")]
        if isinstance(form, list) and form[0] == self.name:
            values = [self.expr(arg,slots) for arg in form[1:]]
            assert len(values) == len(self.params)
            changed = [(k,v) for k,v in zip(self.params.values(),values) if v != k + ".clone()"]
            if len(changed) == 1:
                return [line(f"{changed[0][0]} = {changed[0][1]};"), line("continue;")]
            names = ", ".join(k for k,v in changed)
            data = ", ".join(v for k,v in changed)
            return [line(f"({names}) = ({data});"), line("continue;")]
        return [line(f"return Ok({self.expr(form, slots)});")]

    def reversed_accumulator(self, form):
        if isinstance(form, list) and form[0] == "if":
            form = lower_if(form[1:])
        if not isinstance(form, list) or form[0] != "rbel-branch":
            return None
        _, condition, stop, recur = form
        if not isinstance(recur, list) or recur[0] != self.name:
            return None
        names = list(self.params)
        args = recur[1:]
        if len(args) != len(names) or not names:
            return None
        accumulator = names[-1]
        terminal = ["repl-reverse", accumulator]
        if not includes(stop, "repl-reverse") or includes(condition, accumulator):
            return None
        replacement = replace_form(stop, terminal, "captured-list")
        if replacement == stop or includes(replacement, accumulator):
            return None
        join = args[-1]
        if not isinstance(join, list) or len(join) != 3 or join[0] != "join" or join[2] != accumulator:
            return None
        item = join[1]
        if includes(item, accumulator) or any(includes(arg, accumulator) for arg in args[:-1]):
            return None
        remaining = {name:self.params[name] for name in names[:-1]}
        capture = self.slot()
        pending = self.slot()
        items = self.slot()
        output = {**remaining, "captured-list": capture}
        captures = []
        for name, arg in zip(names[:-1], args[:-1]):
            slot = self.params[name]
            compiled = self.expr(arg, remaining)
            if compiled != slot + ".clone()":
                captures.append((slot, compiled))
        bindings = ", ".join(slot for slot, _ in captures)
        temporaries = [self.slot() for _ in captures]
        operations = ", ".join(temporaries)
        updates = [f"        let {slot} = {value};" for slot, (_, value) in zip(temporaries, captures)]
        return [f"    let mut {pending} = Vec::with_capacity(16);",
                "    loop {",
                f"        if {self.test(condition, remaining)} {{",
                f"            let {items} = Value::list({pending}.into_iter(), Value::Nil);",
                f"            let {capture} = repl_reverse_onto(evaluator, &[{self.params[accumulator]}.clone(), {items}])?;",
                *self.emit(replacement, output, 3),
                "        }",
                *updates,
                f"        {pending}.push({self.expr(item, remaining)});",
                f"        ({bindings}) = ({operations});",
                "    }"]

    def render(self, form):
        body = self.reversed_accumulator(form) or ["    loop {", *self.emit(form, self.params, 2), "    }"]
        out = ["#[allow(unused_variables, unused_mut, unused_parens, clippy::never_loop)]",
               f"fn {call_name(self.name)}(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {{"]
        for i, slot in enumerate(self.params.values()):
            out.append(f"    let mut {slot} = args[{i}].clone();")
        return out + body + ["}", ""]

def render():
    out, table = [], []
    for name, params, body in read_defs():
        out.extend(Lower(name, params).render(body))
        table.append(f'    ("{name}", {len(params)}, {call_name(name)}),')
    symbols = ", ".join(f"super::symbol({json.dumps(name)})" for name in symbol_indices)
    storage = [f"thread_local! {{ static CONSTANTS: [Value; {len(symbol_indices)}] = [{symbols}]; }}",
               "fn constant(index: usize) -> Value { CONSTANTS.with(|values| values[index].clone()) }"]
    return "\n".join(storage + out + ["const NATIVE: &[(&str, usize, Native)] = &[", *table, "];", ""])

(root / "coworkers/rbel-bootstrap/aot_generated.rs").write_text(render())
