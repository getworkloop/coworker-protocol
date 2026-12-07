"""Emit guarded argument patterns, decision trees and fresh result graphs."""


TAGS = {"value": 0, "symbol": 1, "frozen": 2, "input": 3, "new": 4}


def operand(value):
    kind, index = value
    return 8 * index + TAGS[kind]


def generate(plans, destination):
    inputs, outputs, leaves, cases, branches = [], [], [], [], []
    for case in plans["results"]:
        if case["fn"] is None or not case["leaves"] or not case["decisions"]:
            continue
        cases.append([case["fn"], operand(case["inputRoot"]), len(inputs),
                      len(case["inputNodes"]), len(branches), len(leaves), case["root"]])
        inputs.extend([operand(a), operand(d)] for a, d in case["inputNodes"])
        branches.extend(case["decisions"])

        for leaf in case["leaves"]:
            # Children come first so one forward allocation pass preserves sharing.
            start = len(outputs)
            local_index = {}

            def visit(value):
                kind, node = value
                if kind != "new":
                    return operand(value)
                if node not in local_index:
                    car, cdr = leaf["nodes"][node]
                    left, right = visit(car), visit(cdr)
                    local_index[node] = len(outputs) - start
                    outputs.append([left, right])
                return operand(("new", local_index[node]))

            result = visit(leaf["root"])
            leaves.append([start, len(outputs) - start, result, int(leaf["clearCaches"])])

    def table(ctype, name, rows):
        body = ",".join("{" + ",".join(map(str, row)) + "}" for row in rows)
        return f"static const {ctype} {name}[]={{" + body + "};"

    eligible = ",".join(f"[{target}]=1" for target in dict.fromkeys(c[0] for c in cases))
    destination.write_text("\n".join([
        table("PeEdge", "pe_inputs", inputs), table("PeEdge", "pe_outputs", outputs),
        table("PeLeaf", "pe_leaves", leaves), table("PeEdge", "pe_decisions", branches),
        table("PeCase", "pe_cases", cases),
        "static const char pe_eligible[SR_PAIRS]={" + eligible + "};",
    ]) + "\n")
