"""RBel data used by the disposable store fixtures. See wire.ts for the host codec."""

import re


def command(value):
    if value is None:
        return "null"
    if isinstance(value, bool):
        return "t" if value else "false"
    if isinstance(value, int):
        return f'(number "{value}")'
    if isinstance(value, str):
        if "\n" in value or "\r" in value:
            parts = re.split(r"([\r\n])", value)
            return "(text " + " ".join(
                command(s) if i % 2 == 0 else "lf" if s == "\n" else "cr"
                for i, s in enumerate(parts)
            ) + ")"
        return '"' + value.replace('\\', '\\\\').replace('"', '\\"') + '"'
    if isinstance(value, (tuple, list)):
        return "(array" + "".join(" " + command(item) for item in value) + ")"
    if isinstance(value, dict):
        return "(object" + "".join(
            f" ({command(key)} {command(item)})" for key, item in value.items()
        ) + ")"
    raise TypeError(type(value))


def reply(line):
    """Read the store's arrays, objects, text, tagged integers and literal values."""
    tokens = iter(re.findall(r'"(?:[^"\\]|\\["\\])*"|[()]|[^\s()"]+|"', line))
    literals = {"t": True, "false": False, "null": None, "lf": "\n", "cr": "\r"}

    def read(token):
        if token in literals:
            return literals[token]
        if token.startswith('"') and len(token) >= 2:
            return re.sub(r'\\(["\\])', r'\1', token[1:-1])
        if token != "(":
            raise ValueError("Expected store data")
        kind = next(tokens)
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
        fields = []
        while (item := next(tokens)) != ")":
            fields.append(read(item))
        if kind == "array":
            return fields
        if kind == "number" and len(fields) == 1:
            return int(fields[0])
        if kind == "text":
            return "".join(fields)
        raise ValueError("Unexpected store form")

    try:
        result = read(next(tokens))
    except StopIteration:
        raise ValueError("Incomplete store reply") from None
    if next(tokens, None) is not None:
        raise ValueError("Extra store data")
    return result


def replies(stdout):
    """Only LF ends a frame. Other Unicode line separators are message text."""
    return map(reply, stdout.removesuffix("\n").split("\n"))
