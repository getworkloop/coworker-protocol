// The certified binding guard reduces the two predicates over v. A
// plain symbol takes the first result. A list also applies the second
// predicate. Each application crosses the same source call sequence.
// Retain the private control sites, including immediate quote reuse,
// without constructing the transient evaluator stack for this test.
use super::*;

pub(super) struct TestPlan {
    validation: Option<Validation>,
    visits: Vec<Visit>,
    templates: Templates,
    required: Vec<Rc<super::super::Closure>>,
    branch: Rc<super::super::Closure>,
    function: Rc<super::super::Closure>,
    dependencies: crate::eval::CompilerDependencies,
}

#[derive(Clone, Copy, PartialEq)]
enum Route { Call, Both, Single, Parallel, Selected }

struct Visit {
    route: Route,
    operator: &'static str,
    syntax: Rc<crate::Pair>,
    callable: Value,
    operands: Vec<Value>,
}

#[cfg(test)]
thread_local! {
    pub(super) static OPTIONAL_PASSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// A forwarded search has already tested every ordinary operand. A
// cold default branch and fn create shared expansions, followed by the
// searcher's own conditional. Publish the same sites in call order.
pub(super) struct SearchControls {
    visits: [Visit; 3],
    targets: [(Value, Value); 2],
}

impl SearchControls {
    pub(super) fn compile(e: &Evaluator) -> Option<Rc<Self>> {
        if !canonical_private_if_and_quote(e) { return None; }
        let registry = e.globals.get("bootstrap-primitives")?;
        let target = |key: &str| {
            let name = symbol(key);
            let target = cdr(&live_association(&name, registry.clone())?).ok()?;
            let Value::Closure(c) = &target else { return None };
            if !identical(&target, e.globals.get(key)?) || !protected_closure_source(c)
                || !protected_macro_registry(registry.clone(), &[key])
            { return None; }
            c.aot.for_evaluator(e)?;
            Some((name, target))
        };
        let targets = [target("bootstrap-expand-if")?, target("host-expand-pattern-fn")?];
        let mut visits = Vec::new();
        Visit::load(e, Route::Call, "mem", &["dda", "dddada"], &mut visits)?;
        Visit::load(e, Route::Call, "some", &[""], &mut visits)?;
        Some(Rc::new(Self { targets, visits: visits.try_into().ok()? }))
    }

    pub(super) fn publish(&self, e: &mut Evaluator) -> Option<()> {
        // The verified expanders allocate only their own syntax. Prepare
        // all replacements before changing any resolution or shared site.
        let mut pending = [None, None, None];
        for (visit, slot) in self.visits.iter().zip(&mut pending) {
            let cache = visit.syntax.host_expansion.borrow();
            if let Some(current) = cache.as_ref().filter(|c| c.revision == e.expansion_revision) {
                if !visit.syntax.stable_expansion_shape.get()
                    || !identical(&current.callable, &visit.callable) || current.immediate_call.is_some()
                { return None; }
                projection_expansion(&visit.syntax, visit.operator, &current.form)?;
                continue;
            }
            let (key, target) = &self.targets[(visit.operator == "fn") as usize];
            let (Value::Symbol(name), Value::Closure(helper)) = (key, target) else { return None };
            let (at, known) = &e.primitive_resolution;
            if *at == e.expansion_revision && known.get(name).is_some_and(|actual| !identical(actual, target)) {
                return None;
            }
            let plan = helper.aot.for_evaluator(e)?;
            if helper.accumulator.is_some() || !(plan.arity.0..=plan.arity.1).contains(&visit.operands.len()) {
                return None;
            }
            let Step::Done(value) = (plan.code)(e, &visit.operands).ok()?? else { return None };
            projection_expansion(&visit.syntax, visit.operator, &value)?;
            *slot = Some((key, target, value));
        }
        let mut machine = Machine {
            frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth: 0,
        };
        for (visit, staged) in self.visits.iter().zip(pending) {
            let Some((key, expected, value)) = staged else { continue };
            let actual = e.resolve_primitive(key)?;
            if !identical(&actual, expected) { return None; }
            let live = super::super::Continuation::Expansion {
                syntax: visit.syntax.clone(), callable: visit.callable.clone(), starting_revision: e.expansion_revision,
            };
            let _ = e.resume(&mut machine, live, value).ok()?;
        }
        Some(())
    }
}

impl Visit {
    fn load(e: &Evaluator, route: Route, name: &str, paths: &[&str], visits: &mut Vec<Visit>) -> Option<()> {
        let owner = if name == "case" || name == "fu" {
            ordinary_macro_transformer(e.globals.get(name)?)?
        } else if name == "forms.quote" {
            protected_form_handler(e, "quote", canonical_public_quote_source, None)?
        } else {
            let Value::Closure(owner) = e.globals.get(name)? else { return None };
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
                ("or", 2) if matches!(name,"rbel/load-operator" | "oktoparm") => "or",
                ("case", 10) if name == "rbel/builtin-applylit" => "case",
                _ => return None,
            };
            let callable = e.globals.get(operator)?.clone();
            visits.push(Visit { route, operator, syntax, callable, operands });
        }
        Some(())
    }
}


// The optional arm below has one required name followed by exactly
// one symbol and a quoted default. Its selected literal is a closure
// with an empty environment. A supplied argument is always opaque.
// The omitted branch evaluates just the protected public quote.
struct Validation {
    required: Vec<(Rc<super::super::Closure>, bool)>,
    entries: Vec<Visit>,
    quoted: Vec<Visit>,
}

impl Validation {
    fn compile(e: &Evaluator) -> Option<Self> {
        // A second evaluator can attach a shared operator to a new
        // owner without a pair edit or a change in revision. For an
        // unplanned helper, the ordinary body must still run. The
        // caller guards the disjunction and the scheduler entries.
        let conjunction = ordinary_macro_transformer(e.globals.get("and")?)?;
        conjunction.aot.for_evaluator(e)?;
        let mut required = vec![(conjunction, true)];
        for key in ["rbel/builtin-applylit", "okenv", "all", "okparms", "oktoparm",
                    "caris", "begins", "atom", "literal", "variable", "proper", "inwhere",
                    "=", "no", "cadr", "caddr", "cddr", "cons", "destructure", "future-frame",
                    "binding", "lookup", "rbel/reference-vref", "rbel/public-form"] {
            let Value::Closure(c) = e.globals.get(key)? else { return None };
            if !protected_closure_source(c) { return None; }
            required.push((c.clone(), c.aot.for_evaluator(e).is_some()));
        }
        let mut entries = Vec::new();
        for (key, paths) in [
            // The literal selector sees the closure tag. Use the same
            // four-case construction as the parallel binding predicate.
            ("rbel/builtin-applylit", &["ddda"][..]),
            ("case", &["dadadadda"]),
            ("bootstrap-case-select", &[""]),
            ("rbel/builtin-applylit", &["dddadddaddda"]),
            ("bootstrap-case-thunks", &[""]),
            ("rbel/builtin-applylit", &["dddadddadddadddddaa", "dddadddadddadddddaadda"]),
            // An empty environment visits all once. okparms traverses
            // the fixed proper spine and tests the optional parameter.
            ("all", &[""]), ("okparms", &[""]), ("caris", &["dda"]),
            ("begins", &["dda","ddda"]), ("okparms", &["dddddddddada"]),
            ("oktoparm", &["dda"]),
            // applyclo installs two futures. On the second visit their
            // shared quoted operands acquire their immediate targets.
            ("fu", &["da","ddada"]), ("future-frame", &["dadda"]),
            ("fu", &["da","ddada"]), ("future-frame", &["dadda"]),
            ("pass", &["dda","ddda"]), ("destructure", &["a","adda"]),
        ] {
            Visit::load(e, if key == "bootstrap-case-thunks" { Route::Selected } else { Route::Call },
                key, paths, &mut entries)?;
        }
        let mut quoted = Vec::new();
        Visit::load(e, Route::Call, "destructure", &["addadda"], &mut quoted)?;
        Visit::load(e, Route::Call, "forms.quote", &[""], &mut quoted)?;
        Some(Self { required, entries, quoted })
    }

    fn eligible(&self, e: &Evaluator, binding: &ProjectedBinding) -> Option<bool> {
        let [lit, clo, Value::Nil, params, name] = fixed_fields(&binding.function)? else { return None };
        let [first, optional] = fixed_fields(&params)?;
        let [tag, second, default] = fixed_fields(&optional)?;
        let [quote, value] = fixed_fields(&default)?;
        let valid = super::ordinary_parameter_symbol;
        if !named(&lit,"lit") || !named(&clo,"clo") || !valid(&first) || !valid(&second)
            || !identical(&second,&name) || identical(&first,&second)
            || !named(&tag,"o") || !named(&quote,"quote") || !e.public_leaf_quote
            || !e.library.canonical_host_if(&e.globals) || !e.list_controls_current()
            || !matches!(e.globals.get("vmark"), Some(Value::Pair(_)))
            || self.required.iter().any(|(c, native)| *native != c.aot.for_evaluator(e).is_some())
        { return None; }
        match bounded_operand_spine(binding.arguments.clone())?.as_slice() {
            [_] if identical(&binding.expected,&value) => Some(true),
            [_, supplied] if identical(&binding.expected,supplied) => Some(false),
            _ => None,
        }
    }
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
            Visit::load(e,route,name,paths,&mut visits)?;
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
        Some(Self { visits, templates: Templates::compile(e)?, required, validation: Validation::compile(e),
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

    pub(super) fn optional(&self, e: &mut Evaluator, sites: &ConstructorSites, binding: &ProjectedBinding,
        machine: &Value) -> Option<bool> {
        let Some(check) = &self.validation else { return Some(false) };
        let Some(omitted) = check.eligible(e, binding) else { return Some(false) };
        if self.ready(e).is_none() { return Some(false); }
        // Even a declined public bridge can heat compiler entries. It
        // must select the original literal validator before we proceed.
        let args = [binding.function.clone(), binding.arguments.clone(), Value::Nil,
            Value::Nil, Value::Nil, machine.clone()];
        let Step::Call(target, _) = try_dispatch_applylit(e, &args).ok()?? else { return None };
        if !identical(&target, e.globals.get("rbel/builtin-applylit")?) { return None; }
        let branch = self.branch.aot.for_evaluator(e)?.code;
        let function = self.function.aot.for_evaluator(e)?.code;
        let mut vm = Machine {
            frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth: 0,
        };
        for visit in check.entries.iter().chain(check.quoted.iter().filter(|_| omitted)) {
            if visit.operator == "case" {
                // The projected (cadr f) selector requires all four
                // targets warm. A cold selection constructs a fresh fn
                // and tests its quoted labels with if. Perform those
                // real lookups here, before the next public root.
                for (key, expected) in &sites.targets {
                    if !named(key, "bootstrap-expand-let")
                        && !identical(&e.resolve_primitive(key)?, expected)
                    { return None; }
                }
            }
            self.emit(e, sites, &mut vm, visit, branch, function)?;
            if visit.route == Route::Selected {
                self.templates.thunk.publish(e, sites, &mut vm, true)?;
            }
        }
        #[cfg(test)]
        OPTIONAL_PASSES.set(OPTIONAL_PASSES.get() + 1);
        Some(true)
    }

    fn emit(&self, e: &mut Evaluator, sites: &ConstructorSites, machine: &mut Machine,
        entry: &Visit, branch: Native, function: Native) -> Option<()> {
        let site = &entry.syntax;
        if entry.operator == "or" {
            self.templates.either.publish(e, sites, machine, false)?;
            return Some(());
        }
        if entry.operator == "case" {
            // The certified literal dispatch has four explicit
            // arms and one default. Selection walks down the
            // tails, emits the default and folds the arms back.
            self.templates.drop.publish(e, sites, machine, true)?;
            self.templates.select.publish(e, sites, machine, false)?;
            self.templates.arm.publish(e, sites, machine, true)?;
            self.templates.function.publish(e, sites, machine, false)?;
            return Some(());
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
            return Some(());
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
        let _ = e.resume(machine, continuation, form).ok()?;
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
                self.emit(e, sites, &mut machine, entry, branch, function)?;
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
