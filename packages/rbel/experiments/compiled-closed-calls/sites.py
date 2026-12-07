"""Find literal operands in source reachable through named calls from run."""

import json


def literal_sites(reader, reference, unpack, dotted):
    definitions = {}
    for form in unpack(json.loads(reader)):
        if isinstance(form, list) and len(form) >= 4 and form[0] == "def" and isinstance(form[1], str):
            definitions.setdefault(form[1], form[3:])
    found, visited = {}, set()
    missing = object()

    def datum(value):
        if isinstance(value, dotted):
            tail = datum(value[-1])
            for item in reversed(value[:-1]):
                tail = {"pair": [datum(item), tail]}
            return tail
        if not isinstance(value, list):
            return value
        if len(value) == 5 and value[:2] == ["lit", "num"] and value[2] in ("+", "-"):
            # The PG module constructs its two signed unary ratios in bw-number.
            # Keep the compiler input bounded to values the runtime matcher accepts.
            def magnitude(chars):
                digits = "".join(ch["char"] for ch in chars)
                if len(digits) > 2 or not digits.isascii() or not digits.isdigit():
                    raise ValueError("large numeric argument")
                return ["t"] * int(digits)
            return ["lit", "num", [value[2], magnitude(value[3]), magnitude(value[4])],
                    ["+", None, ["t"]]]
        return [datum(child) for child in value]

    def literal(expr):
        if expr is None or isinstance(expr, dict) or expr in ("t", "o", "apply"):
            return expr
        if isinstance(expr, list) and expr:
            if len(expr) == 2 and expr[0] == "quote":
                return datum(expr[1])
            if expr[0] == "lit":
                return datum(expr)
        return missing

    def visit_body(name):
        if name in visited:
            return
        visited.add(name)
        for expr in definitions.get(name, []):
            visit(expr)

    def visit(expr):
        if not isinstance(expr, list) or not expr:
            return
        op, *args = expr
        if op in ("lit", "quote", "bquote"):
            return
        if isinstance(op, str) and op in reference and len(args) <= 4:
            try:
                values = [literal(arg) for arg in args]
                if all(v is not missing for v in values):
                    key = json.dumps([op, values], separators=(",", ":"))
                    found.setdefault(key, {"name": op, "values": values})
            except (ValueError, TypeError, KeyError):
                pass
        if isinstance(op, str) and op not in reference:
            visit_body(op)
        for child in expr:
            visit(child)

    visit_body("run")
    return list(found.values())
