"""Emit small straight-line Bel call expressions as Wasm functions.

Every operand comes from the live source. A reused shape can therefore
execute an edited function with different operators, literals or arguments.
"""


def emit_compositions(shapes, destination):
    # Larger expressions use the existing compiler with continuation frames.
    sizes = {1: 0}
    lines = []
    for (kind, children), shape in shapes.items():
        if kind != "call" or len(children) > 5 or any(c not in sizes for c in children):
            continue
        size = 1 + sum(sizes[c] for c in children)
        if size > 4:
            continue
        sizes[shape] = size
        argc = len(children) - 1
        lines.append(f"static int cc_{shape}(V p, V scope, V *out, int depth) {{")
        lines.append("  V fn, argv[CC_ARGS];")
        for pos, child in enumerate(children):
            evaluator = "cc_atom" if child == 1 else f"cc_{child}"
            target = "&fn" if pos == 0 else f"&argv[{pos - 1}]"
            arguments = f"rh(p), scope, {target}"
            if child != 1:
                arguments += ", depth"
            lines.append(f"  if (!{evaluator}({arguments})) return 0;")
            if pos == 0:
                # Bel hands a macro the unevaluated tail of the call.
                lines.append("  if (ge_tag(fn, sy(MAC))) return 0;")
            if pos < argc:
                lines.append("  p = rd(p);")
        lines.append(f"  return cc_call(fn, argv, {argc}, scope, out, depth);")
        lines.append("}")
    lines.append("static int cc_expression(int shape, V body, V scope, V *out, int depth) {")
    lines.append("  switch (shape) {")
    for shape in sizes:
        if shape != 1:
            lines.append(f"    case {shape}: return cc_{shape}(body, scope, out, depth);")
    lines.append("    default: return 0;\n  }\n}")
    lines.append("static const unsigned char cc_compiled[] = {" +
                 ",".join(str(int(i in sizes and i != 1)) for i in range(len(shapes) + 2)) + "};")
    destination.write_text("\n".join(lines) + "\n")
