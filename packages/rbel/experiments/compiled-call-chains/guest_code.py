"""Compile expression shapes for calls that can keep their pairs in the private arena."""


def evaluate(shape, expression):
    fn = "ge_form" if shape == 1 else f"gb{shape}"
    return f"{fn}({expression},env)"


def emit_if(write, children):
    for index in range(0, len(children), 2):
        condition = evaluate(children[index], "rh(cursor)")
        if index + 1 == len(children):
            write(f"return {condition};")
            return
        then = evaluate(children[index + 1], "rh(rd(cursor))")
        write(f"V condition{index}={condition};if(lk_failed)return 0;")
        write(f"if(condition{index})return {then};cursor=rd(rd(cursor));")
    write("return 0;")


def emit_call(write, children):
    write("V h=rh(p),fn;")
    if children[0] == 1:
        write("if(ge_sym(h)){V cell=ge_binding(h,env,1);"
              "if(!cell||lk_failed)return ge_form(p,env);fn=lk_tail(cell);}"
              "else fn=ge_form(h,env);")
    else:
        write(f"fn={evaluate(children[0], 'h')};")
    write("if(lk_failed)return 0;if(ge_tag(fn,sy(MAC)))return ge_macro(fn,xs,env);")
    for index, shape in enumerate(children[1:]):
        write(f"V a{index}={evaluate(shape, 'rh(cursor)')};"
              "if(lk_failed)return 0;cursor=rd(cursor);")
    count = len(children) - 1
    if count <= 2:
        first = "a0" if count else "0"
        second = "a1" if count == 2 else "0"
        write(f"V direct;if(ge_small_primitive(fn,{count},{first},{second},&direct))return direct;")
    write("V args=0;")
    for index in reversed(range(len(children) - 1)):
        write(f"args=lk_cons(a{index},args);")
    write("return ge_apply(fn,args,env);")


def emit_guest(shapes, destination):
    lines = []
    write = lines.append
    for shape in shapes.values():
        write(f"static V gb{shape}(V p,V env);")
    for (kind, children), shape in shapes.items():
        write(f"static V gb{shape}(V p,V env){{if(!ge_tick())return 0;"
              "V xs=rd(p),cursor=xs;")
        (emit_if if kind == "if" else emit_call)(write, children)
        write("}")
    limit = len(shapes) + 2
    groups = range((limit + 15) // 16)
    for group in groups:
        write(f"static __attribute__((noinline)) V ggroup{group}"
              "(int id,V p,V env){switch(id){")
        for shape in range(max(2, group * 16), min(limit, (group + 1) * 16)):
            write(f"case {shape}:return gb{shape}(p,env);")
        write("default:return ge_form(p,env);}}")
    write("static V ge_native(int id,V p,V env){switch(id>>4){")
    for group in groups:
        write(f"case {group}:return ggroup{group}(id,p,env);")
    write("default:return ge_form(p,env);}}")
    destination.write_text("\n".join(lines) + "\n")
