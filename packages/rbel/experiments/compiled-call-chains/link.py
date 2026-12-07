"""Link the generated Wasm functions into a checkpoint evaluator module."""

import re

from validated_reads import lower as lower_reads
from validated_values import lower as cache_value_kinds


def function(source, name):
    match = re.search(r"\(func \$" + re.escape(name) + r"(?=[\s(])", source)
    if not match:
        raise ValueError(f"checkpoint evaluator is missing function {name}")
    end = source.find("(func ", match.end())
    return source[match.start():end if end >= 0 else len(source)]


def globals_in(source, name, pattern):
    return re.findall(pattern, function(source, "step-u-" + name))


def capture(source, name, index=0):
    return globals_in(source, name, r"\(call \$closure \(global.get \$(code-l-[^ )]+)\)")[index]


def symbols(source):
    labels = ("if lit quote mac clo prim eval call return id car cdr type join "
              "where dyn ccc after thread bquote").split()
    return [*("ls-" + label for label in labels),
            globals_in(source, "bf-step", r"global.get \$(literal-[^ )]+_u-bf-step)")[-1],
            "call-marker", capture(source, "bf-if"), capture(source, "bf-operand"),
            capture(source, "bf-expression", 1), capture(source, "bf-invoke")]


def runtime_fields(code, ids):
    # Input is wasm2wat --generate-names on our own freestanding C module.
    fields = re.split(r"\n  (?=\()", code.rstrip()[:-1])[1:]
    imports = set(re.findall(r'\(import "env" "[^"]+" \(func \$([^ )]+)', code))
    functions = [re.sub(r"\(type \$[^ )]+\)\s*", "", field, count=1)
                 for field in fields if field.startswith("(func ")]
    names = [re.match(r"\(func \$([^ )]+)", field)[1] for field in functions]
    memory = next(re.match(r"\(memory \$\S+ (\d+)\)", field)[1]
                  for field in fields if field.startswith("(memory "))
    data = [re.sub(r"^\(data \$([^ ]+) ", r"(data $region-\1 (memory $region-private) ", field)
            for field in fields if field.startswith("(data ")]
    body = "\n".join(functions + [f for f in fields if f.startswith("(global ")])
    def literal(m):
        return "global.get $" + bytes.fromhex(m[1]).decode()
    body = re.sub(r"call \$lconst_([0-9a-f]+)\b", literal, body)
    imports = {name for name in imports if not name.startswith("lconst_")}
    private = sorted(names + ["__stack_pointer"], key=len, reverse=True)
    body = re.sub(r"\$(?:" + "|".join(map(re.escape, private)) + r")(?=[\s)])",
                  lambda m: "$reg-" + m[0][1:], body)
    body = re.sub(r"(?<![\w.])(i(?:32|64)\.(?:load|store)(?:8|16|32)?(?:_u|_s)?)(?=\s|\))",
                  r"\1 $region-private", body)
    if "call_indirect" in body or "memory.copy" in body or "memory.fill" in body:
        raise ValueError("unexpected indirect call or bulk memory operation in native code")
    # Runtime loads default to private memory. rh/rd are the explicit reads
    # of the real CWR heap, and calls to its allocator keep normal pair identity.
    replacements = {"rh": "i32.load", "rd": "i32.load offset=4", "rp": "call $pairp",
                    "rjoin": "call $join", "rtype": "call $type", "rclosure": "call $closure",
                    "ro": "call $argument-o", "rapplysym": "call $argument-apply"}
    for name, code in replacements.items():
        body = re.sub(r"call \$" + name + r"\b", lambda _: code, body)
    body = re.sub(r"i32.const (\d+)\n\s*call \$sy\b", lambda m: "global.get $" + ids[int(m[1])], body)
    return "\n".join([f"(memory $region-private {memory})", *data, body]), imports


def functions_for_runtime(source, ids):
    fast = globals_in(source, "bf-fast-slot", r"global.get \$(literal-[^ )]*_u-bf-fast-slot)")[0]
    scope = globals_in(source, "mx-lookup", r"global.get \$(literal-[^ )]+_u-mx-lookup)")[0]
    ready = globals_in(source, "bw-instance", r"global.get \$(literal-[^ )]*_u-bw-instance)")[0]
    return {
        # Leave constrained executions to the ordinary resource diagnostics.
        "rnumroom": """(result i32)(i32.and
          (i32.ge_u (i32.sub (global.get $root-cap)(global.get $root-top))(i32.const 65536))
          (i32.and (i32.ge_u (i32.sub (global.get $call-limit)(global.get $call-depth))(i32.const 384))
                   (i32.ge_u (i32.sub (global.get $pair-cap)(global.get $live))(i32.const 262144))))""",
        "rpublished": f"(result i32)(i32.load(global.get ${ready}))",
        "rscopesym": f"(result i32)(global.get ${scope})",
        "rfastslot": f"(result i32)(global.get ${fast})",
        "rindex": "(param i32)(result i32)(i32.shr_u (i32.sub (local.get 0)(global.get $pair-base))(i32.const 3))",
        "rcap": "(result i32)(global.get $pair-cap)",
        "rnamelist": """(param i32)(result i32)(local $slot i32)
          (local.set $slot (call $symbol-find (local.get 0)))
          (if (result i32)(local.get $slot)(then (i32.load offset=4 (local.get $slot)))(else (i32.const 0)))""",
        "rroom": "(result i32)(i32.sub (global.get $pair-cap)(global.get $live))",
        "rcoin": "(result i32)(call $coin)",
        "rready": "(result i32)(i32.and (global.get $random-ready)(i32.eqz (global.get $error-pending)))",
        "rstoretail": "(param i32 i32)(drop (call $xdr (local.get 0)(local.get 1)))",
        "rstate": "(result i64)(global.get $random-state)",
        "rrestore": "(param i64)(global.set $random-state (local.get 0))",
        "rdata": "(result i64)(global.get $read-generation)",
        "rworldgen": "(result i64)(global.get $reg-worldgen)",
        "rcontext": "(param i32)(global.set $live-ctx (local.get 0))",
        "rmarker": "(param i32)(result i32)(call $argument-marker (local.get 0))",
        "rhook": """(param i32)(result i32)(i32.and
          (i32.eq (call $argument-field (local.get 0)(i32.const 1))(global.get $fun-u-bw-hook))
          (call $self-target (global.get $fun-u-bw-hook)(global.get $code-u-bw-hook)))""",
        "rfind": "(param i32 i32)(result i32)(call $live-find (local.get 0)(local.get 1))",
        "sy": "(param i32)(result i32)" + "".join(
            f"(if (i32.eq (local.get 0)(i32.const {i}))(then (return (global.get ${name}))))"
            for i, name in enumerate(ids)) + "(i32.const -1)",
    }


def replace_one(source, old, new):
    if old not in source:
        raise ValueError(f"checkpoint evaluator lacks expected hook {old[:70]}")
    return source.replace(old, new, 1)


def hook(source, name, code):
    header = re.search(r"\(func \$" + re.escape(name) +
                       r"(?=\s)\s*(?:\((?:param|result|local|export) [^)]*\)\s*)*", source)
    if not header:
        raise ValueError(f"checkpoint evaluator lacks hook function {name}")
    return source[:header.end()] + code + source[header.end():]


def wrapper(label, slow, evaluating):
    inputs = ["arg-p", "arg-dp", "arg-ddp", "arg-dddp", "arg-ddddp", "arg-dddddp"]
    if evaluating:
        inputs = [inputs[0], None, *inputs[1:-1]]
    args = "".join(f"(global.get ${v})" if v else "(i32.const 0)" for v in inputs)
    return f"""(func ${label} (param i32 i32)(result i32)(local $next i32)
      (block $slow @require-world@
        (br_if $slow (i32.eqz (global.get $live-mode)))
        (br_if $slow (i32.eqz (call $binding-headroom)))
        (if (i32.eqz (global.get $ls-if))(then (call $live-init-symbols)))
        (local.set $next (call $reg-region_run (i32.const {int(evaluating)}){args}))
        (br_if $slow (i32.lt_s (local.get $next)(i32.const 0)))
        (global.set $args-staged (i32.const 0))(global.set $output (local.get $next))(return (i32.const 0)))
      (call ${slow} (local.get 0)(local.get 1)))"""


STORE = """(func $step-u-bw-store (param i32 i32)(result i32)(local $ctx i32)(local $result i32)
  (block $slow @require-world@
    (br_if $slow (i32.eqz (call $binding-headroom)))
    (local.set $ctx (global.get $arg-dddp))
    (br_if $slow (i32.eqz (call $reg-local_write (global.get $arg-dp)(global.get $arg-ddp)(local.get $ctx))))
    (drop (call $xdr (i32.load (i32.load (local.get $ctx)))(i32.const 0)))
    (drop (call $xdr (call $argument-field (local.get $ctx)(i32.const 3))(i32.const 0)))
    (local.set $result (if (result i32)(global.get $arg-p)
      (then (call $xar (global.get $arg-dp)(global.get $arg-ddp)))
      (else (call $xdr (global.get $arg-dp)(global.get $arg-ddp)))))
    (global.set $args-staged (i32.const 0))(global.set $output (local.get $result))(return (i32.const 0)))
  (call $original-bw-store (local.get 0)(local.get 1)))"""


TRY_EXPRESSION = """(if (global.get $reg-active)(then
  (local.set $value (call $reg-region_run (i32.const 1)(global.get $arg-p)(i32.const 0)
    (global.get $arg-dp)(global.get $arg-ddp)(global.get $arg-dddp)(global.get $arg-ddddp)))
  (if (i32.ge_s (local.get $value)(i32.const 0))(then
    (global.set $args-staged (i32.const 0))(global.set $output (local.get $value))(return (i32.const 0))))))"""


def link(source, native, definitions):
    ids = symbols(source)
    runtime, imports = runtime_fields(native, ids)
    helpers = functions_for_runtime(source, ids)
    stats = ["enters", "calls", "returns", "edges", "frames", "world_scans", "local_writes",
             "library_hits", "cached", "recorded", "saved_pairs", "starts", "spec_attempt", "spec_hit", "spec_waste", "spec_calls", "spec_pairs", "spec_macro_hit", "spec_macro_saved", "spec_inner_hit", "spec_inner_saved","dynamic_entries", "dynamic_returns",
             "hot_verify", "hot_verified", "hot_reason", "hot_loops", "hot_iterations",
             "hot_arith", "hot_virtual", "hot_quotes", "hot_draw", "hot_undo", "hot_local",
             "hot_commit", "hot_scope", "hot_lexical", "composed_calls", "temporary_reclaimed", "peak_nesting", "trial_steps"]
    helpers["rmetric"] = "(param i32 i32)" + "".join(
        f"(if (i32.eq (local.get 0)(i32.const {i}))(then "
        f"(global.set $region-{name} (i32.add (global.get $region-{name})(local.get 1)))(return)))"
        for i, name in enumerate(stats))
    inlined = {"rh", "rd", "rp", "rjoin", "rtype", "rclosure", "ro", "rapplysym"}
    missing = imports - inlined - helpers.keys()
    if missing:
        raise ValueError(f"unexpected native imports: {sorted(missing)}")
    runtime += "".join(f'(global $region-{n} (export "region_{n}") (mut i32)(i32.const 0))' for n in stats)
    runtime += "".join(f"(func ${name} {body})\n" for name, body in helpers.items())
    runtime += "(global $reg-worldgen (mut i64)(i64.const 1))(global $reg-active (mut i32)(i32.const 0))"

    # Track allocations only after entering the live evaluator. Observe actual
    # scheduler turns, including self-tail iterations inside the same Wasm call.
    join = function(source, "join")
    end = join.rindex("(local.get $p))")
    allocation = "(if (global.get $reg-active)(then (call $reg-note_new (local.get $p))))"
    source = replace_one(source, join, join[:end] + allocation + join[end:])
    effects = ("public-begin", "gc", "raise", "coin", "step-u-bw-stream-op",
               "step-u-bf-control", "step-u-bf-invoke-cont", "rbel-internal-stream-wrap",
               "rbel-internal-stream-state", "symbol-publish", "step-u-bf-step-control",
               "step-u-bc-schedule")
    for name in effects:
        source = hook(source, name, "(call $reg-note_effect)")
    scheduler = function(source, "step-u-bc-run")
    observe_task = ("(if (global.get $reg-active)(then (call $reg-on_task "
                    "(i32.load (local.get $rp))(i32.load (local.get $rdp)))))")
    amended = replace_one(scheduler, "(loop $self ", "(loop $self " + observe_task)
    source = replace_one(source, scheduler, amended)

    for name in ("xar", "xdr"):
        original = function(source, name)
        changed = replace_one(original, "(call $invalidate-reads)",
                              f"(if (global.get $reg-active)(then (call $reg-num_write (local.get $pair)(i32.const {1 if name=='xar' else 2}))(call $reg-notify_write (local.get $pair))))"
                              "(call $invalidate-reads)")
        source = replace_one(source, original, changed)
    source = hook(source, "public-begin", "(call $reg-num_public)")
    for event in ("gc", "runtime-init"):
        source = hook(source, event, "(call $reg-num_reset)")
    for name in ("gc", "public-begin", "step-u-bw-invalidate", "step-u-bw-define"):
        source = hook(source, name, "(global.set $reg-worldgen (i64.add (global.get $reg-worldgen)(i64.const 1)))")
    source = hook(source, "step-u-bf-run-call", "(global.set $reg-active (i32.const 1))")
    source = replace_one(source, "(func $step-u-bw-store ", "(func $original-bw-store ")
    source = replace_one(source, "(func $step-u-bf-apply ", "(func $uncompiled-u-bf-apply ")
    source = replace_one(source, "(call $slow-u-bf-evaluate (local.get $env) (local.get $args)))",
                         "(call $region-evaluate (local.get $env) (local.get $args)))")
    early = "(local.set $value (call $live-open (local.get $form)))"
    source = replace_one(source, early, TRY_EXPRESSION + early)
    ready = globals_in(source, "bw-instance", r"global.get \$(literal-[^ )]*_u-bw-instance)")[0]
    require_world = ("(if (i32.eqz (global.get $reg-active))(then (br_if $slow "
                     f"(i32.eqz (i32.load (global.get ${ready}))))(global.set $reg-active (i32.const 1))))")
    hooks = (STORE + wrapper("step-u-bf-apply", "uncompiled-u-bf-apply", False) +
             wrapper("region-evaluate", "slow-u-bf-evaluate", True))
    source = replace_one(source, "(func $live-aot", runtime + hooks.replace("@require-world@", require_world) +
                         "\n(func $live-aot")
    return lower_reads(cache_value_kinds(source, function, hook), definitions, hook)
