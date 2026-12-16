"""Derive an ordered list plan from a small, closed set of RBel definitions."""
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
PROGRAMS = ("roster", "shortlist", "walk")
BINDINGS = (*PROGRAMS, "eligible", "addresses", "collect", "active?", "email",
            "first", "rest", "filter", "map", "take", "bel/keep", "keep")


def read(text):
    """Read only the lists and bare atoms printed by this fixture."""
    stack = [[]]
    for token in re.findall(r"[()]|[^()\s]+", text):
        if token == "(":
            stack.append([])
        elif token == ")":
            form = tuple(stack.pop())
            stack[-1].append(form)
        else:
            stack[-1].append(token)
    [[value]] = stack
    return value


def snapshot():
    # Expand the pipeline with its actual macro in the same environment.
    forms = [f"(list '{name} {name})" for name in BINDINGS]
    expand = "(apply (caddr pipeline) (cdr (car (cdr (cdr (cdr (cdr roster)))))))"
    examples = [
        "nil", "((nil a))", "((t a) (nil b) (t a) (t c))",
        "((nil x) (t a) (t b) (t c) (t d) (t e) (t f) (t g) (t h) (t i) (t j) (t k))",
    ]
    calls = [f"({name} '{rows})" for rows in examples for name in PROGRAMS]
    output = subprocess.check_output(
        [ROOT / "coworkers/bin/rbel", "--eval-with", HERE / "addresses.rbel.md",
         *forms, expand, *calls], cwd=ROOT, text=True)
    results = list(map(read, output.splitlines()))
    env = dict(results[:len(forms)])
    *header, body = env["roster"]
    if body[0] != "pipeline":
        raise ValueError("expected a pipeline in the fixture")
    env["roster"] = (*header, results[len(forms)])
    return env, results[len(forms) + 1:]


def derive(env, entry):
    """Inline closed helpers. Keep recursive back edges as explicit calls."""
    def lower(expr, scope, path):
        if isinstance(expr, str):
            return scope.get(expr, expr)
        op, *args = expr
        op = scope.get(op, op)
        args = tuple(lower(arg, scope, path) for arg in args)
        # A recursive call can go through another binding of the same
        # closed definition (bel/keep calls keep).
        if op in env and env[op] in path:
            return ("recur", path.index(env[op]), *args)
        if op not in env:
            primitive = {"bel/car": "car", "bel/cdr": "cdr"}.get(op, op)
            return (primitive, *args)
        match env[op]:
            case ("lit", "clo", "nil", params, body) if len(params) == len(args):
                local = dict(zip(params, args))
            case _:
                raise ValueError(f"unsupported closure {op}")
        value = lower(body, local, (*path, env[op]))
        # Identify a traversal by what happens to the head, tail and count
        # on both branches. The helper and its parameters can have any names.
        depth = len(path)
        match value:
            case ("if", ("no", xs), "nil", test,
                  ("cons", head, yes), no) if len(args) == 2 and head == ("car", xs) and (
                      yes == no == ("recur", depth, args[0], ("cdr", xs))):
                return ("select", test, xs)
            case ("if", ("=", n, "0"), "nil", ("no", xs), "nil", test,
                  ("cons", item, yes), no) if (
                      yes == ("recur", depth, ("cdr", xs), ("-", n, "1"))
                      and no == ("recur", depth, ("cdr", xs), n)):
                return ("take", n, ("project", item, ("select", test, xs)))
        return value

    tree = lower((entry, "input"), {}, ())
    match tree:
        case ("bel/first", count, ("bel/map", callback, ("select", test, "input"))):
            item = lower((callback, ("car", "input")), {}, ())
        case ("take", count, ("project", item, ("select", test, "input"))):
            pass
        case _:
            raise ValueError(f"unsupported traversal {tree}")
    head = ("car", "input")
    fields = {("car", head): "flag", ("car", ("cdr", head)): "address"}
    if test not in fields or item not in fields or not isinstance(count, str) or not count.isdigit():
        raise ValueError("unsupported predicate, projection or limit")
    return ("take", int(count), ("project", fields[item], ("select", fields[test], "input")))


if __name__ == "__main__":
    env, results = snapshot()
    for name in PROGRAMS:
        print(name, derive(env, name))
