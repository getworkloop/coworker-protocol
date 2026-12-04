from pathlib import Path
r=Path('/tmp/rbel-reduce-compilation-trial/source')
p=r/'areas/rbel/bootstrap-optimizer.bel'
p.write_text(p.read_text()+'''
; Bound the input spine before completing a right fold with primitive join.
; The singleton envelope distinguishes a successful nil from decline.
(def bootstrap-reduce-join (xs fuel)
  (if (no xs) (list nil)
      (and fuel (pair xs))
      (let tail (cdr xs)
        (if (no tail) (list (car xs))
            (let rest (bootstrap-reduce-join tail (cdr fuel))
              (if rest (list (join (car xs) (car rest)))))))))
''')
p=r/'coworkers/rbel-bootstrap/compile_bel.py';s=p.read_text();s=s.replace('optimizer_helpers = {','optimizer_helpers = {"bootstrap-reduce-join", ')
s=s.replace('"None", str(bootstrap).lower(), "&[]",','"None", str(bootstrap).lower(), "&[]", "None",')
s=s.replace('json.dumps(name), "(0, 0)", json.dumps(syntax(params)),\n            json.dumps(syntax(body)), "None", "true", "&[]",','json.dumps(name), "(2, 2)" if name == "reduce" else "(0, 0)", json.dumps(syntax(params)),\n            json.dumps(syntax(body)), "Some(try_reduce_join)" if name == "reduce" else "None", "true", "&[]",\n            "Some(canonical_private_if)" if name == "reduce" else "None",')
s=s.replace('str(name in bootstrap_compiled).lower(), "&[]",','str(name in bootstrap_compiled).lower(), "&[]", "None",')
s=s.replace('f"&[{refs}]"]','f"&[{refs}]", "None"]')
s=s.replace('out, table = [], []','''out, table = lower_optimizer_helper("bootstrap-reduce-join"), []
    out += [
        "thread_local! { static REDUCE_JOIN_FUEL: Value = list(std::iter::repeat_n(Value::Nil, 4)); }",
        "fn try_reduce_join(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {",
        "    let [function, items] = args else { return Ok(None); };",
        "    if !matches!(function, Value::Primitive(Primitive::Join)) { return Ok(None); }",
        "    let fuel = REDUCE_JOIN_FUEL.with(Clone::clone);",
        "    match bootstrap_reduce_join(evaluator, &[items.clone(), fuel]) {",
        "        Ok(Value::Pair(result)) => Ok(Some(Step::Done(result.borrow().0.clone()))),",
        "        _ => Ok(None),",
        "    }",
        "}", "",
    ]''')
p.write_text(s)
p=r/'coworkers/rbel-bootstrap/aot.rs';s=p.read_text();s=s.replace('type Entry = (','type NativeCondition = fn(&Evaluator) -> bool;\n\nfn canonical_private_if(evaluator: &Evaluator) -> bool {\n    super::super::library::Library::canonical_private_if(&evaluator.globals)\n}\n\ntype Entry = (').replace("&'static [(usize, &'static str)]);","&'static [(usize, &'static str)], Option<NativeCondition>);")
s=s.replace('(name, arity, params, body, code, bootstrap, refs)', '(name, arity, params, body, code, bootstrap, refs, condition)').replace('plan.push((closure.clone(), arity, code));','plan.push((closure.clone(), arity, code, condition));').replace('for (closure, arity, code) in plan {\n        closure.aot.set(Some(Plan { dependencies, arity, code }));','for (closure, arity, code, condition) in plan {\n        // Optional plans are certified once under the same dependency epoch.\n        // A refused optional proof leaves the rest of the native group intact.\n        let admitted = condition.is_none_or(|check| check(evaluator));\n        closure.aot.set(admitted.then_some(Plan { dependencies, arity, code }));')
p.write_text(s)
p=r/'coworkers/rbel-bootstrap/library.rs';s=p.read_text().replace('impl Library {','impl Library {\n    pub(super) fn canonical_private_if(globals: &GlobalBindings) -> bool {\n        closure_regions::trusted_host_if(globals).is_some()\n    }\n',1);p.write_text(s)
