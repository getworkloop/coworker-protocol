"""Emit Wasm-compilable instruction shapes from the bootstrap reader's Bel forms."""

from composed import emit_compositions
from guest_code import emit_guest

# These list operations overlap with an existing evaluator fast path. Give the
# generated code first choice for their shapes. All other overlapping shapes
# leave the existing numeric and library optimizations in charge.
LIST_FUNCTIONS = {"map", "foldr", "no", "some", "reduce", "cons", "snoc", "append"}
SPECIAL_FORMS = {"bquote", "dyn", "after", "thread", "ccc", "where"}
ATOM, UNSUPPORTED = 1, 0


class Dotted(tuple):
    """Distinguish an improper list from a proper source expression."""


def unpack_pairs(value):
    if not isinstance(value, dict) or "pair" not in value:
        return value
    items = []
    while isinstance(value, dict) and "pair" in value:
        head, value = value["pair"]
        items.append(unpack_pairs(head))
    return items if value is None else Dotted((*items, unpack_pairs(value)))


def bodies(form):
    if not isinstance(form, (list, Dotted)) or not form:
        return
    head = form[0]
    if head in ("quote", "lit", "bquote"):
        return
    if head in ("def", "mac") and len(form) >= 4 and isinstance(form[1], str):
        yield form[1], form[3] if len(form) == 4 else ["do", *form[3:]]
    if head in ("fn", "macro") and len(form) >= 3:
        yield None, form[2] if len(form) == 3 else ["do", *form[2:]]
    for child in form:
        yield from bodies(child)


def generate(program, destination):
    shapes, sizes = {}, {ATOM: 1}
    entries, preferred = set(), set()

    def lower(form):
        if isinstance(form, Dotted):
            return UNSUPPORTED
        if not isinstance(form, list) or not form:
            return ATOM
        head = form[0]
        if head in ("quote", "lit") or isinstance(head, dict) and "char" in head:
            return ATOM
        if isinstance(head, str) and head in SPECIAL_FORMS:
            return UNSUPPORTED
        kind = "if" if head == "if" else "call"
        children = form[1:] if kind == "if" else form
        if len(children) > 9:
            return UNSUPPORTED
        child_ids = tuple(lower(child) for child in children)
        if UNSUPPORTED in child_ids:
            return UNSUPPORTED
        size = 1 + sum(sizes[i] for i in child_ids)
        if size > 80:
            return UNSUPPORTED
        key = kind, child_ids
        if key not in shapes:
            if len(shapes) >= 65534:  # Shape IDs in the module are uint16.
                return UNSUPPORTED
            ident = len(shapes) + 2
            shapes[key], sizes[ident] = ident, size
        return shapes[key]

    for top in unpack_pairs(program):
        for name, body in bodies(top):
            # The bootstrap compiles the public entry. Discover extra call
            # shapes in its callees so the entry keeps its live-edit dispatch.
            if name == "run":
                continue
            ident = lower(body)
            if ident:
                entries.add(ident)
                if name in LIST_FUNCTIONS:
                    preferred.add(ident)

    # Cover small edited callbacks and the forms constructed by PG's macros.
    for arity in range(1, 8):
        expr = ["x"] * arity
        entries.update((lower(expr), lower(["x", expr])))
    for expr in ([["fn", "p", "body"], "arg"],
                 ["let", "v", "x", ["if", "v", "v", ["or", "x"]]],
                 ["if", "a", "b"]):
        lower(expr)
    entries.discard(UNSUPPORTED)
    emit_code(shapes, entries, preferred, destination)
    emit_guest(shapes, destination.with_name("guest.inc"))
    emit_compositions(shapes, destination.with_name("compositions.inc"))


def evaluate(ident, form):
    fn = "readexpr" if ident == ATOM else f"b{ident}"
    return f"{fn}({form},env)"


def emit_if(write, children):
    write(" V xs=rd(p),value;")
    for pos in range(0, len(children), 2):
        test = evaluate(children[pos], "rh(xs)")
        if pos + 1 == len(children):
            write(f" return {test};")
            return
        write(f" value={test};")
        write(" if(value<0){if(value==PAUSE)save(K_IF,0,xs,env,0);return value;}")
        write(f" if(value)return {evaluate(children[pos + 1], 'rh(rd(xs))')};")
        write(" xs=rd(rd(xs));")
    write(" return 0;")


def emit_call(write, children):
    write(" V xs=rd(p),cursor=xs,head=rh(p),fn;")
    if children[0] == ATOM:
        write(" if((head&7)==1){fn=getval(head,env);if(fn<0)return pause_eval(p,env);}"
              "else fn=readexpr(head,env);")
    else:
        write(f" fn={evaluate(children[0], 'head')};")
    write(" if(fn<0){if(fn==PAUSE)save(K_OP,head,xs,env,0);return fn;}")
    write(" if(tag(fn)==sy(MAC))return macro_call(fn,xs,env);")
    for pos, ident in enumerate(children[1:]):
        write(f" V a{pos}={evaluate(ident, 'rh(cursor)')};")
        write(f" if(a{pos}<0){{if(a{pos}==PAUSE){{V previous=0;")
        for prior in range(pos):
            write(f" previous=cons(a{prior},previous);")
        write(f" save(K_ARG,fn,cursor,env,previous);}}return a{pos};}}")
        if pos + 2 < len(children):
            write(" cursor=rd(cursor);")
    count = len(children) - 1
    values = ",".join(f"a{i}" for i in range(count)) or "0"
    write(f" V values[]={{{values}}}; Args args={{values,{count},0}};return apply(fn,args,env);")


def emit_code(shapes, entries, preferred, destination):
    lines = []
    write = lines.append
    write("static int compiled(int,V,Env*);")
    for ident in shapes.values():
        write(f"static int b{ident}(V p,Env *env);")
    for (kind, children), ident in shapes.items():
        write(f"static int b{ident}(V p,Env *env) {{")
        write(" if(!budget())return ABORT;")
        (emit_if if kind == "if" else emit_call)(write, children)
        write("}")
    count = len(shapes) + 2
    groups = range((count + 15) // 16)
    for group in groups:
        write(f"static __attribute__((noinline)) int group{group}(int n,V p,Env *env){{switch(n){{")
        if group == 0:
            write(" case 1:return readexpr(p,env);")
        for ident in range(max(group * 16, 2), min(group * 16 + 16, count)):
            write(f" case {ident}:return b{ident}(p,env);")
        write(" default:return pause_eval(p,env);}}")
    write("static int compiled(int n,V p,Env *env){switch(n>>4){")
    for group in groups:
        write(f" case {group}:return group{group}(n,p,env);")
    write(" default:return pause_eval(p,env);}}")

    # Membership is verified against every child ID after the hash lookup.
    slots = [None] * max(64, 1 << (2 * count - 1).bit_length())
    for (kind, children), ident in shapes.items():
        tag = 1 if kind == "if" else 2
        value = tag
        for child in children:
            value = (31 * value + child) & 0xffffffff
        index = value % len(slots)
        while slots[index] is not None:
            index = (index + 1) % len(slots)
        child_ids = ",".join(map(str, children))
        slots[index] = f"{{{ident},{tag},{len(children)},{{{child_ids}}}}}"
    write("typedef struct {unsigned short id;unsigned char kind,n;unsigned short child[9];} Shape;")
    write(f"#define SHAPE_MASK {len(slots) - 1}")
    write("static const Shape patterns[]={" + ",".join(s or "{0}" for s in slots) + "};")
    for label, ids in (("eligible", entries), ("prefer_native", preferred)):
        write(f"static const unsigned char {label}[]={{" +
              ",".join("1" if i in ids else "0" for i in range(count)) + "};")
    destination.write_text("\n".join(lines) + "\n")
