//! Host discovery, isolation and timing for standalone RBel examples.
use super::{document::{self, BlockKind}, eval::Evaluator, json::write_string};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, time::Instant};

struct Example {
    path: PathBuf,
    line: usize,
    description: String,
    body: String,
}

impl Example {
    fn location(&self) -> String {
        format!("{}:{}", self.path.display(), self.line)
    }

    fn check(&self, name: &str) -> Result<(), String> {
        let mut evaluator = Evaluator::for_document(&self.path)?;
        document::check_example_block(&mut evaluator, &self.body, self.line, Some(name))
    }
}

fn discover(dir: &Path) -> Result<BTreeMap<String, Example>, String> {
    let mut cases = BTreeMap::new();
    let mut scanner = Evaluator::for_stdin_document()?;
    let error = |e: std::io::Error| format!("{}: {e}", dir.display());
    for entry in fs::read_dir(dir).map_err(error)? {
        let path = entry.map_err(error)?.path();
        let file = path.file_name().unwrap().to_string_lossy();
        if !file.starts_with("test-") || !file.ends_with(".rbel.md") { continue; }
        let source = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let lines: Vec<_> = source.lines().collect();
        let mut count = 0;
        document::scan_document(&mut scanner, &source, |_, kind, line, body| {
            let BlockKind::Example(Some(name)) = kind else {
                return Err(format!("{line}: expected a named example in a test document"));
            };
            let mut prose = lines[..line - 1].iter().rev().map(|s| s.trim())
                .skip_while(|s| s.is_empty())
                .take_while(|s| !s.is_empty() && !s.starts_with("```"))
                .collect::<Vec<_>>();
            prose.reverse();
            let example = Example { path: path.clone(), line, body, description: prose.join(" ") };
            if let Some(previous) = cases.insert(name.clone(), example) {
                return Err(format!("{line}: duplicate example {name}, also at {}", previous.location()));
            }
            count += 1;
            Ok(None)
        }).map_err(|e| format!("{}:{e}", path.display()))?;
        if count == 0 { return Err(format!("{}: no named examples", path.display())); }
    }
    if cases.is_empty() { return Err(format!("{}: no test documents", dir.display())); }
    Ok(cases)
}

fn catalog(cases: &BTreeMap<String, Example>) -> String {
    let mut out = String::from("[");
    for (index, (name, case)) in cases.iter().enumerate() {
        if index != 0 { out.push(','); }
        out.push_str(&format!("{{\"line\":{}", case.line));
        for (key, value) in [
            ("name", name.as_str()), ("path", &case.path.to_string_lossy()),
            ("description", &case.description), ("example", &case.body),
        ] {
            out.push_str(&format!(",\"{key}\":"));
            write_string(value, &mut out);
        }
        out.push('}');
    }
    out.push(']');
    out
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    let (dir, rest) = match args {
        [flag, dir, rest @ ..] if flag == "--dir" => (dir.as_str(), rest),
        _ => ("areas/rbel", args),
    };
    let mut cases = discover(Path::new(dir))?;
    match rest {
        [] => {}
        [flag] if flag == "--list" => {
            for name in cases.keys() { println!("{name}"); }
            return Ok(());
        }
        [flag] if flag == "--catalog" => {
            println!("{}", catalog(&cases));
            return Ok(());
        }
        [name] if !name.starts_with("--") => {
            cases.retain(|key, _| key == name);
            if cases.is_empty() { return Err(format!("unknown test {name}")); }
        }
        _ => return Err("usage: rbel --test [--dir DIR] [NAME | --list | --catalog]".into()),
    }
    let mut failed = 0;
    for (name, case) in &cases {
        let start = Instant::now();
        let result = case.check(name);
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        let status = if result.is_ok() { "ok" } else { "FAILED" };
        println!("test {name} ... {status} ({elapsed:.2} ms)");
        if let Err(error) = result {
            failed += 1;
            eprintln!("{}: {name}: {error}", case.location());
        }
    }
    println!("{} passed, {failed} failed", cases.len() - failed);
    if failed == 0 { Ok(()) } else { Err("RBel tests failed".into()) }
}
