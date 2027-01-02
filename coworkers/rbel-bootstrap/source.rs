use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const BUNDLED: &[(&str, &str)] = &[
    ("cwp/entities/grant.rbel.md", include_str!("../../areas/cwp/entities/grant.rbel.md")),
    ("cwp/compile-entity.rbel.md", include_str!("../../areas/cwp/compile-entity.rbel.md")),
    ("cwp/entity.rbel.md", include_str!("../../areas/cwp/entity.rbel.md")),
    ("cwp/entity-expressions.rbel.md", include_str!("../../areas/cwp/entity-expressions.rbel.md")),
    ("cwp/entity-policy.rbel.md", include_str!("../../areas/cwp/entity-policy.rbel.md")),
    ("cwr/entity-query.rbel.md", include_str!("../../areas/cwr/entity-query.rbel.md")),
    ("cwp/cwp.rbel.md", include_str!("../../areas/cwp/cwp.rbel.md")),
    ("cwp/declarations.rbel.md", include_str!("../../areas/cwp/declarations.rbel.md")),
    ("cwp/grants.rbel.md", include_str!("../../areas/cwp/grants.rbel.md")),
    ("cwp/pack-composition.rbel.md", include_str!("../../areas/cwp/pack-composition.rbel.md")),
    ("cwr/entity-index.rbel.md", include_str!("../../areas/cwr/entity-index.rbel.md")),
    ("cwr/entity-policy.rbel.md", include_str!("../../areas/cwr/entity-policy.rbel.md")),
    ("cwr/entity-count.rbel.md", include_str!("../../areas/cwr/entity-count.rbel.md")),
    ("cwr/entity-expressions.rbel.md", include_str!("../../areas/cwr/entity-expressions.rbel.md")),
    ("cwr/runtime.rbel.md", include_str!("../../areas/cwr/runtime.rbel.md")),
    ("cwr/discovery.rbel.md", include_str!("../../areas/cwr/discovery.rbel.md")),
    ("cwr/legacy-conversations.rbel.md", include_str!("../../areas/cwr/legacy-conversations.rbel.md")),
    ("cwr/builtin.rbel.md", include_str!("../../areas/cwr/builtin.rbel.md")),
    ("cwr/adapters/software.rbel.md", include_str!("../../areas/cwr/adapters/software.rbel.md")),
    ("rbel.rbel.md", include_str!("../../areas/rbel/rbel.rbel.md")),
    ("component.rbel.md", include_str!("../../areas/rbel/component.rbel.md")),
    ("stdlib.rbel.md", include_str!("../../areas/rbel/stdlib.rbel.md")),
    ("stdlib/record.rbel.md", include_str!("../../areas/rbel/stdlib/record.rbel.md")),
    ("stdlib/json-aliases.rbel.md", include_str!("../../areas/rbel/stdlib/json-aliases.rbel.md")),
    ("stdlib/json/json.rbel.md", include_str!("../../areas/rbel/stdlib/json/json.rbel.md")),
    ("stdlib/json/schema.rbel.md", include_str!("../../areas/rbel/stdlib/json/schema.rbel.md")),
    ("stdlib/toml.rbel.md", include_str!("../../areas/rbel/stdlib/toml.rbel.md")),
    ("stdlib/yaml.rbel.md", include_str!("../../areas/rbel/stdlib/yaml.rbel.md")),
    ("subprocess.rbel.md", include_str!("../../areas/rbel/subprocess.rbel.md")),
    ("bel.rbel.md", include_str!("../../areas/rbel/bel.rbel.md")),
    ("base.bel", include_str!("../../areas/rbel/base.bel")),
    ("bootstrap-assignment.bel", include_str!("../../areas/rbel/bootstrap-assignment.bel")),
    ("scratch.rbel.md", include_str!("../../areas/rbel/scratch.rbel.md")),
    ("repl-start.rbel.md", include_str!("../../areas/rbel/repl-start.rbel.md")),
    ("repl-reader.rbel.md", include_str!("../../areas/rbel/repl-reader.rbel.md")),
    ("repl.rbel.md", include_str!("../../areas/rbel/repl.rbel.md")),
    ("cli.rbel.md", include_str!("../../areas/rbel/cli.rbel.md")),
    ("trace.rbel.md", include_str!("../../projects/cwp-launch/examples/document-edit/trace.rbel.md")),
];

#[derive(Clone, PartialEq, Eq)]
pub(super) enum Source {
    File(PathBuf),
    Hosted(PathBuf, Rc<str>),
    Bundled(&'static str),
}

#[derive(Clone)]
pub(super) struct SourceSite {
    pub(super) file: Option<Rc<Source>>,
    pub(super) line: Option<usize>,
}

// Keep the syntax location for loads and diagnostics. A bundled helper
// may read data for its immediate caller, but cannot pass that caller's
// bindings on to another module. Save both together across evaluator turns.
#[derive(Clone, Default)]
pub(super) struct SourceContext {
    pub(super) file: Option<Rc<Source>>,
    pub(super) resource_owner: Option<Rc<Source>>,
}

impl SourceContext {
    pub(super) fn document(file: Rc<Source>) -> Self {
        Self { file: Some(file.clone()), resource_owner: Some(file) }
    }

    pub(super) fn enter(&mut self, file: Option<Rc<Source>>) -> Self {
        let resource_owner = match file.as_deref() {
            Some(Source::Bundled(_)) => self.file.clone(),
            _ => file.clone(),
        };
        std::mem::replace(self, Self { file, resource_owner })
    }
}

impl Source {
    pub(super) fn matches_bundle(&self, name: &str, contents: &str) -> bool {
        self.path().file_name().is_some_and(|file| file == name) &&
            BUNDLED.iter().any(|(entry, builtin)| *entry == name && *builtin == contents)
    }

    pub(super) fn bundled(name: &str) -> Result<Self, String> {
        BUNDLED.iter().find(|(entry, _)| *entry == name)
            .map(|(entry, _)| Self::Bundled(entry))
            .ok_or_else(|| format!("unknown bundled source: {name}"))
    }

    pub(super) fn path(&self) -> &Path {
        match self {
            Self::File(path) | Self::Hosted(path, _) => path,
            Self::Bundled(name) => Path::new(name),
        }
    }

    pub(super) fn read(&self) -> Result<Cow<'static, str>, String> {
        match self {
            Self::Hosted(_, text) => Ok(Cow::Owned(text.to_string())),
            Self::File(path) => std::fs::read_to_string(path).map(Cow::Owned)
                .map_err(|error| format!("{}: {error}", path.display())),
            Self::Bundled(name) => BUNDLED.iter().find(|(entry, _)| entry == name)
                .map(|(_, source)| Cow::Borrowed(*source))
                .ok_or_else(|| format!("unknown bundled source: {name}")),
        }
    }
}

// Both hosts expose the same named resources. Directory children are
// selected from the bundle, never from the caller's working directory.
enum Binding {
    Document(&'static str),
    Directory(&'static str),
}

const BUILTINS: &[(&str, Binding)] = &[
    ("rbel", Binding::Document("rbel.rbel.md")),
    ("cwp", Binding::Document("cwp/cwp.rbel.md")),
    ("cwr", Binding::Document("cwr/builtin.rbel.md")),
    ("cwp-entities", Binding::Directory("cwp")),
    ("entity-index", Binding::Document("cwr/entity-index.rbel.md")),
    ("adapters", Binding::Directory("cwr/adapters")),
];

fn resolve_binding(reference: &str) -> Result<Source, String> {
    let (name, child) = match reference.split_once('/') {
        Some((name, path)) => (name, Some(path)),
        None => (reference, None),
    };
    let (_, resource) = BUILTINS.iter().find(|(key, _)| *key == name)
        .ok_or_else(|| format!("unknown binding: ~{name}"))?;
    match (resource, child) {
        (Binding::Document(file), None) => Source::bundled(file),
        (Binding::Document(_), _) => Err(format!("~{name} is a document")),
        (Binding::Directory(root), Some(path)) if !path.is_empty() =>
            Source::bundled(&format!("{root}/{path}")),
        (Binding::Directory(_), _) => Err(format!("~{name} is a directory")),
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum DocumentId {
    File(PathBuf),
    Hosted(PathBuf),
    Bundled(&'static str),
}

impl Source {
    pub(super) fn identity(&self) -> DocumentId {
        match self {
            Self::File(path) => DocumentId::File(path.clone()),
            Self::Hosted(path, _) => DocumentId::Hosted(path.clone()),
            Self::Bundled(name) => DocumentId::Bundled(name),
        }
    }
}

// Workspace paths come only from the caller. An inline declaration names
// a resource, never a path to open on behalf of the document.
#[derive(Default, Clone)]
pub(super) struct LocalBindings {
    pub(super) hosted: Option<fn(&Path, &str, &str) -> Result<Option<String>, String>>,
    resources: BTreeMap<String, PathBuf>,
    overrides: BTreeMap<(PathBuf, String), PathBuf>,
    declarations: BTreeMap<(PathBuf, String), String>,
}

fn alias_name(alias: &str) -> Result<&str, String> {
    let name = alias.strip_prefix('~').ok_or("expected ~NAME")?;
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        || BUILTINS.iter().any(|(builtin, _)| *builtin == name) {
        return Err(format!("invalid or reserved binding: {alias}"));
    }
    Ok(name)
}

impl LocalBindings {
    pub(super) fn parse(mut args: &[String]) -> Result<(Self, &[String]), String> {
        let file = |path: &str| {
            let resolved = Path::new(path).canonicalize().map_err(|e| format!("binding {path}: {e}"))?;
            if !resolved.is_file() { return Err(format!("expected a regular file: {path}")); }
            Ok(resolved)
        };
        let mut local = Self::default();
        loop {
            match args {
                [flag, id, path, rest @ ..] if flag == "--resource" => {
                    if local.resources.insert(id.clone(), file(path)?).is_some() {
                        return Err(format!("duplicate resource: {id}"));
                    }
                    args = rest;
                }
                [flag, owner, alias, path, rest @ ..] if flag == "--override" => {
                    let key = (file(owner)?, alias_name(alias)?.to_owned());
                    if local.overrides.insert(key, file(path)?).is_some() {
                        return Err(format!("duplicate override: {alias} in {owner}"));
                    }
                    args = rest;
                }
                [flag, ..] if flag == "--resource" || flag == "--override" =>
                    return Err("expected --resource ID FILE or --override CONSUMER ~NAME FILE".into()),
                _ => return Ok((local, args)),
            }
        }
    }
}

pub(super) struct Document {
    pub(super) bindings: LocalBindings,
    pub(super) loaded: std::collections::BTreeSet<DocumentId>,
    root: PathBuf,
    pub(super) reader: Option<Rc<dyn Fn(&str) -> Result<Option<String>, String>>>,
    pub(super) entry: Option<Source>,
    pub(super) chain: Vec<Source>,
}

impl Document {
    pub(super) fn stdin() -> Result<Self, String> {
        let root = std::env::current_dir().and_then(|path| path.canonicalize())
            .map_err(|error| format!("working directory: {error}"))?;
        Ok(Self { bindings: Default::default(), root, loaded: Default::default(), entry: None, reader: None, chain: vec![] })
    }

    pub(super) fn file(path: &Path) -> Result<Self, String> {
        let path = path.canonicalize().map_err(|error| format!("{}: {error}", path.display()))?;
        let mut context = Self::stdin()?;
        if !path.starts_with(&context.root) {
            context.root = path.parent().ok_or("document has no parent")?.to_owned();
        }
        context.chain.push(Source::File(path));
        Ok(context)
    }

    pub(super) fn bind_resources(&mut self, origin: Option<&Source>, entries: Vec<(String, String)>) -> Result<(), String> {
        let Some(Source::File(owner) | Source::Hosted(owner, _)) = origin.or_else(|| self.current()) else {
            return Err("bind-resources requires a local or hosted document".into());
        };
        let mut additions = BTreeMap::new();
        for (alias, id) in entries {
            let key = (owner.clone(), alias_name(&alias)?.to_owned());
            if self.bindings.declarations.get(&key).is_some_and(|old| old != &id)
                || additions.insert(key, id).is_some() {
                return Err(format!("duplicate declaration: {alias}"));
            }
        }
        self.bindings.declarations.extend(additions);
        Ok(())
    }

    pub(super) fn current(&self) -> Option<&Source> {
        self.chain.last().or(self.entry.as_ref())
    }

    // Only declared local aliases are data handles. Reading never
    // evaluates a source or changes the require registry.
    pub(super) fn resource(&self, alias: &str, origin: Option<&Source>) -> Result<Source, String> {
        alias_name(alias)?;
        self.resolve(alias, origin)
    }

    pub(super) fn resolve(&self, reference: &str, origin: Option<&Source>) -> Result<Source, String> {
        self.resolve_request(reference, origin, false)?.ok_or_else(|| "missing source".into())
    }

    // None means the resolved document was already evaluated. A hosted
    // reader can be effectful, so consult the registry before calling it.
    pub(super) fn resolve_request(&self, reference: &str, origin: Option<&Source>, once: bool) -> Result<Option<Source>, String> {
        // ~@ selects the host root even inside a nested or bundled document.
        let rooted = reference.strip_prefix("~@/");
        let (reference, current) = match rooted {
            Some(path) => (path, None),
            None => (reference, origin.or_else(|| self.current())),
        };
        // Reject parent steps before joining or normalizing, even inside the root.
        if reference.split('/').any(|part| part == "..") || reference.contains(['\\', ':', '\0']) {
            return Err(format!("invalid source path: {reference}"));
        }
        if rooted.is_none() {
            if let Some(binding) = reference.strip_prefix('~') {
                if let Some(owner @ (Source::File(_) | Source::Hosted(_, _))) = current {
                    let key = (owner.path().to_owned(), binding.to_owned());
                    if let Some(id) = self.bindings.declarations.get(&key) {
                        let missing = || format!("unresolved binding: ~{binding} ({id})");
                        if matches!(owner, Source::Hosted(..)) {
                            let resolve = self.bindings.hosted.ok_or_else(missing)?;
                            let path = resolve(owner.path(), binding, id)?.ok_or_else(missing)?;
                            // Reuse host-root validation, cycle checks and require-once.
                            return self.resolve_request(&format!("~@/{path}"), None, once);
                        }
                        let path = self.bindings.overrides.get(&key)
                            .or_else(|| self.bindings.resources.get(id)).ok_or_else(missing)?;
                        return self.check_cycle(Source::File(path.clone()), once);
                    }
                }
                let source = resolve_binding(binding)?;
                return self.check_cycle(source, once);
            }
        }
        let relative = Path::new(reference);
        if reference.is_empty() || relative.is_absolute()
            || reference.starts_with('~') {
            return Err(format!("load expects a relative document path: {reference}"));
        }
        let source = match current {
            Some(Source::Bundled(name)) => {
                let path = Path::new(name).with_file_name(relative);
                let (entry, _) = BUNDLED.iter().find(|(entry, _)| path == Path::new(entry))
                    .ok_or_else(|| format!("load: no bundled source {reference}"))?;
                Source::Bundled(entry)
            }
            current if self.reader.is_some() => {
                let read = self.reader.as_ref().unwrap();
                let mut path = current.and_then(|s| s.path().parent()).unwrap_or(Path::new("")).to_owned();
                for part in relative.components() {
                    if let std::path::Component::Normal(name) = part { path.push(name); }
                }
                if self.chain.iter().any(|s| matches!(s, Source::Hosted(p, _) if *p == path)) {
                    return Err(format!("cyclic load: {}", path.display()));
                }
                if once && self.loaded.contains(&DocumentId::Hosted(path.clone())) {
                    return Ok(None);
                }
                let read_file = |path: &Path| {
                    let key = path.to_str().ok_or("invalid source path")?;
                    read(key).map_err(|e| format!("load {key}: {e}"))
                };
                let text = read_file(&path)?.ok_or("load expected a document, got a directory")?;
                Source::Hosted(path, Rc::from(text))
            }
            current => {
                let directory = current.and_then(|source| source.path().parent()).unwrap_or(&self.root);
                let mut path = directory.join(relative);
                // A denied read or a broken local symlink must not fall through to the bundle.
                if rooted.is_none() && reference == "rbel.rbel.md" &&
                    matches!(path.symlink_metadata(), Err(error) if error.kind() == ErrorKind::NotFound) {
                    Source::bundled(reference)?
                } else {
                    path = self.authorize(&path, directory)?;
                    if !path.is_file() {
                        return Err(format!("load expected a regular source file: {}", path.display()));
                    }
                    Source::File(path)
                }
            }
        };
        self.check_cycle(source, once)
    }

    fn check_cycle(&self, source: Source, once: bool) -> Result<Option<Source>, String> {
        if self.chain.contains(&source) {
            return Err(format!("cyclic load: {}", source.path().display()));
        }
        Ok((!once || !self.loaded.contains(&source.identity())).then_some(source))
    }

    fn authorize(&self, path: &Path, directory: &Path) -> Result<PathBuf, String> {
        let path = path.canonicalize().map_err(|error| format!("load source {}: {error}", path.display()))?;
        // A bound file may live outside the entry root. Its relative loads
        // still have to stay below the importing file's canonical directory.
        let allowed = directory.starts_with(&self.root) || self.bindings.resources.values()
            .chain(self.bindings.overrides.values())
            .any(|file| file.parent().is_some_and(|root| directory.starts_with(root)));
        if !allowed || !path.starts_with(directory) {
            return Err(format!("load source read denied: {}", path.display()));
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bound_resources_resolve_by_kind_and_keep_source_identity() {
        let mut context = Document::stdin().unwrap();
        for name in ["~rbel", "~cwp", "~cwr", "~adapters/software.rbel.md"] {
            assert!(matches!(context.resolve(name, None), Ok(Source::Bundled(_))));
        }
        for name in ["~missing", "~cwp/", "~cwp/child", "~adapters", "~adapters/",
                     "~adapters/missing", "~adapters/../runtime.rbel.md"] {
            assert!(context.resolve(name, None).is_err(), "{name}");
        }
        context.chain.push(Source::bundled("cwp/cwp.rbel.md").unwrap());
        assert!(context.resolve("~cwp", None).is_err());
    }

    #[test]
    fn host_root_is_independent_of_the_loading_document() {
        let context = Document {
            bindings: Default::default(), root: PathBuf::new(), loaded: Default::default(), entry: None,
            reader: Some(Rc::new(|key| Ok((key != "pkg").then(|| key.to_owned())))),
            chain: vec![Source::Hosted("nested/main.bel".into(), Rc::from(""))],
        };
        for (reference, key) in [("~@/pkg/MAIN.rbel.md", "pkg/MAIN.rbel.md"), ("~@/one.bel", "one.bel"), ("./one.bel", "nested/one.bel")] {
            assert_eq!(context.resolve(reference, None).unwrap().read().unwrap(), key);
        }
        for reference in ["~@/pkg", "../one.bel", "sub/../one.bel", "~@/nested/../one.bel", r"..\one.bel", "~@/../one.bel", "~@//one.bel", "~@/", "~office/x", "cwp://x", "~@/nested/main.bel"] {
            assert!(context.resolve(reference, None).is_err());
        }
    }

    #[test]
    fn local_loads_stay_within_the_canonical_read_boundary() {
        let root = Path::new("areas/rbel").canonicalize().unwrap();
        let context = Document { bindings: Default::default(), root: root.clone(), loaded: Default::default(), entry: None, reader: None, chain: vec![] };
        for reference in ["../cwp/cwp.rbel.md", "missing/../base.bel", "/base.bel", "~@/../cwp/cwp.rbel.md", "cwp://x"] {
            assert!(context.resolve(reference, None).is_err());
        }
        let nested = Source::File(root.join("stdlib/main.bel"));
        for reference in ["../base.bel", "~@/stdlib/../base.bel", "json/../json/json.rbel.md"] {
            assert!(context.resolve(reference, Some(&nested)).err().unwrap().contains("invalid source path"));
        }
        assert_eq!(context.resolve("~@/base.bel", Some(&nested)).unwrap().path(), root.join("base.bel"));
        let source = context.resolve("rbel.rbel.md", None).unwrap();
        assert_eq!(source.path(), root.join("rbel.rbel.md"));
    }
}
