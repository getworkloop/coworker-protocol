//! Compare UTF-8 outputs and stage replacements beside their destinations.
use super::super::super::document_repl::bel_text;
use super::{proper_list, Result, Value};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

fn exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => Ok(true),
        Ok(_) => Err(io::Error::other("expected a regular file")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub(super) fn matches(path: &Value, text: &Value) -> Result<Value> {
    let path = bel_text(path.clone())?;
    let text = bel_text(text.clone())?;
    let file = Path::new(&path);
    exists(file)
        .and_then(|found| {
            if found {
                fs::read(file).map(|bytes| bytes == text.as_bytes())
            } else {
                Ok(false)
            }
        })
        .map(Value::truth)
        .map_err(|e| format!("{path}: {e}"))
}

struct Stage {
    path: PathBuf,
    dir: PathBuf,
    original: bool,
    keep_backup: std::cell::Cell<bool>,
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.dir.join("new"));
        if self.keep_backup.get() {
            return;
        }
        let _ = fs::remove_file(self.dir.join("old"));
        let _ = fs::remove_dir(&self.dir);
    }
}

fn stage(path: &Path, content: &str) -> io::Result<Stage> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let original = exists(path)?;
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("invalid output path"))?;
    let dir = loop {
        let dir = parent.join(format!(
            ".rbel-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        match builder.create(&dir) {
            Ok(()) => break dir,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let staged = Stage {
        path: path.into(),
        dir,
        original,
        keep_backup: Default::default(),
    };
    fs::write(staged.dir.join("new"), content)?;
    if original {
        fs::hard_link(path, staged.dir.join("old"))?;
    }
    Ok(staged)
}

fn publish(stages: &[Stage]) -> Result<()> {
    for (index, stage) in stages.iter().enumerate() {
        if let Err(e) = fs::rename(stage.dir.join("new"), &stage.path) {
            let mut message = format!("{}: {e}", stage.path.display());
            for previous in stages[..index].iter().rev() {
                let result = if previous.original {
                    fs::rename(previous.dir.join("old"), &previous.path)
                } else {
                    fs::remove_file(&previous.path)
                };
                if let Err(error) = result {
                    message.push_str(&format!(
                        "; rollback failed for {}: {error}",
                        previous.path.display()
                    ));
                    if previous.original {
                        previous.keep_backup.set(true);
                        message.push_str(&format!(
                            " (backup at {})",
                            previous.dir.join("old").display()
                        ));
                    }
                }
            }
            return Err(message);
        }
    }
    Ok(())
}

pub(super) fn replace(files: &Value) -> Result<Value> {
    let mut stages = Vec::new();
    for file in proper_list(files.clone())? {
        let fields = proper_list(file)?;
        let [path, text] = fields.as_slice() else {
            return Err("expected (path text)".into());
        };
        let path = PathBuf::from(bel_text(path.clone())?);
        if stages.iter().any(|s: &Stage| s.path == path) {
            return Err("duplicate destination".into());
        }
        stages.push(
            stage(&path, &bel_text(text.clone())?)
                .map_err(|e| format!("{}: {e}", path.display()))?,
        );
    }
    publish(&stages)?;
    Ok(Value::Nil)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_second_rename_restores_first_output() {
        let root = std::env::temp_dir().join(format!("rbel-rollback-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let first = root.join("first");
        let second = root.join("second");
        fs::write(&second, "original").unwrap();
        for present in [false, true] {
            if present {
                fs::write(&first, "original").unwrap();
            }
            let outputs = [
                stage(&first, "new").unwrap(),
                stage(&second, "new").unwrap(),
            ];
            fs::remove_file(outputs[1].dir.join("new")).unwrap();
            assert!(publish(&outputs).unwrap_err().contains("second"));
            assert_eq!(first.exists(), present);
            if present {
                assert_eq!(fs::read_to_string(&first).unwrap(), "original");
            }
            assert_eq!(fs::read_to_string(&second).unwrap(), "original");
        }
        fs::remove_file(first).unwrap();
        fs::remove_file(second).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
