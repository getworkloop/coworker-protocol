"""Build RBel expressions for the YAML round trip without losing scalar types."""

import json


def expression(value):
    if isinstance(value, dict):
        fields = (f"(list {expression(k)} {expression(v)})" for k, v in value.items())
        return "(list " + " ".join(fields) + ")" if value else "'empty-record"
    if isinstance(value, list):
        return "(list " + " ".join(map(expression, value)) + ")" if value else "'empty-list"
    if isinstance(value, str):
        text = json.dumps(json.dumps(value, ensure_ascii=False), ensure_ascii=False)
        return f"(json/decode {text})"
    if value is None:
        return "'null"
    if isinstance(value, bool):
        return "t" if value else "'false"
    if isinstance(value, int):
        return f'(rbel/integer/from-text "{value}")'
    raise TypeError(value)
