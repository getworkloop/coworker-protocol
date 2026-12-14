use std::borrow::Cow;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const BUNDLED: [(&str, &str); 15] = [
    ("rbel.rbel.md", include_str!("../../areas/rbel/rbel.rbel.md")),
    ("stdlib.rbel.md", include_str!("../../areas/rbel/stdlib.rbel.md")),
    ("stdlib/json/json.rbel.md", include_str!("../../areas/rbel/stdlib/json/json.rbel.md")),
    ("stdlib/json/schema.rbel.md", include_str!("../../areas/rbel/stdlib/json/schema.rbel.md")),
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
            Self::File(path) => path,
            Self::Bundled(name) => Path::new(name),
        }
    }

    pub(super) fn read(&self) -> Result<Cow<'static, str>, String> {
        match self {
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
    pub(super) chain: Vec<Source>,
}

impl Document {
    pub(super) fn stdin() -> Result<Self, String> {
        let root = std::env::current_dir().and_then(|path| path.canonicalize())
            .map_err(|error| format!("working directory: {error}"))?;
        Ok(Self { root, chain: vec![] })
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
        let relative = Path::new(reference);
        if reference.is_empty() || relative.is_absolute()
            || reference.contains("://") || reference.starts_with('~') {
            return Err(format!("load expects a relative document path: {reference}"));
        }
        let source = match origin.or_else(|| self.chain.last()) {
            Some(Source::Bundled(name)) => {
                let path = Path::new(name).with_file_name(relative);
                let (entry, _) = BUNDLED.iter().find(|(entry, _)| path == Path::new(entry))
                    .ok_or_else(|| format!("load: no bundled source {reference}"))?;
                Source::Bundled(entry)
            }
            current => {
                let directory = current.and_then(|source| source.path().parent()).unwrap_or(&self.root);
                let mut path = directory.join(relative);
                // A denied read or a broken local symlink must not fall through to the bundle.
                if reference == "rbel.rbel.md" &&
                    matches!(path.symlink_metadata(), Err(error) if error.kind() == ErrorKind::NotFound) {
                    Source::bundled(reference)?
                } else {
                    path = self.authorize(&path)?;
                    if path.is_dir() {
                        path = self.authorize(&path.join("MAIN.rbel.md"))?;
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

    fn authorize(&self, path: &Path) -> Result<PathBuf, String> {
        let path = path.canonicalize().map_err(|error| format!("load source {}: {error}", path.display()))?;
        if !path.starts_with(&self.root) {
            return Err(format!("load source read denied: {}", path.display()));
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_loads_stay_within_the_canonical_read_boundary() {
        let root = Path::new("areas/rbel").canonicalize().unwrap();
        let context = Document { root: root.clone(), chain: vec![] };
        for reference in ["../cwp/cwp.rbel.md", "missing/../base.bel", "/base.bel", "~@/x", "cwp://x"] {
            assert!(context.resolve(reference, None).is_err());
        }
        let source = context.resolve("rbel.rbel.md", None).unwrap();
        assert_eq!(source.path(), root.join("rbel.rbel.md"));
    }
}
