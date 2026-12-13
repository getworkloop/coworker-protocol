// The certified binding guard reduces the two predicates over v. A
// plain symbol takes the first result. A list also applies the second
// predicate. Each application crosses the same source call sequence.
// Retain the private control sites, including immediate quote reuse,
// without constructing the transient evaluator stack for this test.
use super::*;

pub(super) struct TestPlan {
    visits: Vec<Visit>,
    templates: Templates,
    required: Vec<Rc<super::super::Closure>>,
    branch: Rc<super::super::Closure>,
    function: Rc<super::super::Closure>,
    dependencies: crate::eval::CompilerDependencies,
}

#[derive(Clone, Copy, PartialEq)]
enum Route { Call, Both, Single, Parallel }

struct Visit {
    route: Route,
    operator: &'static str,
    syntax: Rc<crate::Pair>,
    callable: Value,
    operands: Vec<Value>,
}

impl TestPlan {
    pub(super) fn compile(e: &Evaluator) -> Option<Self> {
        use Route::*;
        let mut visits = Vec::new();
        for (route, name, paths) in [
            // Lookup, operator evaluation and construction of the two
            // operand futures of the selected call.
            (Call, "rbel/public-form", &["ddada", "ddadda", "dddada"][..]),
            (Call, "evcall", &["dddaddda"]),
            (Call, "evcall2", &["ddda", "dddadaada"]),
            (Call, "isa", &[""]),
            (Call, "evcall2", &["dddadddadda"]),
            (Call, "rbel/load-operator", &["", "dadda"]),
            (Call, "evcall2", &["dddadddaddadaddadada"]),
            (Call, "rbel/reference-evcall2", &["a", "addaddda", "addadddadaada", "addadddadddadadada"]),
            (Call, "map", &[""]),
            (Call, "vref", &[""]),
            (Call, "rbel/reference-vref", &["ddda", "dddadddaddda"]),
            (Call, "applyf", &["", "dadda"]),
            // The non-symbol arm reaches the generic literal validator.
            (Parallel, "applylit", &["dddadda", "dddaddda", "dddadddadddadadda",
                "dddadddadddddadadda", "dddadddadddddddadda", "dddadddadddddddaddda",
                "dddadddadddddddadddda", "dddadddadddddddaddddda"]),
            (Both, "mem", &["dda", "dddada"]),
            (Both, "some", &[""]),
            (Parallel, "rbel/builtin-applylit", &["ddda"]),
            (Parallel, "case", &["dadadadda"]),
            (Parallel, "bootstrap-case-select", &[""]),
            (Parallel, "rbel/builtin-applylit", &["dddadddaddda"]),
            (Parallel, "bootstrap-case-thunks", &[""]),
            (Single, "caris", &["dda"]),
            (Single, "begins", &["dda", "ddda"]),
        ] {
            let value = e.globals.get(name)?;
            let owner = if name == "case" {
                ordinary_macro_transformer(value)?
            } else {
                let Value::Closure(owner) = value else { return None };
                owner.clone()
            };
            if !protected_closure_source(&owner) { return None; }
            for &path in paths {
                let Value::Pair(syntax) = literal_at(owner.body.clone(), path)? else { return None };
                let (Value::Symbol(op), source) = syntax.borrow().clone() else { return None };
                let operands = bounded_operand_spine(source)?;
                let operator = match (op.as_ref(), operands.len()) {
                    ("if", 1..=12) => "if",
                    ("fn", 2) => "fn",
                    ("quote", 1) => "quote",
                    ("or", 2) if name == "rbel/load-operator" => "or",
                    ("case", 10) if name == "rbel/builtin-applylit" => "case",
                    _ => return None,
                };
                let callable = e.globals.get(operator)?.clone();
                visits.push(Visit { route, operator, syntax, callable, operands });
            }
        }
        // The compiler seal includes both the private sources and the
        // globals revision. Capture the helpers, never the attached plan:
        // another evaluator may reattach one without any pair edit.
        let closure = |name| match e.globals.get(name)? {
            Value::Closure(c) => Some(c.clone()),
            _ => None,
        };
        let mut required = vec![ordinary_macro_transformer(e.globals.get("or")?)?];
        for name in ["mev", "ev", "evmark", "evcall", "evcall2", "rbel/reference-evcall2",
                     "vref", "applyf", "applylit", "applyclo", "applym", "pass",
                     "rbel/reference-canonical-applym", "append", "list", "reduce", "get",
                     "rbel/source-frame"] {
            required.push(closure(name)?);
        }
        Some(Self { visits, templates: Templates::compile(e)?, required,
            branch: closure("bootstrap-expand-if")?, function: closure("host-expand-pattern-fn")?,
            dependencies: e.compiler_dependencies() })
    }

    pub(super) fn ready(&self, e: &Evaluator) -> Option<()> {
        if e.syntax_revision != 0 || self.dependencies != e.compiler_dependencies() { return None; }
        e.private_case.as_ref()?;
        e.short_circuit.as_ref()?;
        for c in &self.required { c.aot.for_evaluator(e)?; }
        self.branch.aot.for_evaluator(e)?;
        self.function.aot.for_evaluator(e)?;
        Some(())
    }

    pub(super) fn publish(&self, e: &mut Evaluator, sites: &ConstructorSites, single: bool) -> Option<()> {
        if self.dependencies != e.compiler_dependencies() { return None; }
        let branch = self.branch.aot.for_evaluator(e)?.code;
        let function = self.function.aot.for_evaluator(e)?.code;
        let mut machine = super::super::Machine {
            frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth: 0,
        };
        for pass in 0..if single { 1 } else { 2 } {
            for entry in &self.visits {
                if (pass == 1 && (entry.route != Route::Call
                        || !matches!(entry.operator, "or" | "quote")))
                    || (single && entry.route == Route::Parallel) || (!single && entry.route == Route::Single)
                { continue; }
                let site = &entry.syntax;
                if entry.operator == "or" {
                    self.templates.either.publish(e, sites, &mut machine, false)?;
                    continue;
                }
                if entry.operator == "case" {
                    // The certified literal dispatch has four explicit
                    // arms and one default. Selection walks down the
                    // tails, emits the default and folds the arms back.
                    self.templates.drop.publish(e, sites, &mut machine, true)?;
                    self.templates.select.publish(e, sites, &mut machine, false)?;
                    self.templates.arm.publish(e, sites, &mut machine, true)?;
                    self.templates.function.publish(e, sites, &mut machine, false)?;
                    continue;
                }
                let warm = site.stable_expansion_shape.get() && site.host_expansion.borrow()
                    .as_ref().is_some_and(|c| c.revision == e.expansion_revision
                        && identical(&c.callable, &entry.callable));
                if warm {
                    if entry.operator == "quote" {
                        let actual = e.try_immediate_expansion(&Value::Pair(site.clone()), &machine.scope,
                            &mut None).ok()??;
                        if !identical(&actual, &entry.operands[0]) { return None; }
                    }
                    continue;
                }
                let form = if let Some(previous) = sites.retained_control(site,
                    &entry.callable, entry.operator, &entry.operands)
                {
                    previous
                } else if entry.operator == "quote" {
                    list([sites.quote_operator.clone(),
                        Value::pair(sites.quote_tag.clone(), entry.operands[0].clone())])
                } else {
                    let code = if entry.operator == "fn" { function } else { branch };
                    let Step::Done(value) = code(e, &entry.operands).ok()?? else { return None };
                    projection_expansion(site, entry.operator, &value)?;
                    value
                };
                let continuation = super::super::Continuation::Expansion {
                    syntax: site.clone(), callable: entry.callable.clone(), starting_revision: e.expansion_revision,
                };
                let _ = e.resume(&mut machine, continuation, form).ok()?;
            }
            if !single && pass == 0 {
                self.templates.thunk.publish(e, sites, &mut machine, true)?;
            }
        }
        Some(())
    }
}

// A sealed private template has only join, quoted literals and parameter
// holes. The caller discards this constructed expression after selecting
// its verified branch. Walking the installed program in operand order
// retains the VM's observable expansions and target resolutions.
use super::super::{ControlForm, Machine, TemplateCall};

// The private control wrapper is separate from each operand. Retain
// storage only if every generated cell is exclusively held by this
// cache. Weak watches, escaped literals and metadata force fresh output.
fn exclusive(value: &Value, count: usize) -> Option<std::cell::Ref<'_, (Value, Value)>> {
    let Value::Pair(cell) = value else { return None };
    if Rc::strong_count(cell) != count || Rc::weak_count(cell) != 0 || cell.restored
        || cell.compiled_syntax.get() || cell.private_source.get() || cell.public_syntax.get()
        || cell.library_binding_fields.get() != 0 || cell.character_watch.get() != 0
        || cell.character_revision.get() != 0 || cell.source.get().is_some()
        || cell.stable_expansion_shape.get() || cell.host_expansion.borrow().is_some()
    { return None; }
    Some(cell.borrow())
}

impl ConstructorSites {
    pub(super) fn retained_control(&self, site: &crate::Pair, callable: &Value, operator: &str,
        operands: &[Value]) -> Option<Value> {
        // Each recursive call consumes two of the bounded source
        // operands. Never follow an arbitrary tail from a cached value.
        fn branch(form: &Value, args: &[Value]) -> Option<()> {
            match args {
                [] => matches!(form, Value::Nil).then_some(()),
                [last] => identical(form, last).then_some(()),
                [test, yes, rest @ ..] => {
                    let head = exclusive(form, 1)?;
                    let a = exclusive(&head.1, 1)?;
                    let b = exclusive(&a.1, 1)?;
                    let c = exclusive(&b.1, 1)?;
                    if !named(&head.0, "rbel-branch") || !identical(&a.0, test)
                        || !identical(&b.0, yes) || !matches!(c.1, Value::Nil)
                    { return None; }
                    branch(&c.0, rest)
                }
            }
        }
        if !site.stable_expansion_shape.get() { return None; }
        let previous = site.host_expansion.borrow();
        let old = previous.as_ref()?;
        if !identical(&old.callable, callable) { return None; }
        match (operator, operands, &old.immediate_call) {
            ("if", args, None) if args.len() <= 12 => branch(&old.form, args)?,
            ("fn", [params, body], None) => {
                let head = exclusive(&old.form, 1)?;
                let a = exclusive(&head.1, 1)?;
                let b = exclusive(&a.1, 1)?;
                if !named(&head.0, "rbel-closure") || !identical(&a.0, params)
                    || !identical(&b.0, body) || !matches!(b.1, Value::Nil)
                { return None; }
            }
            ("quote", [source], Some(call)) => {
                let head = exclusive(&old.form, 1)?;
                let arg = exclusive(&head.1, 1)?;
                // Exactly two owners are allowed here, the form and
                // its own decoded immediate call. Reset the target.
                let literal = exclusive(&arg.0, 2)?;
                if !identical(&call.operand, &arg.0) || call.name.as_ref() != "cdr"
                    || !identical(&self.quote_operator, &head.0) || !matches!(arg.1, Value::Nil)
                    || !identical(&literal.0, &self.quote_tag) || !identical(&literal.1, source)
                { return None; }
            }
            _ => return None,
        }
        Some(old.form.clone())
    }
}

enum Effect {
    Quote(Rc<crate::Pair>, Value),
    Join(Rc<TemplateCall>),
}

struct Construction(Vec<Effect>);

impl Construction {
    fn compile(e: &Evaluator, name: &str) -> Option<Self> {
        fn visit(call: &Rc<TemplateCall>, out: &mut Vec<Effect>, params: &[Value]) -> Option<()> {
            if call.name.as_ref() != "join" { return None; }
            for operand in [&call.left, &call.right] {
                if let Some(child) = &operand.nested {
                    visit(child, out, params)?;
                } else if let Value::Pair(cell) = &operand.source {
                    let [op, value] = fixed_fields(&operand.source)?;
                    if !named(&op, "quote") { return None; }
                    out.push(Effect::Quote(cell.clone(), value));
                } else if !params.iter().any(|p| identical(p, &operand.source)) {
                    return None;
                }
            }
            out.push(Effect::Join(call.clone()));
            Some(())
        }
        let Value::Closure(owner) = e.globals.get(name)? else { return None };
        if !protected_closure_source(owner) { return None; }
        let params = bounded_operand_spine(owner.parameters.clone())?;
        if !params.iter().all(|v| matches!(v, Value::Symbol(n) if n.as_ref() != "quote")) { return None; }
        let program = owner.program.get()?;
        if program.revision != e.syntax_revision || !program.matches_private_source(&owner.body) { return None; }
        let ControlForm::Template { call, .. } = &program.form else { return None };
        let mut effects = Vec::new();
        visit(call, &mut effects, &params)?;
        Some(Self(effects))
    }

    fn publish(&self, e: &mut Evaluator, sites: &ConstructorSites, machine: &mut Machine,
        repeated: bool) -> Option<()> {
        let quote = e.globals.get("quote")?.clone();
        for _ in 0..if repeated { 2 } else { 1 } {
            let mut prepared = true;
            let mut previous = None;
            for effect in &self.0 {
                match effect {
                    Effect::Quote(site, operand) => {
                        let warm = site.stable_expansion_shape.get() && site.host_expansion.borrow()
                            .as_ref().is_some_and(|c| c.revision == e.expansion_revision
                                && identical(&c.callable, &quote));
                        if !warm {
                            // The first miss stops try_template. The VM
                            // then evaluates every remaining source, but
                            // cannot set immediate or template targets.
                            prepared = false;
                            let value = sites.retained_control(site, &quote, "quote",
                                std::slice::from_ref(operand)).unwrap_or_else(||
                                    list([sites.quote_operator.clone(),
                                        Value::pair(sites.quote_tag.clone(), operand.clone())]));
                            let continuation = super::super::Continuation::Expansion {
                                syntax: site.clone(), callable: quote.clone(), starting_revision: e.expansion_revision,
                            };
                            let _ = e.resume(machine, continuation, value).ok()?;
                        } else if prepared {
                            let value = e.try_immediate_expansion(&Value::Pair(site.clone()),
                                &machine.scope, &mut previous).ok()??;
                            if !identical(&value, operand) { return None; }
                        }
                    }
                    Effect::Join(call) if prepared => {
                        if e.template_target(call)? != Primitive::Join { return None; }
                    }
                    Effect::Join(_) => {}
                }
            }
            // A complete preparation leaves every later pass at
            // this revision a hit, regardless of the argument values.
            if prepared { break; }
        }
        Some(())
    }
}

struct Templates {
    either: Construction,
    drop: Construction,
    select: Construction,
    arm: Construction,
    function: Construction,
    thunk: Construction,
}

impl Templates {
    fn compile(e: &Evaluator) -> Option<Self> {
        Some(Self {
            either: Construction::compile(e, "bootstrap-or-form")?,
            drop: Construction::compile(e, "bootstrap-case-tail")?,
            select: Construction::compile(e, "bootstrap-case-value")?,
            arm: Construction::compile(e, "bootstrap-case-arm")?,
            function: Construction::compile(e, "bootstrap-case-function")?,
            thunk: Construction::compile(e, "bootstrap-thunk-form")?,
        })
    }
}
