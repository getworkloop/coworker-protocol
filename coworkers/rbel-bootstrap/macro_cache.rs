//! Narrow trust for four audited private syntax constructors. This is not
//! a general purity assertion for macros or for decoded evaluator images.
use super::*;
use crate::HostExpansion;

const MACROS: &[&str] = &["and", "or", "case", "fu"];
const CONSUMERS: &[&str] = &["fn", "if", "quote", "let", "future-frame", "id", "car", "cdr", "and", "or"];
const HELPERS: &[&str] = &["no", "join", "list", "cons", "append", "reduce",
    "bootstrap-or-form", "bootstrap-thunk-form", "bootstrap-case-value", "bootstrap-case-tail",
    "bootstrap-case-arm", "bootstrap-case-function", "bootstrap-case-thunks", "bootstrap-case-select",
    "bootstrap-template", "bootstrap-parameter-list-p", "bootstrap-expand-fn", "host-expand-pattern-fn", "host-pattern-bind",
    "host-pattern-list", "host-pattern-let", "host-fresh-name", "host-pattern-contains"];

pub(super) struct Certificate {
    epoch: (u64, u64),
    macros: Vec<(Rc<str>, Value)>,
    consumers: Vec<(Rc<str>, Value)>,
    helpers: Vec<(Rc<str>, Value)>,
}

fn macro_tag(value: &Value, expected: &str) -> bool {
    let Value::Pair(root) = value else { return false };
    let root = root.borrow();
    if !matches!(&root.0, Value::Symbol(lit) if lit.as_ref() == "lit") { return false; }
    let Value::Pair(fields) = &root.1 else { return false };
    let fields = fields.borrow();
    if !matches!(&fields.0, Value::Symbol(tag) if tag.as_ref() == expected) { return false; }
    let Value::Pair(last) = &fields.1 else { return false };
    let exact = matches!(last.borrow().1, Value::Nil);
    exact
}

pub(super) fn normal_macro_tag(value: &Value) -> bool { macro_tag(value, "mac") }
pub(super) fn static_macro_tag(value: &Value) -> bool { macro_tag(value, "static-mac") }

impl Evaluator {
    fn normal_macro_attachment_valid(&self) -> bool {
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        return base::aot::normal_macro_sources_audited()
            && self.bundled_compiler.as_ref().is_some_and(|compiler|
                compiler.attached && compiler.dependencies == Some(self.compiler_dependencies()));
        #[cfg(not(any(rbel_startup_images, rbel_compile_builder)))]
        false
    }

    // Call only after constructing a fresh evaluator from audited bundled
    // sources or a particular embedded image, before evaluating user content.
    // Generic decode/restore and ordinary compiler reattachment never call it.
    pub(in super::super) fn certify_bundled_normal_macros(&mut self) {
        if self.normal_macros.is_some() || !self.normal_macro_attachment_valid() { return; }
        let capture = |names: &[&str]| names.iter().map(|name|
            self.globals.get(*name).cloned().map(|value| (Rc::from(*name), value)))
            .collect::<Option<Vec<_>>>();
        let (Some(macros), Some(consumers), Some(helpers)) =
            (capture(MACROS), capture(CONSUMERS), capture(HELPERS)) else { return };
        if !macros.iter().all(|(_, value)| normal_macro_tag(value)) { return; }
        // Successful attachment already protects the complete private graph;
        // an unchanged dependency epoch makes a second walk unnecessary.
        self.normal_macros = Some(Certificate { epoch: self.compiler_dependencies(), macros, consumers, helpers });
    }

    pub(super) fn normal_macro_epoch(&self) -> Option<(u64, u64)> {
        let certificate = self.normal_macros.as_ref()?;
        (certificate.epoch == self.compiler_dependencies() && self.normal_macro_attachment_valid())
            .then_some(certificate.epoch)
    }

    pub(super) fn normal_macro_allowed(&self, callable: &Value, scope: &Scope) -> Option<(u64, u64)> {
        let epoch = self.normal_macro_epoch()?;
        let certificate = self.normal_macros.as_ref()?;
        if !certificate.macros.iter().any(|(_, expected)| identical(callable, expected)) { return None; }
        certificate.consumers.iter().all(|(name, expected)|
            scope.get(name).cloned().or_else(|| self.globals.lookup(name))
                .is_some_and(|actual| identical(&actual, expected)))
            .then_some(epoch)
    }

    pub(super) fn normal_macro_operands_safe(&self, callable: &Value, operands: &[Value]) -> bool {
        let fu = self.normal_macros.as_ref().is_some_and(|certificate|
            certificate.macros.iter().any(|(name, value)| name.as_ref() == "fu" && identical(value, callable)));
        if !fu { return true; }
        // Pattern fn expansion allocates guards containing caller-visible
        // syntax. Only the direct rbel-closure constructor is reusable here.
        let Some(mut parameters) = operands.first().cloned() else { return false };
        for _ in 0..128 {
            match parameters {
                Value::Nil | Value::Symbol(_) => return true,
                Value::Pair(pair) => {
                    let (head, tail) = pair.borrow().clone();
                    if !matches!(head, Value::Symbol(_)) { return false; }
                    parameters = tail;
                }
                _ => return false,
            }
        }
        false
    }

    pub(super) fn expansion_cache_valid(&self, cache: &HostExpansion, scope: &Scope) -> bool {
        cache.revision == self.expansion_revision && match cache.normal_epoch {
            Some(epoch) => self.normal_macro_allowed(&cache.callable, scope) == Some(epoch),
            None => static_macro_tag(&cache.callable),
        }
    }

    pub(super) fn refresh_normal_macros_after_repl(&mut self, prior: Option<(u64, u64)>) {
        let Some(prior) = prior else { return };
        let Some(certificate) = self.normal_macros.as_ref() else { return };
        if certificate.epoch != prior || self.syntax_revision != prior.0 || !self.normal_macro_attachment_valid() { return; }
        if !certificate.macros.iter().chain(&certificate.consumers).chain(&certificate.helpers)
            .all(|(name, expected)| self.globals.get(name).is_some_and(|actual| identical(actual, expected))) { return; }
        let epoch = self.compiler_dependencies();
        self.normal_macros.as_mut().unwrap().epoch = epoch;
    }
}

#[cfg(all(test, rbel_startup_images))]
#[path = "macro_cache_tests.rs"]
mod tests;
