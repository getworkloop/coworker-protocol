"""Annotate a saved macOS sample call graph without running the program or sampler."""
import argparse
from collections import Counter
import json
from pathlib import Path
import re


# Preserve the tree and category precedence of the archived Dungeon analyzer.
FRAME = re.compile(r"^([ +!|:]*)([0-9]+)\s+(.+)$")
IDLE = "IDLE_BLOCKING_EXCLUDED"
# Match a whole function at the start of an individual frame. Rust names can
# contain length prefixes such as 15select_bindings and 13select_branch.
WAIT = re.compile(
    r"(?:_{0,2}(?:(?:select|poll)(?:_nocancel)?|kevent(?:64|_qos)?|mach_msg2?_trap)"
    r"|__read_nocancel|__psynch_cvwait|__semwait_signal)"
    r"(?:\$(?:DARWIN_EXTSN|UNIX2003))*(?=$|\s+\(in |\s+\+ |\s+\[)"
)
CATEGORIES = (
    ("LOCK_WAIT_RETAINED", r"ulock_wait|mutex.*lock|os_unfair_lock|psynch_mutexwait"),
    ("MEMORY_MANAGEMENT", r"malloc|calloc|realloc|free|alloc::|drop_in_place|Rc<|dealloc"),
    ("LOOKUP", r"HashMap|hashbrown|lookup_symbol"),
    ("COMPILER_MACRO", r"public_plan|prepare_public|macroexpand|compile_"),
    ("EVALUATOR_DISPATCH", r"run_machine|applyf|applylit|destructure|Evaluator|eval::|resume"),
    ("MEMORY_COPY", r"memcpy|memmove"),
)


def classify(frames):
    if any(WAIT.match(frame) for frame in frames):
        return IDLE
    chain = "\n".join(frames)
    for tag, pattern in CATEGORIES:
        if re.search(pattern, chain):
            return tag
    return "UNKNOWN_ACTIVE_CANDIDATE"


def annotate(lines):
    rows, stack, errors = [], [], []
    active = False
    for number, line in enumerate(lines, 1):
        if line.strip() == "Call graph:":
            active = True
            continue
        if not active or not line.strip():
            continue
        if line.strip().startswith(("Total number in stack", "Sort by top of stack", "Binary Images:")):
            break
        match = FRAME.match(line)
        if not match:
            errors.append(dict(line=number, reason="unparsed call graph line", text=line))
            continue

        depth, count, symbol = len(match[1]), int(match[2]), match[3]
        while stack and rows[stack[-1]]["depth"] >= depth:
            stack.pop()
        parent = stack[-1] if stack else None
        index = len(rows)
        if parent is not None:
            rows[parent]["children"].append(index)
            rows[parent]["exclusive_samples"] -= count
        frames = [rows[i]["symbol"] for i in stack] + [symbol]
        rows.append(dict(line=number, depth=depth, count=count, symbol=symbol,
                         parent=parent, children=[], raw=line, thread_root=frames[0],
                         exclusive_samples=count, tag=classify(frames)))
        stack.append(index)

    totals = Counter()
    for row in rows:
        count = row["exclusive_samples"]
        if count < 0:
            errors.append(dict(line=row["line"], reason="child counts exceed parent"))
        elif count:
            totals[row["tag"]] += count
    if not rows:
        errors.append(dict(reason="no parsed call graph"))
    return rows, errors, None if errors else dict(totals)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("--output-prefix", required=True, type=Path)
    args = parser.parse_args()
    annotations = args.output_prefix.with_suffix(".annotated.json")
    summary = args.output_prefix.with_suffix(".summary.json")
    if annotations.exists() or summary.exists():
        parser.error("Choose a fresh output prefix to preserve previous results")
    rows, errors, counts = annotate(args.report.read_text(errors="replace").splitlines())
    result = dict(report=str(args.report.resolve()), trusted_tree_accounting=not errors,
                  errors=errors, category_exclusive_sample_counts=counts, excluded_tag=IDLE,
                  units="sample tree counts",
                  note="Tags are heuristic. Inspect all thread roots in the raw report. "
                       "Counts do not measure CPU time or benchmark latency.")
    args.output_prefix.parent.mkdir(parents=True, exist_ok=True)
    for path, data in ((annotations, rows), (summary, result)):
        with path.open("x") as stream:
            print(json.dumps(data, indent=2), file=stream)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
