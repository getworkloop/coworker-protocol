"""RBel data for the release operator and store fixtures. See wire.ts for the host codec."""

import re


def data(value):
    if value is None:
        return "null"
    if isinstance(value, bool):
        return "t" if value else "false"
    if isinstance(value, int):
        return str(value)
    if isinstance(value, str):
        if "\n" in value or "\r" in value:
            parts = re.split(r"([\r\n])", value)
            return "(text " + " ".join(
                data(s) if i % 2 == 0 else "lf" if s == "\n" else "cr"
                for i, s in enumerate(parts)
            ) + ")"
        return '"' + value.replace('\\', '\\\\').replace('"', '\\"') + '"'
    if isinstance(value, (tuple, list)):
        return "(" + " ".join(map(data, value)) + ")"
    if isinstance(value, dict):
        return "(object" + "".join(
            f" ({data(key)} {data(item)})" for key, item in value.items()
        ) + ")"
    raise TypeError(type(value))


def command(request):
    op, *args = request
    if not re.fullmatch("[a-z][a-z0-9-]*", op) or op == "array":
        raise ValueError("Expected an operation")
    if op in ("history", "read-position", "read-through", "stop"):
        fields, = args
        if not all(re.fullmatch("[a-z][a-z0-9-]*", key) for key in fields):
            raise ValueError("Invalid field name")
        return "(" + op + "".join(
            f" ({key} {data(value)})" for key, value in fields.items()
        ) + ")"
    return "(" + " ".join([op, *map(data, args)]) + ")"


def read_call(line):
    """Return the operation followed by its arguments, without evaluation."""
    return _frame(line, named=True)


def reply(line):
    """Read one named reply, preserving nested lists and empty strings."""
    frame = read_call(line)
    return frame if frame[0] == "ready" else frame[1:]


def status_record(line):
    """Read the object printed by status.ts, including decimal integer fields."""
    return _frame(line, named=False)


def _frame(line, *, named):
    tokens = iter(re.findall(r'"(?:[^"\\]|\\["\\])*"|[()]|[^\s()"]+|"', line))
    literals = {"t": True, "false": False, "null": None}

    def values(item):
        fields = []
        while item != ")":
            fields.append(read(item))
            item = next(tokens)
        return fields

    def read(token):
        if token in literals:
            return literals[token]
        if token.startswith('"') and len(token) >= 2:
            return re.sub(r'\\(["\\])', r'\1', token[1:-1])
        if token != "(":
            return int(token)
        kind = next(tokens)
        if kind == "number" and not named:
            number = read(next(tokens))
            if not isinstance(number, str) or not re.fullmatch(r"-?[0-9]+", number):
                raise ValueError("Expected integer")
            if next(tokens) != ")":
                raise ValueError("Expected end of number")
            return int(number)
        if kind == "object":
            result = {}
            while (item := next(tokens)) != ")":
                if item != "(":
                    raise ValueError("Expected field")
                key = read(next(tokens))
                if not isinstance(key, str) or key in result:
                    raise ValueError("Invalid field name")
                result[key] = read(next(tokens))
                if next(tokens) != ")":
                    raise ValueError("Expected end of field")
            return result
        if kind == "text":
            parts = [read(next(tokens))]
            while (separator := next(tokens)) != ")":
                parts += [{"lf": "\n", "cr": "\r"}[separator], read(next(tokens))]
            return "".join(parts)
        return values(kind)

    try:
        if named:
            if next(tokens) != "(":
                raise ValueError("Expected reply")
            kind = next(tokens)
            if not re.fullmatch("[a-z][a-z0-9-]*", kind) or kind == "array":
                raise ValueError("Invalid reply name")
            result = [kind, *values(next(tokens))]
        else:
            result = read(next(tokens))
            if not isinstance(result, dict):
                raise ValueError("Expected status record")
    except StopIteration:
        raise ValueError("Incomplete RBel reply") from None
    if next(tokens, None) is not None:
        raise ValueError("Extra RBel data")
    return result


def replies(stdout):
    """Only LF ends a frame. Other Unicode line separators are message text."""
    return map(reply, stdout.removesuffix("\n").split("\n"))
