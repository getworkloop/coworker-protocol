"""Report one completed refresh against the original JSON decode roadmap."""
import json
import re

from .common import MICRO, NOTIFICATION, PLAIN, SCHEMA, require
from .refresh import read_focus

# Roadmap section 1. The bare empty object is a probe, outside the original nine.
SMALL = (
    "json-decode-empty-object-schema", "json-decode-true", "json-decode-true-boolean-schema",
    "json-decode-string-1", "json-decode-string-8", "json-decode-one-field",
    "json-decode-one-field-object-schema", "json-decode-one-field-property-schema",
)
GOALS = [(MICRO, key, "<1") for key in SMALL] + [(NOTIFICATION, "json-decode-notification", "≤1")]


def unique(pairs):
    fields = dict(pairs)
    require(len(fields) == len(pairs), "Duplicate key in baseline.json")
    return fields


def report(root):
    saved = json.loads((root / "baseline.json").read_text(), object_pairs_hook=unique)
    require(isinstance(saved, dict) and isinstance(saved.get("focus_seconds"), dict),
            "Expected a completed refresh")
    for field, size in (("commit", 40), ("native_sha256", 64)):
        value = saved.get(field)
        require(isinstance(value, str) and len(value) == size and re.fullmatch("[0-9a-f]+", value),
                f"Missing or invalid {field} in baseline.json")
    focus = {}
    for doc in (SCHEMA, PLAIN, MICRO, NOTIFICATION):
        focus[doc] = read_focus(root, doc)
        require(focus[doc] == saved["focus_seconds"].get(str(doc)), f"Mismatched focus evidence for {doc}")

    def times(row):
        return " | ".join(f"{1000 * row[key]:.6f}" for key in ("median", "min", "max"))

    lines = ["# JSON decoding", "", f"Revision {saved['commit']}", "",
             f"Native SHA-256 {saved['native_sha256']}", "",
             "Five warm samples per case. Suite status is separate.", "",
             "| Full response | Median ms | Min ms | Max ms |", "| --- | ---: | ---: | ---: |",
             f"| Schema | {times(focus[SCHEMA]['codex-thread-start-decode'])} |",
             f"| Plain | {times(focus[PLAIN]['codex-thread-start-decode-plain'])} |", "",
             "| Original case | Median ms | Min ms | Max ms | Target ms | Result |",
             "| --- | ---: | ---: | ---: | ---: | --- |"]
    count = 0
    for doc, key, target in GOALS:
        row = focus[doc][key]
        seconds = row["median"]
        met = seconds < 0.001 if target == "<1" else seconds <= 0.001
        count += met
        lines.append(f"| {key} | {times(row)} | {target} | {'met' if met else 'over'} |")
    lines += ["", f"**{count}/{len(GOALS)}** original targets met using unrounded medians."]
    return "\n".join(lines)
