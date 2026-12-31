use super::{eval::{Evaluator, fence_words, proper_list, source_text, symbol, text_value}, document_repl::{bel_text, fragments, read_section, reader_budget, reader_result}, source::{Source, SourceSite}, Reader, Value};
use std::{path::Path, rc::Rc};

pub(super) enum BlockKind {
    Output,
    Runtime(Option<String>),
    Code(Option<String>, bool),
    Example(Option<String>),
    String(Option<String>),
    Bound(Box<BlockKind>, String),
}

pub(super) fn load_document_code(evaluator: &mut Evaluator, source: &str, report: impl FnMut(&mut Evaluator, Value) -> Result<(), String>) -> Result<Option<Value>, String> {
    load_document_code_with_runtime_hook(evaluator, source, report, |_| {})
}

pub(super) fn load_document_code_with_runtime_hook(
    evaluator: &mut Evaluator, source: &str,
    mut report: impl FnMut(&mut Evaluator, Value) -> Result<(), String>,
    mut after_runtime: impl FnMut(&mut Evaluator),
) -> Result<Option<Value>, String> {
    scan_document(evaluator, source, |evaluator, kind, line, body| {
        let runtime = matches!(kind, BlockKind::Runtime(_));
        let result = execute_block(evaluator, kind, line, &body, &mut report)?;
        if runtime { after_runtime(evaluator); }
        Ok(result)
    })
}

pub(super) fn with_source_locals<T>(
    evaluator: &mut Evaluator, path: &Path, source: &str,
    run: impl FnOnce(&mut Evaluator) -> Result<T, String>,
) -> Result<T, String> {
    let bel = path.extension().is_some_and(|ext| ext == "bel")
        || source == include_str!("../../areas/rbel/bel.rbel.md");
    evaluator.with_bel_source(bel, |e| e.with_document_locals(run))
}

pub(super) fn load_example_document(
    evaluator: &mut Evaluator, path: &Path, source: &str, mut report: impl FnMut(&mut Evaluator, Value) -> Result<(), String>,
) -> Result<Option<Value>, String> {
    with_source_locals(evaluator, path, source, |evaluator| {
        if path.extension().is_some_and(|extension| extension == "bel") {
            return load_code(evaluator, source, 1, &mut |_, _| Ok(()))
                .map_err(|error| format!("{}: {error}", path.display()));
        }
        scan_document(evaluator, source, |evaluator, kind, line, body| {
            let BlockKind::Example(name) = kind else {
                return execute_block(evaluator, kind, line, &body, &mut |_, _| Ok(()));
            };
            let result = (|| {
                let cursor = source_text(&body, evaluator.source(), line + 1);
                let parsed = proper_list(read_section(evaluator, "example", cursor)?)?;
                if !is_status(&parsed[0], "ok") {
                    return Err(bel_text(parsed[1].clone())?);
                }
                let entries = proper_list(parsed[1].clone())?;
                for entry in proper_list(entries[0].clone())? {
                    let fields = proper_list(entry)?;
                    let result = evaluate_form(evaluator, "example", fields[1].clone(), fields[2].clone());
                    for value in std::mem::take(&mut evaluator.loaded_output) {
                        report(evaluator, value)?;
                    }
                    let (status, value) = result?;
                    match status.as_ref() {
                        "generated" => report(evaluator, value)?,
                        "checked" => {}
                        _ => return Err(bel_text(value)?),
                    }
                }
                Ok(None)
            })();
            result.map_err(|error| code_diagnostic(line, name.as_deref(), &error))
        }).map_err(|error| format!("{}:{error}", path.display()))
    })
}

fn is_status(value: &Value, expected: &str) -> bool {
    matches!(value, Value::Symbol(status) if status.as_ref() == expected)
}

pub(super) fn evaluate_form(
    evaluator: &mut Evaluator, kind: &str, form: Value, expectation: Value,
) -> Result<(Rc<str>, Value), String> {
    let outcome = evaluator.runtime_call("rbel/evaluate-form", vec![symbol(kind), form, expectation])?;
    match proper_list(outcome)?.as_slice() {
        [Value::Symbol(status), value] => Ok((status.clone(), value.clone())),
        _ => Err("invalid RBel form result".into()),
    }
}

pub(super) fn install_runtime_blocks(evaluator: &mut Evaluator, name: &'static str) -> Result<(), String> {
    let source = Source::Bundled(name);
    let contents = source.read()?;
    evaluator.at_source(Some(Rc::new(source)), |evaluator| {
        scan_document(evaluator, &contents, |evaluator, kind, line, body| {
            match kind {
                BlockKind::Runtime(id) | BlockKind::Code(id, true) =>
                    execute_block(evaluator, BlockKind::Runtime(id), line, &body, &mut |_, _| Ok(())),
                _ => Ok(None),
            }
        })
    }).map(|_| ()).map_err(|error| format!("{name}:{error}"))
}

// Public and evaluator closures can share syntax. Copy only paths to
// changed calls in the bundled definitions, including macro templates.
// Quoted data, parameter lists and user programs keep their spelling.
pub(super) fn qualify_bel_calls(expr: &Value) -> Value {
    qualify_bel_expression(expr, false)
}

fn qualify_bel_expression(expr: &Value, parameters: bool) -> Value {
    #[derive(Clone, Copy)]
    enum Part { Operator, Argument, ApplyTarget, CaseValue, CaseKey, Template }
    use Part::*;

    // Literal data inside a backquote may still splice executable code.
    fn splice(value: &Value) -> Value {
        let Value::Pair(pair) = value else { return value.clone() };
        let (head, tail) = pair.borrow().clone();
        if is_status(&head, "comma") || is_status(&head, "comma-at") {
            return rewrite(value, Operator);
        }
        let left = splice(&head);
        let right = splice(&tail);
        if super::eval::identical(&head, &left) && super::eval::identical(&tail, &right) {
            value.clone()
        } else {
            Value::pair_at(left, right, pair.source.get().cloned())
        }
    }
    fn rewrite(value: &Value, part: Part) -> Value {
        let operator = matches!(part, Operator);
        let Value::Pair(pair) = value else { return value.clone() };
        let (head, tail) = pair.borrow().clone();
        // Bel's fn and case templates quote the result of an unquote.
        // The expression inside that comma still runs during expansion.
        let unquote = matches!(&tail, Value::Pair(args)
            if matches!(&args.borrow().0, Value::Pair(form) if is_status(&form.borrow().0, "comma")));
        if operator && is_status(&head, "quote") && !unquote { return value.clone(); }
        if operator && is_status(&head, "lit") { return value.clone(); }
        // A case key is data. A final unpaired operand is the fallback expression.
        let new_head = if matches!(part, CaseKey) && matches!(tail, Value::Pair(_)) {
            head.clone()
        } else if matches!(part, Template) && matches!(&head, Value::Pair(form) if is_status(&form.borrow().0, "lit")) {
            splice(&head)
        } else if matches!(part, Operator | ApplyTarget) || matches!(&head, Value::Symbol(key) if list_override(key).is_some()) {
            bel_override(&head).unwrap_or_else(|| qualify_bel_calls(&head))
        } else {
            qualify_bel_calls(&head)
        };
        let new_tail = rewrite(&tail, match part {
            Operator if is_status(&head, "apply") => ApplyTarget,
            Operator if is_status(&head, "case") => CaseValue,
            Operator if is_status(&head, "bquote") => Template,
            CaseValue => CaseKey,
            CaseKey => CaseValue,
            _ => Argument,
        });
        if super::eval::identical(&head, &new_head) && super::eval::identical(&tail, &new_tail) {
            value.clone()
        } else {
            Value::pair_at(new_head, new_tail, pair.source.get().cloned())
        }
    }
    // A leading parameter named function is a binding, not a predicate call.
    rewrite(expr, if parameters { Argument } else { Operator })
}

fn qualify_bel_closure(value: &Value, seen: &mut std::collections::HashSet<*const crate::Pair>) -> Result<(), String> {
    let Value::Pair(literal) = value else { return Ok(()) };
    if !is_status(&literal.borrow().0, "lit") || !seen.insert(Rc::as_ptr(literal)) {
        return Ok(());
    }
    let fields = proper_list(value.clone())?;
    match fields.as_slice() {
        [_, kind, transformer] if is_status(kind, "mac") => qualify_bel_closure(transformer, seen)?,
        [_, kind, environment, parameters, body] if is_status(kind, "clo") => {
            // Stream wrappers capture the original peek and rdc. Defaults
            // such as cut's end position also evaluate in the public globe.
            for binding in proper_list(environment.clone())? {
                if let Value::Pair(cell) = binding {
                    qualify_bel_closure(&cell.borrow().1, seen)?;
                }
            }
            let mut cursor = value.clone();
            for _ in 0..3 {
                let Value::Pair(link) = cursor else { unreachable!() };
                cursor = link.borrow().1.clone();
            }
            for (field, is_parameters) in [(parameters, true), (body, false)] {
                let Value::Pair(link) = cursor else { unreachable!() };
                let rewritten = qualify_bel_expression(field, is_parameters);
                if !super::eval::identical(field, &rewritten) {
                    link.borrow_mut().0 = rewritten;
                }
                cursor = link.borrow().1.clone();
            }
        }
        _ => {}
    }
    Ok(())
}

// These operations also occur as callbacks in bundled Bel definitions.
pub(super) fn list_override(name: &str) -> Option<&'static str> {
    match name {
        "car" => Some("bel/car"),
        "cdr" => Some("bel/cdr"),
        "cadr" => Some("bel/cadr"),
        "caddr" => Some("bel/caddr"),
        "cons" => Some("bel/cons"),
        "keep" => Some("bel/keep"),
        "dedup" => Some("bel/dedup"),
        "len" => Some("bel/len"),
        "drop" => Some("bel/drop"),
        "sort" => Some("bel/sort"),
        "find" => Some("bel/find"),
        "nth" => Some("bel/nth"),
        "reduce" => Some("bel/reduce"),
        _ => None,
    }
}

fn bel_override(name: &Value) -> Option<Value> {
    match name {
        Value::Symbol(key) if matches!(key.as_ref(), "map" | "first" | "function" | "with"
            | "--" | "^w" | "awhen" | "nchar" | "pushnew" | "readall" | "readas" | "tabrem" | "tem" | "whilet" | "wipe") =>
            Some(symbol(&format!("bel/{key}"))),
        Value::Symbol(key) => list_override(key).map(symbol),
        _ => None,
    }
}

const DEFAULT: &str = include_str!("../../areas/rbel/default-names.txt");
// Reader syntax and the three migration aliases are separate from the
// ordinary default operations. The evaluator also emits fn in expansions.
fn kept_names() -> &'static std::collections::HashSet<&'static str> {
    // Public planning rewrites several bodies per call. Only these source
    // constants are shared. Closure parameters still extend a private copy.
    static NAMES: std::sync::OnceLock<std::collections::HashSet<&str>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| DEFAULT.split_whitespace().chain([
        "def", "mac", "fn", "if", "quote", "bquote", "comma", "comma-at",
        "where", "dyn", "after", "ccc", "thread", "o",
    ]).collect())
}

fn rewrite_library_names(v: &Value, op: bool, names: &std::collections::HashSet<Rc<str>>,
    keep: &std::collections::HashSet<&str>) -> Value {
    let Value::Pair(cell) = v else { return v.clone() };
    let (head, tail) = cell.borrow().clone();
    // The letu transformer emits a call to uvar, and drain's default
    // predicate is inserted into the generated call as code.
    if op && is_status(&head, "quote") {
        if let Value::Pair(arg) = &tail {
            let quoted = arg.borrow().0.clone();
            if is_status(&quoted, "no") || matches!(&quoted, Value::Pair(p) if is_status(&p.borrow().0, "uvar")) {
                return Value::pair_at(head, rewrite_library_names(&tail, false, names, keep), cell.source.get().cloned());
            }
        }
    }
    if op && is_status(&head, "quote") { return v.clone(); }
    if op && is_status(&head, "lit") {
        // Array literals can splice executable code inside a backquote.
        fn splice(v: &Value, names: &std::collections::HashSet<Rc<str>>,
                  keep: &std::collections::HashSet<&str>) -> Value {
            let Value::Pair(p) = v else { return v.clone() };
            let (head, tail) = p.borrow().clone();
            if is_status(&head, "comma") || is_status(&head, "comma-at") {
                return rewrite_library_names(v, true, names, keep);
            }
            let left = splice(&head, names, keep);
            let right = splice(&tail, names, keep);
            if super::eval::identical(&head, &left) && super::eval::identical(&tail, &right) {
                v.clone()
            } else { Value::pair_at(left, right, p.source.get().cloned()) }
        }
        return splice(v, names, keep);
    }
    let left = match &head {
        Value::Symbol(key) if !key.starts_with("bel/") && !keep.contains(key.as_ref())
            && names.contains(format!("bel/{key}").as_str()) => symbol(&format!("bel/{key}")),
        _ => rewrite_library_names(&head, true, names, keep),
    };
    // Case keys are literal symbols, even when a primitive shares the name.
    if op && is_status(&head, "case") {
        if let Ok(mut args) = proper_list(tail.clone()) {
            let len = args.len();
            for (i, arg) in args.iter_mut().enumerate() {
                if i % 2 == 1 && i + 1 < len { continue; }
                let single = Value::pair(arg.clone(), Value::Nil);
                let Value::Pair(row) = rewrite_library_names(&single, false, names, keep) else { unreachable!() };
                *arg = row.borrow().0.clone();
            }
            return Value::pair_at(left, super::eval::list(args), cell.source.get().cloned());
        }
    }
    // The evaluator looks up the dynamic error handler by the key err.
    // Qualifying that binding would let primitive errors escape the handler.
    let right = match &tail {
        Value::Pair(args) if op && is_status(&head, "dyn") && is_status(&args.borrow().0, "err") => {
            let (key, rest) = args.borrow().clone();
            Value::pair_at(key, rewrite_library_names(&rest, false, names, keep), args.source.get().cloned())
        }
        _ => rewrite_library_names(&tail, false, names, keep),
    };
    if super::eval::identical(&left, &head) && super::eval::identical(&right, &tail) { v.clone() }
    else { Value::pair_at(left, right, cell.source.get().cloned()) }
}

pub(super) fn library_body(body: &Value, bindings: &std::collections::HashSet<Rc<str>>) -> Value {
    rewrite_library_names(&qualify_bel_calls(body), true, bindings, kept_names())
}

// Only trim the initial library. A program can still define its own globals.
pub(super) fn finish_vocabulary(evaluator: &mut Evaluator) -> Result<(), String> {
    let keep = kept_names();
    let globe = evaluator.runtime_form(symbol("globe"))?;
    let rows = proper_list(globe.clone())?;
    let mut visible = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut available = std::collections::HashSet::new();
    for row in &rows {
        if let Value::Pair(cell) = row {
            if let Value::Symbol(name) = &cell.borrow().0 { available.insert(name.clone()); }
        }
    }
    for name in DEFAULT.split_whitespace() {
        if !available.contains(name) { return Err(format!("missing default name {name}")); }
    }
    for row in rows {
        if let Value::Pair(cell) = &row {
            let (key, value) = cell.borrow().clone();
            if let Value::Symbol(name) = &key {
                if !keep.contains(name.as_ref()) && available.contains(format!("bel/{name}").as_str()) {
                    continue;
                }
                // These handlers live in tables rather than named closures.
                // In particular, where uses locfns to recognize car and cdr.
                if name.as_ref() == "bel/locfns" {
                    for entry in proper_list(value.clone())? {
                        for handler in proper_list(entry)? {
                            qualify_library_calls(&handler, &available, keep, &mut seen)?;
                        }
                    }
                }
                if matches!(name.as_ref(), "bel/comfns" | "bel/virfns" | "bel/forms" | "bel/syntax") {
                    for entry in proper_list(value.clone())? {
                        if let Value::Pair(pair) = entry {
                            let (key, handler) = pair.borrow().clone();
                            qualify_library_calls(&key, &available, keep, &mut seen)?;
                            qualify_library_calls(&handler, &available, keep, &mut seen)?;
                        }
                    }
                }
                qualify_library_calls(&value, &available, keep, &mut seen)?;
            }
        }
        visible.push(row);
    }
    // Preserve the root used by the evaluator and the identity of live cells.
    let Value::Pair(root) = globe else { return Err("missing library globe".into()) };
    root.borrow_mut().0 = visible.remove(0);
    root.borrow_mut().1 = super::eval::list(visible);
    // Rebind expansion guards only at startup. A reload must not certify
    // application replacements as trusted transformers.
    if available.contains("id") {
        read_forms("(set rbel/source-fn-shape (rbel/copy-syntax rbel/source-fn)
                         rbel/source-do-shape (rbel/copy-syntax rbel/source-do)
                         rbel/fn-dependencies
                           (map rbel/expansion-dependency '(bel/no bel/id bel/car bel/cdr bquote list append bel/cons bel/reduce bel/join apply bel/spa bel/spd))
                         rbel/do-dependencies
                           (map rbel/expansion-dependency '(bel/reduce fn list bel/uvar bel/vmark bel/no bel/id bel/car bel/cdr bquote append bel/cons bel/join apply bel/spa bel/spd))
                         rbel/do-fn-dependencies
                           (map rbel/expansion-dependency '(fn bel/no bel/id bel/car bel/cdr bquote list)))",
                   None, |form| evaluator.runtime_form(form).map(Some))?;
    }
    Ok(())
}

// Bind private library references in the stored code, keeping quoted data,
// variables and the names chosen by application code intact.
fn qualify_library_calls(value: &Value, available: &std::collections::HashSet<Rc<str>>,
    keep: &std::collections::HashSet<&str>, seen: &mut std::collections::HashSet<*const crate::Pair>) -> Result<(), String> {
    let Value::Pair(literal) = value else { return Ok(()) };
    if !is_status(&literal.borrow().0, "lit") || !seen.insert(Rc::as_ptr(literal)) { return Ok(()); }
    let fields = proper_list(value.clone())?;
    match fields.as_slice() {
        [_, kind, transformer] if is_status(kind, "mac") =>
            qualify_library_calls(transformer, available, keep, seen)?,
        [_, kind, environment, parameters, body] if is_status(kind, "clo") => {
            let mut bound = std::collections::HashSet::new();
            for binding in proper_list(environment.clone())? {
                if let Value::Pair(cell) = binding {
                    if let Value::Symbol(name) = &cell.borrow().0 { bound.insert(name.clone()); }
                    qualify_library_calls(&cell.borrow().1, available, keep, seen)?;
                }
            }
            // Rewrite calls in library expressions and macro templates only.
            // Preserve literal symbols and parameter lists.
            let mut cursor = value.clone();
            for _ in 0..3 {
                let Value::Pair(link) = cursor else { unreachable!() };
                cursor = link.borrow().1.clone();
            }
            fn locals(v: &Value, names: &mut std::collections::HashSet<Rc<str>>) {
                match v {
                    Value::Symbol(s) => { names.insert(s.clone()); }
                    Value::Pair(p) => {
                        let fields = p.borrow();
                        if is_status(&fields.0, "o") || is_status(&fields.0, "t") {
                            if let Value::Pair(args) = &fields.1 {
                                locals(&args.borrow().0, names);
                            }
                        } else {
                            locals(&fields.0, names);
                            locals(&fields.1, names);
                        }
                    }
                    _ => {}
                }
            }
            locals(parameters, &mut bound);
            let mut keep = keep.clone();
            keep.extend(bound.iter().map(|s| s.as_ref()));
            for (field, op) in [(parameters, false), (body, true)] {
                let Value::Pair(link) = cursor else { unreachable!() };
                link.borrow_mut().0 = rewrite_library_names(field, op, available, &keep);
                cursor = link.borrow().1.clone();
            }
        }
        _ => {}
    }
    Ok(())
}

fn install_bel_namespace(evaluator: &mut Evaluator) -> Result<(), String> {
    let globe = evaluator.runtime_form(symbol("globe"))?;
    let mut seen = std::collections::HashSet::new();
    let mut exports = Vec::new();
    for binding in proper_list(globe.clone())? {
        let Value::Pair(cell) = binding else { continue };
        let key = cell.borrow().0.clone();
        let Value::Symbol(name) = &key else { continue };
        // The public backquote transformer builds qualified calls. The
        // bootstrap transformer still expands into private evaluator names.
        if name.as_ref() == "bquote" {
            let mac = Reader::new("(lit mac (lit prim rbel/public-bquote))").read_one()?;
            cell.borrow_mut().1 = mac;
        }
        let value = cell.borrow().1.clone();
        // Table assignment and character comparison also call Bel's map.
        // locfns stores two-element lists, comfns stores dotted pairs.
        if name.as_ref() == "locfns" {
            for row in proper_list(value.clone())? {
                for handler in proper_list(row)? {
                    qualify_bel_closure(&handler, &mut seen)?;
                }
            }
        }
        qualify_bel_closure(&value, &mut seen)?;
        if matches!(name.as_ref(), "comfns" | "syntax" | "virfns" | "forms") {
            for row in proper_list(value.clone())? {
                if let Value::Pair(pair) = row {
                    let (predicate, compare) = pair.borrow().clone();
                    qualify_bel_closure(&predicate, &mut seen)?;
                    qualify_bel_closure(&compare, &mut seen)?;
                }
            }
        }
        // A bel/ alias would cause finish_vocabulary to hide the qualified
        // standard library operation along with bare Bel names.
        if name.starts_with("rbel/") || name.starts_with("bel/") || name.starts_with("std/") {
            continue;
        }
        // Retain shared spellings until RBel defines its own operation.
        if let Some(qualified) = bel_override(&key) {
            cell.borrow_mut().0 = qualified;
        } else {
            exports.push(Value::pair(symbol(&format!("bel/{name}")), value.clone()));
        }
    }
    // Keep the existing primitives inside the compiler's bounded lookup.
    let mut cursor = globe;
    while let Value::Pair(link) = cursor {
        let tail = link.borrow().1.clone();
        if matches!(tail, Value::Nil) {
            link.borrow_mut().1 = super::eval::list(exports);
            break;
        }
        cursor = tail;
    }
    Ok(())
}

pub(super) fn start_bel(evaluator: &mut Evaluator, source: &str) -> Result<(), String> {
    // Keep the published reference intact while installing the host's existing
    // evaluator and host-value adaptations at the corresponding source forms.
    let mut replacements = Vec::new();
    read_forms(include_str!("../../areas/rbel/bootstrap-reference-overrides.bel"), None, |form| {
        replacements.push(form);
        Ok(None)
    })?;
    fn definition_key(value: &Value) -> Option<(Rc<str>, Rc<str>)> {
        let fields = proper_list(value.clone()).ok()?;
        match fields.as_slice() {
            [Value::Symbol(kind), Value::Symbol(name), ..] => Some((kind.clone(), name.clone())),
            _ => None,
        }
    }
    fn public_expander(value: &Value) -> Value {
        match value {
            Value::Symbol(name) => match name.as_ref() {
                "bqex" | "bqexpair" | "bqthru" => symbol(&format!("rbel/public-{name}")),
                "cons" | "spa" | "spd" => symbol(&format!("bel/{name}")),
                _ => value.clone(),
            },
            Value::Pair(pair) => {
                let (head, tail) = &*pair.borrow();
                Value::pair_at(public_expander(head), public_expander(tail), pair.source.get().cloned())
            }
            _ => value.clone(),
        }
    }
    let replacement = |form: Value, runtime: bool| -> Value {
        if !runtime && definition_key(&form).is_some_and(|(kind, name)| kind.as_ref() == "def" && name.as_ref() == "mem") {
            return form;
        }
        let Some(selected) = definition_key(&form).and_then(|wanted|
            replacements.iter().find(|candidate| definition_key(candidate).as_ref() == Some(&wanted))) else {
            return form;
        };
        // Bind the implementation at the reference form's source site, so
        // ownership and diagnostics still identify the published definition.
        if let (Value::Pair(original), Value::Pair(implementation)) = (&form, selected) {
            let (head, tail) = implementation.borrow().clone();
            let selected = Value::pair(head, tail);
            if let (Some(site), Value::Pair(pair)) = (original.source.get(), &selected) {
                let _ = pair.source.set(site.clone());
            }
            selected
        } else {
            form
        }
    };
    read_forms(include_str!("../../areas/rbel/bootstrap-patterns.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    read_forms(include_str!("../../areas/rbel/bootstrap-sampling.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    read_forms(include_str!("../../areas/rbel/bootstrap-sort.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    read_forms(include_str!("../../areas/rbel/bootstrap-arithmetic.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    let mut public = Vec::new();
    scan_document(evaluator, source, |evaluator, kind, line, body| {
        match &kind {
            BlockKind::Runtime(_) => read_source_forms(evaluator, &body, line + 1, |evaluator, form| {
                evaluator.runtime_form(replacement(form, true)).map(|_| None)
            }).map_err(|error| code_diagnostic(line, None, &error)),
            BlockKind::Code(name, bootstrap) => {
                if *bootstrap {
                    read_source_forms(evaluator, &body, line + 1, |evaluator, form| {
                        // Compile a second copy of the backquote helpers for public
                        // expansion. Only generated constructors change. Unquoted
                        // user expressions are supplied later and keep their scope.
                        if let Some((kind, name)) = definition_key(&form) {
                            if kind.as_ref() == "def" && matches!(name.as_ref(), "bqex" | "bqexpair" | "bqthru") {
                                evaluator.runtime_form(public_expander(&form))?;
                            }
                        }
                        evaluator.runtime_form(replacement(form, true)).map(|_| None)
                    }).map_err(|error| code_diagnostic(line, name.as_deref(), &error))?;
                }
                public.push((BlockKind::Code(name.clone(), false), line, body));
                Ok(None)
            }
            BlockKind::Output | BlockKind::Example(_) | BlockKind::String(_) | BlockKind::Bound(_, _) => Ok(None),
        }
    })?;
    read_forms(include_str!("../../areas/rbel/bootstrap-library.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    read_forms(include_str!("../../areas/rbel/bootstrap-words.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    read_forms(include_str!("../../areas/rbel/bootstrap-dispatch.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    // Like ccc, but hand the current stacks to a scheduler and run its
    // callback on empty stacks. Parking must not unwind after frames.
    // Resume consumes one argument. The future discards that synthetic
    // value and reinstates the exact interrupted result stack.
    read_forms("(form rbel/park ((f) a s r m)
                  (if (cdr (binding 'lock s))
                      (sigerr 'park-under-lock s r m)
                      (mev (list (list (list f (list 'lit 'cont s r)) a)) nil m)))
                (def rbel/checkpoint (s r m hook)
                  (if (or (no s) (car m) (cdr (binding 'lock s)))
                      (mev s r m)
                      (let next (cons (fu (s r m) (mev s (cdr r) m)) s)
                        (mev (list (list (list hook (list 'lit 'cont next r)) nil))
                             nil m))))",
               evaluator.source(), |form| evaluator.runtime_form(form).map(Some))?;
    evaluator.install_reader()?;
    evaluator.activate_bundled_compiler(false);
    // The first public reference block loads the bootstrap copy of the
    // foundational functions. Its bindings belong to the reference library.
    let mut public = public.into_iter();
    let (kind, line, body) = public.next().ok_or("missing Bel foundation block")?;
    execute_block(evaluator, kind, line, &body, &mut |_, _| Ok(()))?;
    let assignment = Source::bundled("bootstrap-assignment.bel")?;
    read_forms(&assignment.read()?, Some(Rc::new(assignment)), |form| {
        evaluator.runtime_form(form).map(Some)
    })?;
    evaluator.activate_bundled_compiler(false);
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    let mut numeric = Vec::new();
    let mut source_aif = None;
    for (kind, line, body) in public {
        let BlockKind::Code(name, false) = kind else { unreachable!() };
        read_source_forms(evaluator, &body, line + 1, |evaluator, form| {
            let result = evaluate_document_form(evaluator, replacement(form.clone(), false), &mut |_, _| Ok(()))?;
            if let Value::Pair(call) = &form {
                let fields = call.borrow();
                if is_status(&fields.0, "mac") {
                    if let Value::Pair(operands) = &fields.1 {
                        if is_status(&operands.borrow().0, "aif") {
                            source_aif = result.clone();
                        }
                    }
                }
            }
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            evaluator.collect_numeric(&form, &mut numeric);
            Ok(result)
        }).map_err(|error| code_diagnostic(line, name.as_deref(), &error))?;
    }
    // The frozen guide installs its bootstrap aif immediately after the
    // original macro. Restore the original closure for ordinary programs.
    if let Some(aif) = source_aif {
        let globe = evaluator.runtime_form(symbol("globe"))?;
        evaluator.runtime_call("bootstrap-bind-global", vec![globe, symbol("aif"), aif])?;
    }
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    {
        for form in numeric {
            evaluator.runtime_form(form)?;
        }
        read_forms(include_str!("../../areas/rbel/bootstrap-numeric.bel"), evaluator.source(),
                   |form| evaluator.runtime_form(form).map(Some))?;
    }
    read_forms(include_str!("../../areas/rbel/bootstrap-io.bel"), evaluator.source(),
               |form| evaluator.runtime_form(form).map(Some))?;
    read_source_forms(evaluator, include_str!("../../areas/rbel/bootstrap-large-integers.bel"), 1,
        |evaluator, form| evaluate_document_form(evaluator, form, &mut |_, _| Ok(())))?;
    evaluator.install_compact_equality()?;
    install_bel_namespace(evaluator)?;
    // The expansion guards captured bootstrap spellings before the public
    // names were installed. Match the final transformer and dependencies.
    read_forms("(set rbel/source-fn-shape (rbel/copy-syntax rbel/source-fn)
                     rbel/source-do-shape (rbel/copy-syntax rbel/source-do)
                     rbel/fn-dependencies
                       (map rbel/expansion-dependency '(no id bel/car bel/cdr bquote list append bel/cons bel/reduce join apply spa spd))
                     rbel/do-dependencies
                       (map rbel/expansion-dependency '(bel/reduce fn list uvar vmark no id bel/car bel/cdr bquote append bel/cons join apply spa spd))
                     rbel/do-fn-dependencies
                       (map rbel/expansion-dependency '(fn no id bel/car bel/cdr bquote list)))",
               None, |form| evaluator.runtime_form(form).map(Some))?;
    evaluator.runtime_call("rbel/install-printer-bindings", vec![]).map(|_| ())
}

// Output fences interrupt examples without ending the form/expectation pair.
// Keep newlines for skipped delimiters and output so source diagnostics retain
// their original line numbers. Other blocks and intervening prose end the pair.
pub(super) fn scan_document(
    evaluator: &mut Evaluator,
    source: &str,
    mut execute: impl FnMut(&mut Evaluator, BlockKind, usize, String) -> Result<Option<Value>, String>,
) -> Result<Option<Value>, String> {
    let mut pending: Option<(Option<String>, usize, String)> = None;
    let mut interrupted = false;
    let mut last_end = 0;
    let mut last = None;
    scan_document_blocks(evaluator, source, |evaluator, kind, line, body| {
        let contiguous = source.lines().skip(last_end).take(line.saturating_sub(last_end + 1))
            .all(|text| text.trim().is_empty());
        let end = line + body.bytes().filter(|byte| *byte == b'\n').count() + 1;
        match kind {
            BlockKind::Output if pending.is_some() && contiguous => { interrupted = true; }
            BlockKind::Example(name) if pending.is_some() && interrupted && contiguous => {
                let (_, start, saved) = pending.as_mut().unwrap();
                let gap = line - *start - saved.bytes().filter(|byte| *byte == b'\n').count();
                saved.push_str(&"\n".repeat(gap));
                saved.push_str(&body);
                // A newly reopened example can be interrupted again.
                let _ = name;
                interrupted = false;
            }
            kind => {
                if let Some((name, start, saved)) = pending.take() {
                    if let Some(value) = execute(evaluator, BlockKind::Example(name), start, saved)? { last = Some(value); }
                }
                interrupted = false;
                match kind {
                    BlockKind::Example(name) => pending = Some((name, line, body)),
                    BlockKind::Output => {}
                    kind => if let Some(value) = execute(evaluator, kind, line, body)? { last = Some(value); },
                }
            }
        }
        last_end = end;
        Ok(None)
    })?;
    if let Some((name, line, body)) = pending {
        if let Some(value) = execute(evaluator, BlockKind::Example(name), line, body)? { last = Some(value); }
    }
    Ok(last)
}

pub(super) fn scan_document_blocks(
    evaluator: &mut Evaluator,
    source: &str,
    mut execute: impl FnMut(&mut Evaluator, BlockKind, usize, String) -> Result<Option<Value>, String>,
) -> Result<Option<Value>, String> {
    let mut last = None;
    let mut state = Value::Nil;
    let lines = source.split_inclusive('\n').enumerate().map(Some).chain(std::iter::once(None));
    for line in lines {
        let (text, words, number) = match line {
            Some((offset, line)) => {
                let words = if line.trim_start().starts_with('`') { fence_words(line) } else { Value::Nil };
                let text = Value::list(line.chars().map(Value::Character), Value::Nil);
                (text, words, text_value(&(offset + 1).to_string()))
            }
            None => (Value::Nil, Value::Nil, Value::Nil),
        };
        let outcome = proper_list(evaluator.runtime_call("rbel/document-line", vec![state, text, words, number])?)?;
        let [next, event] = outcome.as_slice() else {
            return Err("invalid document scan result".into());
        };
        state = next.clone();
        if matches!(event, Value::Nil) { continue }
        let Value::Pair(event) = event else { return Err("invalid document scan event".into()) };
        let (descriptor, block) = event.borrow().clone();
        let Value::Pair(block) = block else { return Err("invalid document scan block".into()) };
        let (number, lines) = block.borrow().clone();
        let line = bel_text(number)?.parse::<usize>().map_err(|_| "invalid document line number")?;
        let Some(kind) = block_kind(descriptor)? else {
            return Err(format!("{line}: unclosed RBel block"));
        };
        if let Some(value) = execute(evaluator, kind, line, fragments(lines)?)? {
            last = Some(value);
        }
    }
    Ok(last)
}

pub(super) fn run_source(evaluator: &mut Evaluator, path: &Path, source: &str,
                         mut report: impl FnMut(&mut Evaluator, Value) -> Result<(), String>) -> Result<Option<Value>, String> {
    with_source_locals(evaluator, path, source, |evaluator| {
        if path.extension().is_some_and(|extension| extension == "bel") {
            load_code(evaluator, source, 1, &mut report).map_err(|error| format!("{}: {error}", path.display()))
        } else {
            load_document_code(evaluator, source, report).map_err(|error| format!("{}:{error}", path.display()))
        }
    })
}

fn block_kind(descriptor: Value) -> Result<Option<BlockKind>, String> {
    let mut fields = proper_list(descriptor)?;
    let Some(Value::Symbol(kind)) = fields.first() else { return Ok(None) };
    let unbound_len = if kind.as_ref() == "code" { 3 } else { 2 };
    let binding = if fields.len() == unbound_len + 1 {
        let name = fence_name(&fields.pop().unwrap())?.ok_or("missing bind target")?;
        Some(name)
    } else { None };
    let kind = match fields.as_slice() {
        [Value::Symbol(kind), _] if matches!(kind.as_ref(), "stdout" | "stderr") => BlockKind::Output,
        [Value::Symbol(kind), name] if kind.as_ref() == "runtime" => BlockKind::Runtime(fence_name(name)?),
        [Value::Symbol(kind), name] if kind.as_ref() == "example" => BlockKind::Example(fence_name(name)?),
        [Value::Symbol(kind), name] if kind.as_ref() == "string" => BlockKind::String(fence_name(name)?),
        [Value::Symbol(kind), name, bootstrap] if kind.as_ref() == "code" =>
            BlockKind::Code(fence_name(name)?, !matches!(bootstrap, Value::Nil)),
        _ => return Err("invalid fence descriptor".into()),
    };
    if let Some(binding) = binding {
        if !matches!(kind, BlockKind::Code(_, false) | BlockKind::String(_)) {
            return Err("bind is supported on string and ordinary code blocks".into());
        }
        Ok(Some(BlockKind::Bound(Box::new(kind), binding)))
    } else { Ok(Some(kind)) }
}

pub(super) fn binding_symbol(evaluator: &mut Evaluator, name: &str) -> Result<Value, String> {
    let value = if evaluator.has_bel_reader() {
        super::document_repl::read_one(evaluator, name)
    } else { Reader::new(name).read_one().map_err(str::to_owned) }
        .map_err(|_| "bind target must be one symbol")?;
    if !matches!(&value, Value::Symbol(symbol) if symbol.as_ref() == name) {
        return Err("bind target must be one symbol".into());
    }
    Ok(value)
}

// Go through set so ownership, warnings, and compiler invalidation follow
// exactly the same path as an explicit assignment at the block's source site.
pub(super) fn bind_value(evaluator: &mut Evaluator, name: &str, value: Value,
                         site: SourceSite) -> Result<(), String> {
    let form = super::eval::list([symbol("set"), binding_symbol(evaluator, name)?,
        super::eval::list([symbol("quote"), value])]);
    if let Value::Pair(pair) = &form { let _ = pair.source.set(Rc::new(site)); }
    evaluate_document_form(evaluator, form, &mut |_, _| Ok(()))?;
    Ok(())
}

fn fence_name(name: &Value) -> Result<Option<String>, String> {
    match name {
        Value::Nil => Ok(None),
        Value::Pair(pair) => proper_list(pair.borrow().1.clone())?.into_iter()
            .map(|value| match value {
                Value::Character(c) => Ok(c),
                _ => Err("invalid fence name".into()),
            }).collect::<Result<String, _>>().map(Some),
        _ => Err("invalid fence name".into()),
    }
}

fn evaluate_document_form(evaluator: &mut Evaluator, form: Value, report: &mut impl FnMut(&mut Evaluator, Value) -> Result<(), String>)
                          -> Result<Option<Value>, String> {
    if !evaluator.has_block_evaluator() {
        let show = evaluator.document_output(form.clone())?;
        // During bootstrap the Bel block evaluator and example policy are
        // still being installed. Only the file declaration needs handling.
        let value = if matches!(&form, Value::Pair(call) if is_status(&call.borrow().0, "namespace")) {
            evaluator.evaluate_document_expression(form)?
        } else {
            evaluator.evaluate_bel(form)?
        };
        if show { report(evaluator, value.clone())?; }
        return Ok(Some(value));
    }
    let result = evaluate_form(evaluator, "code", form, Value::Nil);
    for value in std::mem::take(&mut evaluator.loaded_output) {
        report(evaluator, value)?;
    }
    let (status, value) = result?;
    match status.as_ref() {
        "visible" => report(evaluator, value.clone())?,
        "quiet" => {}
        _ => return Err(format!("Bel evaluator: {}", bel_text(value)?)),
    }
    Ok(Some(value))
}

// Only scan the original source. A value containing braces stays data.
pub(super) fn interpolate_string(evaluator: &mut Evaluator, mut body: &str) -> Result<Value, String> {
    if !body.contains("{{") { return Ok(text_value(body)); }
    let mut output = String::new();
    while let Some((prefix, tail)) = body.split_once("{{") {
        if let Some(literal) = prefix.strip_suffix('\\') {
            output.push_str(literal);
            output.push_str("{{");
            body = tail;
            continue;
        }
        output.push_str(prefix);
        let mut quoted = false;
        let mut comment = false;
        let mut chars = tail.char_indices();
        let end = loop {
            match chars.next().ok_or("unterminated string interpolation")? {
                (_, '\n') => comment = false,
                _ if comment => (),
                (_, '\\') => { chars.next(); }
                (_, '"') => quoted = !quoted,
                (_, ';') if !quoted => comment = true,
                (i, '}') if !quoted && tail[i..].starts_with("}}") => break i,
                _ => (),
            }
        };
        let expression = tail[..end].trim();
        let form = super::document_repl::read_one(evaluator, expression)
            .map_err(|error| format!("invalid string interpolation: {error}"))?;
        let value = evaluator.evaluate_bel(form)?;
        output.push_str(&bel_text(value).map_err(|_| "string interpolation expected a string")?);
        body = &tail[end + 2..];
    }
    output.push_str(body);
    Ok(text_value(&output))
}

fn execute_block(evaluator: &mut Evaluator, kind: BlockKind, line: usize, body: &str,
                 report: &mut impl FnMut(&mut Evaluator, Value) -> Result<(), String>) -> Result<Option<Value>, String> {
    let name = match &kind { BlockKind::Code(name, _) | BlockKind::Runtime(name) | BlockKind::String(name) => name.clone(), _ => None };
    match kind {
        BlockKind::Output | BlockKind::Example(_) => Ok(None),
        BlockKind::String(_) => interpolate_string(evaluator, body).map(Some),
        BlockKind::Bound(inner, binding) => {
            binding_symbol(evaluator, &binding)?;
            let value = execute_block(evaluator, *inner, line, body, report)?.unwrap_or(Value::Nil);
            bind_value(evaluator, &binding, value.clone(),
                SourceSite { file: evaluator.source(), line: Some(line) })?;
            Ok(Some(value))
        }
        BlockKind::Code(_, false) => load_code(evaluator, body, line + 1, report),
        _ => read_source_forms(evaluator, body, line + 1, |evaluator, form| {
            evaluator.runtime_form(form.clone())?;
            if matches!(kind, BlockKind::Runtime(_)) { return Ok(None) }
            evaluate_document_form(evaluator, form, report)
        }),
    }.map_err(|error| code_diagnostic(line, name.as_deref(), &error))
}

fn code_diagnostic(line: usize, name: Option<&str>, error: &str) -> String {
    match name {
        Some(name) => format!("{line} [#{name}]: {error}"),
        None => format!("{line}: {error}"),
    }
}

fn load_code(
    evaluator: &mut Evaluator,
    source: &str,
    first_line: usize,
    report: &mut impl FnMut(&mut Evaluator, Value) -> Result<(), String>,
) -> Result<Option<Value>, String> {
    read_source_forms(evaluator, source, first_line, |evaluator, form| evaluate_document_form(evaluator, form, report))
}

fn read_source_forms(
    evaluator: &mut Evaluator,
    source: &str,
    first_line: usize,
    mut evaluate: impl FnMut(&mut Evaluator, Value) -> Result<Option<Value>, String>,
) -> Result<Option<Value>, String> {
    if !evaluator.has_bel_reader() {
        return read_forms_at(source, evaluator.source(), first_line, |form| evaluate(evaluator, form));
    }
    let budget = reader_budget();
    let mut cursor = source_text(source, evaluator.source(), first_line);
    let mut last = None;
    loop {
        let (status, value, rest) = reader_result(evaluator, cursor, &budget)?;
        match status.as_str() {
            "eof" => return Ok(last),
            "ok" => {
                cursor = rest;
                if let Some(value) = evaluate(evaluator, value)? {
                    last = Some(value);
                }
            }
            "invalid" | "incomplete" => return Err(bel_text(value)?),
            _ => return Err("invalid Bel reader status".into()),
        }
    }
}

pub(super) fn read_forms(source: &str, origin: Option<Rc<Source>>,
              evaluate: impl FnMut(Value) -> Result<Option<Value>, String>) -> Result<Option<Value>, String> {
    read_forms_at(source, origin, 1, evaluate)
}

fn read_forms_at(source: &str, origin: Option<Rc<Source>>, first_line: usize,
              mut evaluate: impl FnMut(Value) -> Result<Option<Value>, String>) -> Result<Option<Value>, String> {
    let mut reader = Reader::new(source);
    reader.source = origin;
    reader.input.1 = first_line;
    let mut last = None;
    loop {
        reader.skip_trivia();
        if reader.input.peek().is_none() {
            return Ok(last);
        }
        if let Some(value) = evaluate(reader.read_form(0)?)? {
            last = Some(value);
        }
    }
}

#[cfg(test)]
pub(super) fn check_examples(evaluator: &mut Evaluator, source: &str) -> Result<(), String> {
    check_examples_inner(evaluator, source, None)
}

#[cfg(test)]
pub(super) fn check_examples_with_runtime_factory(
    evaluator: &mut Evaluator, source: &str,
    mut factory: impl FnMut() -> Result<Evaluator, String>,
) -> Result<(), String> {
    check_examples_inner(evaluator, source, Some(&mut factory))
}

fn check_examples_inner(
    evaluator: &mut Evaluator, source: &str,
    mut runtime_factory: Option<&mut dyn FnMut() -> Result<Evaluator, String>>,
) -> Result<(), String> {
    evaluator.with_document_locals(|evaluator| scan_document(evaluator, source, |evaluator, kind, line, body| {
        if runtime_factory.is_some() { eprintln!("Checking RBel assertions at line {line}"); }
        if let BlockKind::Runtime(_) = &kind {
            if let Some(factory) = runtime_factory.as_mut() {
                let mut isolated = (**factory)()?;
                return execute_block(&mut isolated, kind, line, &body, &mut |_, _| Ok(()));
            }
        }
        let BlockKind::Example(name) = kind else {
            return execute_block(evaluator, kind, line, &body, &mut |_, _| Ok(()));
        };
        check_example_block(evaluator, &body, line, name.as_deref())?;
        Ok(None)
    })).map(|_| ())
}

#[cfg(test)]
pub(super) fn named_example(evaluator: &mut Evaluator, source: &str, test: &str) -> Result<(usize, String), String> {
    let target = test.replace('_', "-");
    let mut found = None;
    scan_document(evaluator, source, |_, kind, line, body| {
        if matches!(kind, BlockKind::Example(Some(name)) if name == target) {
            if found.replace((line, body)).is_some() {
                return Err(format!("duplicate example {target}"));
            }
        }
        Ok(None)
    })?;
    found.ok_or_else(|| format!("missing example {target}"))
}

#[cfg(test)]
pub(super) fn check_named_example(evaluator: &mut Evaluator, source: &str, test: &str) -> Result<(), String> {
    let (line, body) = named_example(evaluator, source, test)?;
    check_example_block(evaluator, &body, line, Some(test))
}

pub(super) fn check_example_block(evaluator: &mut Evaluator, body: &str, line: usize, name: Option<&str>) -> Result<(), String> {
    let diagnostic = |error: &str| code_diagnostic(line, name, error);
    let parsed = proper_list(read_section(evaluator, "example", text_value(body))?)?;
    if !is_status(&parsed[0], "ok") { return Err(diagnostic(&bel_text(parsed[1].clone())?)); }
    let entries = proper_list(proper_list(parsed[1].clone())?[0].clone())?;
    if entries.is_empty() { return Err(diagnostic("expected an example")); }
    for entry in entries {
        let fields = proper_list(entry)?;
        if matches!(fields[2], Value::Nil) { return Err(diagnostic("missing expectation")); }
        let (status, value) = evaluate_form(evaluator, "example", fields[1].clone(), fields[2].clone())
            .map_err(|error| diagnostic(&error))?;
        if status.as_ref() != "checked" {
            return Err(diagnostic(&bel_text(value).unwrap_or_else(|_| "missing expectation".into())));
        }
    }
    Ok(())
}

pub(super) fn check_expectation(evaluator: &mut Evaluator, expression: Value, expected: Value, should_equal: bool) -> Result<(), String> {
    let expectation = super::eval::list([symbol(if should_equal { "equal" } else { "different" }), expected]);
    let (status, value) = evaluate_form(evaluator, "example", expression, expectation)?;
    if status.as_ref() == "checked" { Ok(()) } else { Err(bel_text(value)?) }
}

pub(super) fn check_value(evaluator: &mut Evaluator, actual: Value, expected: Value, should_equal: bool) -> Result<(), String> {
    if evaluator.values_equal(actual.clone(), expected.clone())? == should_equal {
        Ok(())
    } else {
        let expectation = super::eval::list([symbol(if should_equal { "equal" } else { "different" }), expected]);
        let message = evaluator.runtime_call("rbel/expectation-error", vec![actual, expectation])?;
        Err(bel_text(message)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_examples_require_one_matching_block_and_check_its_result() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let source = "```rbel example=check-yes\nt\n=> nil\n```\n";
        assert!(named_example(&mut evaluator, source, "absent").is_err());
        assert!(named_example(&mut evaluator, &source.repeat(2), "check_yes").is_err());
        named_example(&mut evaluator, source, "check_yes").unwrap();
        assert!(check_named_example(&mut evaluator, source, "check_yes").is_err());
        check_named_example(&mut evaluator, &source.replace("=> nil", "=> t"), "check_yes").unwrap();
    }

    #[test]
    fn shared_vocabulary_does_not_freeze_library_bindings() {
        let body = Reader::new("(if flag (helper x) x)").read_one().unwrap();
        let mut bindings = std::collections::HashSet::new();
        bindings.insert(Rc::from("bel/if"));
        crate::assert_value(&library_body(&body, &bindings), "(if flag (helper x) x)");
        bindings.insert(Rc::from("bel/helper"));
        crate::assert_value(&library_body(&body, &bindings), "(if flag (bel/helper x) x)");
        bindings.clear();
        crate::assert_value(&library_body(&body, &bindings), "(if flag (helper x) x)");
    }

    #[test]
    fn bel_qualification_preserves_case_keys_and_literal_data() {
        let read = |text| Reader::new(text).read_one().unwrap();
        for (before, after) in [
            ("(case f car (car xs) cdr (cdr xs) (len xs))",
             "(case f car (bel/car xs) cdr (bel/cdr xs) (bel/len xs))"),
            ("(bquote (lit arr (comma-at (car xs))))", "(bquote (lit arr (comma-at (bel/car xs))))"),
            ("(lit arr (comma-at (car xs)))", "(lit arr (comma-at (car xs)))"),
            ("(quote (car xs))", "(quote (car xs))"),
        ] {
            crate::assert_value(&qualify_bel_calls(&read(before)), after);
        }
    }

    #[test]
    fn rbel_lists_and_bel_calls_share_one_program() {
        let mut e = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        for name in ["car", "cdr", "cons", "len", "keep", "dedup", "cadr", "caddr", "load"] {
            assert!(e.evaluate_bel(symbol(name)).is_err(), "{name}");
            e.evaluate_bel(symbol(&format!("bel/{name}"))).unwrap();
        }
        let source = r#"
```rbel code
(bel/def double (x) (bel/+ x x))
```
```rbel example
(pipeline '(1 2 3 4 5) (filter odd?) (take 2) (map double))
=> (2 6)

(list (first '(a b)) (bel/first 1 '(a b)) (rest '(a b)) (length '(a b)))
=> (a (a) (b) 2)

(let xs '(a b c)
  (list (second xs) (third xs) (bel/cadr xs) (bel/caddr xs)))
=> (b c b c)

(let cadr 'local (list cadr 'caddr (bel/cadr '(a b))))
=> (local caddr b)

(bel/map bel/cons '(a b) '(1 2))
=> ((a . 1) (b . 2))

(list (bel/read (list "hello") 10) (bel/cut "hello" 2))
=> (hello "ello")

(let cons 'local `(cons ,cons))
=> (cons local)

(each x '(a b) (list x))
=> ((a) (b))

(bel/if t 'ready (error 'unused))
=> ready

(let tab (bel/table) (set (tab 'x) 'saved) (tab 'x))
=> saved

(if (bel/list< "ab" "ac") 'ordered 'wrong)
=> ordered
```
"#;
        check_examples(&mut e, source).unwrap();
    }

    #[test]
    fn active_reference_examples_run_in_source_order() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        // Give the original examples the guide's own bindings, including
        // helpers now available to applications only under bel/.
        let globe = evaluator.runtime_form(symbol("globe")).unwrap();
        let kept = kept_names();
        for binding in proper_list(evaluator.runtime_form(symbol("rbel/printer-globe")).unwrap()).unwrap() {
            if let Value::Pair(pair) = binding {
                let (key, value) = pair.borrow().clone();
                if let Value::Symbol(name) = &key {
                    if !name.contains('/') && !kept.contains(name.as_ref()) {
                        evaluator.runtime_call("bootstrap-bind-global", vec![globe.clone(), key, value]).unwrap();
                    }
                }
            }
        }
        // Run the frozen examples with the names they were written for.
        for name in ["--", "^w", "awhen", "nchar", "pushnew", "readall", "readas", "tabrem", "tem", "whilet", "wipe",
                     "reduce", "with", "map", "first", "function", "drop", "nth", "find", "sort", "car", "cdr", "cons", "len", "keep", "dedup", "cadr", "caddr", "load"] {
            let original = evaluator.evaluate_bel(symbol(&format!("bel/{name}"))).unwrap();
            let globe = evaluator.runtime_form(symbol("globe")).unwrap();
            evaluator.runtime_call("bootstrap-bind-global", vec![globe, symbol(name), original]).unwrap();
        }
        let source = include_str!("../../areas/rbel/bel.rbel.md");
        evaluator.bel_source = true;
        scan_document(&mut evaluator, source, |evaluator, kind, line, body| {
            if let BlockKind::Example(name) = kind {
                eprintln!("Checking reference example at line {line}");
                check_example_block(evaluator, &body, line, name.as_deref())?;
            }
            Ok(None)
        }).unwrap_or_else(|error| panic!("bel.rbel.md:{error}"));
    }

    #[test]
    fn named_code_runs_in_order_without_binding_the_label() {
        let source = r#"
```rbel code=answer
(set answer 'first)
(def read-answer () answer)
(define-function read-long-answer () answer)
(define-macro answer-form () (quote answer))
'last
```
```rbel pending-code=answer
'skipped
```
```rbel code
(read-answer)
(if t (set answer 'nested))
```
```rbel example
answer
=> nested
```
"#;
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        let mut values = Vec::new();
        load_document_code(&mut evaluator, source, |_, value| { values.push(value); Ok(()) }).unwrap();
        crate::assert_value(&crate::eval::list(values), "(last first nested)");
    }

    #[test]
    fn fence_scanner_respects_width_language_and_directives() {
        let source = r#"
````text
```rbel code
(err 'inside-text)
```
````
  ```` RbEl code=pending-block pending
(err 'pending)
`````
```rbel code type=example
(err 'example)
```
```rbel type=code
'loaded
```
"#;
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        let mut values = Vec::new();
        load_document_code(&mut evaluator, source, |_, value| { values.push(value); Ok(()) }).unwrap();
        crate::assert_value(&crate::eval::list(std::mem::take(&mut values)), "(loaded)");
        let source = "\r\n```rbel code\r\n'closed\r\n```\r\n```rbel code\r\n'never-run";
        let error = load_document_code(&mut evaluator, source, |_, value| { values.push(value); Ok(()) })
            .err().unwrap();
        crate::assert_value(&crate::eval::list(values), "(closed)");
        assert_eq!(error, "5: unclosed RBel block");
    }
}
