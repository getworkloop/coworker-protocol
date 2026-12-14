use std::borrow::Cow;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const BUNDLED: [(&str, &str); 16] = [
    ("rbel.rbel.md", include_str!("../../areas/rbel/rbel.rbel.md")),
    ("stdlib.rbel.md", include_str!("../../areas/rbel/stdlib.rbel.md")),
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

pub(super) struct Document {
    root: PathBuf,
    pub(super) reader: Option<Rc<dyn Fn(&str) -> Result<Option<String>, String>>>,
    pub(super) chain: Vec<Source>,
}

impl Document {
    pub(super) fn stdin() -> Result<Self, String> {
        let root = std::env::current_dir().and_then(|path| path.canonicalize())
            .map_err(|error| format!("working directory: {error}"))?;
        Ok(Self { root, reader: None, chain: vec![] })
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

    pub(super) fn resolve(&self, reference: &str, origin: Option<&Source>) -> Result<Source, String> {
        // ~@ selects the host root even inside a nested or bundled document.
        let rooted = reference.strip_prefix("~@/");
        let (reference, current) = match rooted {
            Some(path) => (path, None),
            None => (reference, origin.or_else(|| self.chain.last())),
        };
        // Reject parent steps before joining or normalizing, even inside the root.
        if reference.split('/').any(|part| part == "..") || reference.contains(['\\', ':', '\0']) {
            return Err(format!("invalid source path: {reference}"));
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
                let read_file = |path: &Path| {
                    if self.chain.iter().any(|s| s.path() == path) {
                        return Err(format!("cyclic load: {}", path.display()));
                    }
                    let key = path.to_str().ok_or("invalid source path")?;
                    read(key).map_err(|e| format!("load {key}: {e}"))
                };
                // Only an explicit directory response selects MAIN. Errors stay errors.
                let text = match read_file(&path)? {
                    Some(text) => text,
                    None => {
                        path.push("MAIN.rbel.md");
                        read_file(&path)?.ok_or("expected a source file")?
                    }
                };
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
                    if path.is_dir() {
                        path = self.authorize(&path.join("MAIN.rbel.md"), &path)?;
                    }
                    if !path.is_file() {
                        return Err(format!("load expected a regular source file: {}", path.display()));
                    }
                    Source::File(path)
                }
            }
        };
        if self.chain.contains(&source) {
            return Err(format!("cyclic load: {}", source.path().display()));
        }
        Ok(source)
    }

    fn authorize(&self, path: &Path, directory: &Path) -> Result<PathBuf, String> {
        let path = path.canonicalize().map_err(|error| format!("load source {}: {error}", path.display()))?;
        if !path.starts_with(&self.root) || !path.starts_with(directory) {
            return Err(format!("load source read denied: {}", path.display()));
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_root_is_independent_of_the_loading_document() {
        let context = Document {
            root: PathBuf::new(),
            reader: Some(Rc::new(|key| Ok((key != "pkg").then(|| key.to_owned())))),
            chain: vec![Source::Hosted("nested/main.bel".into(), Rc::from(""))],
        };
        for (reference, key) in [("~@/pkg", "pkg/MAIN.rbel.md"), ("~@/one.bel", "one.bel"), ("./one.bel", "nested/one.bel")] {
            assert_eq!(context.resolve(reference, None).unwrap().read().unwrap(), key);
        }
        for reference in ["../one.bel", "sub/../one.bel", "~@/nested/../one.bel", r"..\one.bel", "~@/../one.bel", "~@//one.bel", "~@/", "~office/x", "cwp://x", "~@/nested/main.bel"] {
            assert!(context.resolve(reference, None).is_err());
        }
    }

    #[test]
    fn local_loads_stay_within_the_canonical_read_boundary() {
        let root = Path::new("areas/rbel").canonicalize().unwrap();
        let context = Document { root: root.clone(), reader: None, chain: vec![] };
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
