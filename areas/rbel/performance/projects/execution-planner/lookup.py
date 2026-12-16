"""Recognize ordered lookups inside pure, closed corpus expressions."""
from dataclasses import dataclass, replace
import subprocess

from experiment import HERE, ROOT, read


# These names select fixture definitions to read. Recognition uses their bodies.
ENTRIES = ("intersection", "shared", "offices", "locations", "counts", "neighbors", "next-name",
           "pending-name", "oldest", "adjacent", "contains-value")
BINDINGS = (*ENTRIES, "unique", "length", "department", "waiting", "first",
            "rest", "filter", "map")


def snapshot():
    output = subprocess.check_output(
        [ROOT / "coworkers/bin/rbel", "--eval-with", HERE / "corpus.rbel.md",
         *BINDINGS], cwd=ROOT, text=True)
    return dict(zip(BINDINGS, map(read, output.splitlines()), strict=True))


@dataclass(frozen=True)
class Lookup:
    source: tuple
    key: str          # field on the candidate, or the whole value
    comparison: str   # structural equality or identity
    probe: tuple      # may depend on an enclosing row
    demand: str       # exists, first, all, count
    visits: str       # how far ordinary evaluation runs the predicate


def lookup(source, row, predicate, demand, visits):
    match predicate:
        case ("=" | "id" as comparison, left, right):
            for candidate, probe in ((left, right), (right, left)):
                for key in ("value", "car", "cadr"):
                    if candidate != (row if key == "value" else (key, row)):
                        continue
                    # A probe must be independent of this lookup's candidate.
                    base = probe
                    while isinstance(base, tuple) and base[0] in ("car", "cadr", "cdr"):
                        base = base[1]
                    if isinstance(base, tuple) and base[0] in ("arg", "literal", "row") and base != row:
                        return Lookup(source, key, comparison, probe, demand, visits)
    raise ValueError("expected a key compared with an independent probe")


def derive(env, entry):
    """Keep surrounding operations so an existence check never replaces its caller."""
    def definition(name):
        match env.get(name):
            case ("lit", "clo", "nil", tuple() as params, body) if all(
                    isinstance(x, str) for x in params) and len(set(params)) == len(params):
                return params, body
        raise ValueError(f"unsupported definition {name}")

    def lower(expr, scope, depth, level):
        if isinstance(expr, str):
            if expr in scope:
                return scope[expr]
            if expr in env:
                return expr
            raise ValueError(f"unknown value {expr}")
        op, *args = expr
        if op in scope:
            raise ValueError("shadowed operator")
        if op == "quote" and len(args) == 1 and isinstance(args[0], str):
            return ("literal", args[0])
        if op == "fn" and len(args) == 2 and len(args[0]) == 1:
            return ("lambda", args[0][0], args[1], scope)
        if op == "apply" and len(args) == 2 and args[0] == "bel/append":
            return ("flatten", lower(args[1], scope, depth, level))
        return call(op, tuple(lower(x, scope, depth, level) for x in args), depth, level)

    def call(op, args, depth, level):
        if op in env:
            params, body = definition(op)
            local = dict(zip(params, args, strict=True))
            if depth >= 32:
                raise ValueError("expansion limit exceeded")
            depth += 1
            # Recognize an early return and a tail step on the same list.
            match body:
                case ("if", ("no", xs), "nil", test, result, step) if (
                        xs in params and step == (op, *(
                            ("cdr", p) if p == xs else p for p in params))):
                    row = ("row", level)
                    # Bind the current head symbolically. Reject any other use
                    # of the remaining list in a predicate or projection.
                    remaining = object()

                    def bind_head(form):
                        if form == ("car", remaining):
                            return row
                        if isinstance(form, tuple):
                            return tuple(map(bind_head, form))
                        if form is remaining:
                            raise ValueError("predicate depends on the remaining list")
                        return form

                    predicate = bind_head(lower(test, {**local, xs: remaining}, depth, level))
                    match result:
                        case ("cdr" | "cadr" as field, head) if head == ("car", xs):
                            return (field, lookup(local[xs], row, predicate, "first", "until-match"))
                    raise ValueError("unsupported projection")
                case ("if", xs, ("if", test, "t", step)) if (
                        len(params) == 2 and xs == params[1]
                        and test == ("=", params[0], ("car", xs))
                        and step == (op, params[0], ("cdr", xs))):
                    return Lookup(args[1], "value", "=", args[0], "exists", "until-match")
            return lower(body, local, depth, level)

        # Fixed library operations in a fresh corpus environment.
        op = {"bel/car": "car", "bel/cdr": "cdr"}.get(op, op)
        match op, args:
            case ("bel/map" | "bel/keep" | "find"), (callback, source):
                row = ("row", level)
                match callback:
                    case ("lambda", param, body, captured):
                        value = lower(body, {**captured, param: row}, depth, level + 1)
                    case str():
                        value = call(callback, (row,), depth, level + 1)
                    case _:
                        raise ValueError("unsupported callback")
                if op == "bel/map":
                    return ("map", source, value)
                if op == "find":
                    return lookup(source, row, value, "first", "until-match")
                if isinstance(value, tuple) and value[0] == "suffix":
                    value = Lookup(value[1], "value", "=", value[2], "exists", "until-match")
                if isinstance(value, Lookup) and value.demand == "exists":
                    return ("filter", source, value)
                return lookup(source, row, value, "all", "full")
            case "bel/mem", (probe, source):
                # mem returns a suffix. Only a predicate may discard that suffix.
                return ("suffix", source, probe)
            case ("car" | "bel/len"), (Lookup(demand="all") as matches,):
                return replace(matches, demand="first" if op == "car" else "count")
            case ("car" | "cadr" | "cdr" | "bel/dedup"), (_,):
                return (op, *args)
            case ("=" | "id" | "list"), (_, _):
                return (op, *args)
        raise ValueError(f"unsupported operation {op}")

    params, _ = definition(entry)
    return call(entry, tuple(("arg", i) for i in range(len(params))), 0, 0)


def lookups(plan):
    if isinstance(plan, Lookup):
        yield plan
        yield from lookups(plan.source)
    elif isinstance(plan, tuple):
        for child in plan[1:]:
            yield from lookups(child)


if __name__ == "__main__":
    bindings = snapshot()
    for name in ENTRIES:
        for node in lookups(derive(bindings, name)):
            print(f"{name:16} {node.demand:7} {node.visits:12} "
                  f"{node.source} by {node.key} {node.comparison} {node.probe}")
