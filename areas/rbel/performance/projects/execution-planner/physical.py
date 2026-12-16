"""Competing physical plans for the closed, pure ordered lookup experiment.

Values are symbols (str), proper lists (tuples, including () for nil), and
integer counts. Each execution owns its indexes. No RBel state is changed.
"""
from dataclasses import dataclass
from statistics import median
from timeit import repeat

from lookup import Lookup, derive, lookups, snapshot


@dataclass
class Work:
    probes: int = 0
    scanned: int = 0
    built: int = 0
    keys: int = 0


def field(value, key):
    if key == "value":
        return value
    if not isinstance(value, tuple):
        raise ValueError("expected a proper list")
    if key == "cdr":
        return value[1:]
    pos = {"car": 0, "cadr": 1}[key]
    return value[pos] if len(value) > pos else ()


def token(value, comparison):
    # Symbols compare by name. Nonempty lists have distinct identities.
    if comparison == "id" and isinstance(value, tuple) and value:
        return id(value)
    return value


def scan(node, source, probe, work):
    matches = []
    count = 0
    first = ()
    for row in source:
        work.scanned += 1
        if token(field(row, node.key), node.comparison) != probe:
            continue
        if count == 0:
            first = row
        count += 1
        if node.demand == "all":
            matches.append(row)
        if node.visits == "until-match":
            break
    if node.demand == "exists":
        return "t" if count else ()
    if node.demand == "first":
        return first
    return count if node.demand == "count" else tuple(matches)


def build(node, source, work):
    table = {}
    for row in source:
        work.built += 1
        k = token(field(row, node.key), node.comparison)
        match node.demand:
            case "exists":
                table[k] = "t"
            case "first":
                table.setdefault(k, row)
            case "count":
                table[k] = table.get(k, 0) + 1
            case "all":
                table.setdefault(k, []).append(row)
    work.keys = len(table)
    if node.demand == "all":
        return {k: tuple(rows) for k, rows in table.items()}
    return table


@dataclass(frozen=True)
class Plan:
    tree: tuple | Lookup
    strategy: str

    def run(self, *args):
        work = Work()
        table = None

        def evaluate(expr, rows=()):
            nonlocal table
            if isinstance(expr, Lookup):
                source = evaluate(expr.source, rows)
                probe = token(evaluate(expr.probe, rows), expr.comparison)
                work.probes += 1
                if self.strategy == "scan":
                    return scan(expr, source, probe, work)
                if table is None:
                    table = build(expr, source, work)
                return table.get(probe, 0 if expr.demand == "count" else ())

            match expr:
                case ("arg", i):
                    return args[i]
                case ("row", i):
                    return rows[i]
                case ("literal", symbol):
                    return symbol
                case ("car" | "cadr" | "cdr" as name, x):
                    return field(evaluate(x, rows), name)
                case ("list", a, b):
                    return (evaluate(a, rows), evaluate(b, rows))
                case ("map", xs, body):
                    return tuple(evaluate(body, (*rows, x)) for x in evaluate(xs, rows))
                case ("filter", xs, test):
                    return tuple(x for x in evaluate(xs, rows) if evaluate(test, (*rows, x)))
                case ("flatten", xs):
                    return tuple(x for group in evaluate(xs, rows) for x in group)
                case ("bel/dedup", xs):
                    return tuple(dict.fromkeys(evaluate(xs, rows)))
            raise ValueError(f"unsupported expression {expr}")

        return evaluate(self.tree), work


def candidates(tree, *, pure_total=False):
    """One lookup over one argument fixed for this call. Never index unknown effects."""
    node, = lookups(tree)
    if (node.key not in ("value", "car", "cadr") or node.comparison not in ("=", "id")
            or node.demand not in ("exists", "first", "count", "all")
            or node.visits not in ("full", "until-match")
            or (node.visits == "until-match" and node.demand in ("count", "all"))):
        raise ValueError("unsupported lookup")
    plans = [Plan(tree, "scan")]
    if pure_total and node.source[0] == "arg":
        plans.append(Plan(tree, "index"))
    return plans


def compare(tree, inputs):
    plans = candidates(tree, pure_total=True)
    results = [plan.run(*inputs) for plan in plans]
    if results[0][0] != results[1][0]:
        raise AssertionError("plans disagree")
    for plan, (_, work) in zip(plans, results):
        # Time full calls, including a fresh index, with no cross-call cache.
        calls = 5
        samples = repeat(lambda: plan.run(*inputs), repeat=7, number=calls)
        micros = median(samples) * 1_000_000 / calls
        print(f"{plan.strategy:5}  {micros:9.1f} us  {work}")


if __name__ == "__main__":
    env = snapshot()
    data = tuple(f"k{i}" for i in range(1024))
    membership = derive(env, "intersection")
    for label, probes in [
        ("One early match", data[:1]),
        ("Eight early matches", data[:8]),
        ("Eight late matches", data[-8:]),
        ("64 early matches", data[:64]),
        ("64 late matches", data[-64:]),
        ("64 misses", tuple(f"x{i}" for i in range(64))),
    ]:
        print(label)
        compare(membership, (probes, data))
    print("Count 32 departments")
    compare(derive(env, "counts"), (tuple((x, data[i % 32]) for i, x in enumerate(data)),))
