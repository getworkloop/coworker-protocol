//! Discover RBel examples, run isolated forms and batch native checks.
use super::{source::{Document, LocalBindings}, document::{self, BlockKind}, eval::Evaluator, json::write_string};
use std::{collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}, time::Instant};

struct Example {
    name: String,
    path: PathBuf,
    line: usize,
    description: String,
    body: String,
}

impl Example {
    fn location(&self) -> String {
        format!("{}:{}", self.path.display(), self.line)
    }

    fn check(&self, name: &str, local: &LocalBindings) -> Result<(), String> {
        let mut evaluator = Evaluator::for_document(&self.path)?;
        evaluator.document.bindings = local.clone();
        document::check_example_block(&mut evaluator, &self.body, self.line, Some(name))
    }
}

fn discover(dir: &Path, selected: Option<&str>) -> Result<BTreeMap<String, Example>, String> {
    let mut cases = BTreeMap::new();
    let mut scanner = Evaluator::for_stdin_document()?;
    let host = Document::stdin()?;
    let mut files = Vec::new();
    if let Some(reference) = selected {
        files.push(reference.to_owned());
    } else {
        let error = |e: std::io::Error| format!("{}: {e}", dir.display());
        let root = std::env::current_dir().and_then(|p| p.canonicalize()).map_err(error)?;
        let absolute = dir.canonicalize().map_err(error)?;
        let relative_dir = absolute.strip_prefix(root).map_err(|_| "test directory outside working directory")?;
        for entry in fs::read_dir(&absolute).map_err(error)? {
            let path = entry.map_err(error)?.path();
            let file = path.file_name().unwrap().to_string_lossy();
            if !file.starts_with("test-") || !file.ends_with(".rbel.md") { continue; }
            let relative = relative_dir.join(path.file_name().unwrap());
            files.push(format!("~@/{}", relative.display()));
        }
    }
    for reference in files {
        if reference.contains('#') { return Err(format!("invalid test path: {reference}")); }
        let document = host.resolve(&reference, None)?;
        let path = document.path().to_owned();
        let source = document.read()?;
        let lines: Vec<_> = source.lines().collect();
        let mut count = 0;
        document::scan_document(&mut scanner, &source, |_, kind, line, body| {
            let BlockKind::Example(Some(name)) = kind else {
                return Err(format!("{line}: expected a named example in a test document"));
            };
            if name.is_empty() || name.contains('#') {
                return Err(format!("{line}: expected a nonempty example name without the fragment delimiter #"));
            }
            let mut prose = lines[..line - 1].iter().rev().map(|s| s.trim())
                .skip_while(|s| s.is_empty())
                .take_while(|s| !s.is_empty() && !s.starts_with("```"))
                .collect::<Vec<_>>();
            prose.reverse();
            let example = Example { name: name.clone(), path: path.clone(), line, body, description: prose.join(" ") };
            if let Some(previous) = cases.insert(format!("{reference}#{name}"), example) {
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
            ("ref", name.as_str()), ("name", case.name.as_str()),
            ("path", name.split_once('#').unwrap().0),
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

const REGISTRY: &str = "~@/areas/rbel/test-native.rbel.md";

fn native_binary() -> Result<std::ffi::OsString, String> {
    std::env::var_os("RBEL_NATIVE_TESTS")
        .ok_or_else(|| "set RBEL_NATIVE_TESTS to the binary built with build.sh OUTPUT --test".into())
}

fn native_names() -> Result<BTreeSet<String>, String> {
    let output = std::process::Command::new(native_binary()?)
        .args(["--list", "--color", "never"]).output().map_err(|e| e.to_string())?;
    let text = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let names: BTreeSet<_> = text.lines()
        .filter_map(|line| line.strip_suffix(": test").map(str::to_owned)).collect();
    let count = text.lines().last().and_then(|s| s.split_whitespace().next())
        .and_then(|s| s.parse::<usize>().ok());
    if !output.status.success() || names.is_empty() || count != Some(names.len()) {
        return Err("incomplete native test list".into());
    }
    Ok(names)
}

fn registrations() -> Result<(), String> {
    let mut ids = BTreeSet::new();
    let mut doc = String::from("# Native runtime checks\n\nGenerated by `rbel test --register-native` from the Rust test binary.\n");
    for target in native_names()? {
        let label = target.rsplit("::").next().unwrap();
        if label.is_empty() || !target.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b':')) {
            return Err(format!("unsupported native name {target}"));
        }
        let id = format!("native-{}", label.replace('_', "-"));
        if !ids.insert(id.clone()) { return Err(format!("duplicate native example {id}")); }
        let mut description = label.replace('_', " ");
        description[..1].make_ascii_uppercase();
        doc.push_str(&format!("\n{description}.\n\n```rbel example={id}\n(rust/test \"{target}\")\n=> t\n```\n"));
    }
    print!("{doc}");
    Ok(())
}

fn bindings(cases: &BTreeMap<String, Example>) -> Result<BTreeMap<String, String>, String> {
    let mut names = BTreeMap::new();
    for (key, case) in cases {
        if key.split_once('#').unwrap().0 != REGISTRY { continue; }
        let name = case.body.trim().strip_prefix("(rust/test \"")
            .and_then(|s| s.strip_suffix("\")\n=> t"))
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b':'))
            .ok_or_else(|| format!("{key}: expected one Rust test and => t"))?;
        if names.insert(name.to_owned(), key.clone()).is_some() {
            return Err(format!("duplicate native test {name}"));
        }
    }
    Ok(names)
}

fn run_native(names: &BTreeMap<String, String>) -> Result<usize, String> {
    if names.is_empty() { return Ok(0); }
    let start = Instant::now();
    // In serial mode libtest prints the name before calling the test. Raw
    // stream writes then land between the name and its status.
    let mut command = std::process::Command::new(native_binary()?);
    let threads = std::env::var("RUST_TEST_THREADS").ok()
        .and_then(|s| s.parse::<usize>().ok())
        .or_else(|| std::thread::available_parallelism().ok().map(|n| n.get()));
    if threads.unwrap_or(1) == 1 { command.env("RUST_TEST_THREADS", "2"); }
    let output = command
        .args(["--exact", "--color", "never", "--format", "pretty"])
        .args(names.keys()).stderr(std::process::Stdio::inherit())
        .output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut results = BTreeMap::new();
    for line in text.lines() {
        // Some stream tests write raw bytes to stdout without a trailing newline.
        let Some((prefix, status)) = line.rsplit_once(" ... ") else { continue };
        let Some((_, name)) = prefix.rsplit_once("test ") else { continue };
        if let Some(key) = names.get(name) {
            if !matches!(status, "ok" | "FAILED") || results.insert(key, status).is_some() {
                return Err(format!("invalid native result for {name}"));
            }
        }
    }
    let failed = results.values().filter(|s| **s == "FAILED").count();
    if !output.status.success() || failed > 0 { eprintln!("{text}"); }
    if results.len() != names.len() || output.status.success() != (failed == 0)
        || !text.lines().any(|s| s.starts_with(&format!("test result: {}. {} passed; {failed} failed; 0 ignored;",
            if failed == 0 { "ok" } else { "FAILED" }, names.len() - failed))) {
        return Err("incomplete or inconsistent native results".into());
    }
    for (key, status) in results { println!("test {key} ... {status} (batch)"); }
    println!("batch time: {:.2} ms", start.elapsed().as_secs_f64() * 1000.0);
    Ok(failed)
}

pub(super) fn run(args: &[String], local: &LocalBindings) -> Result<(), String> {
    let (dir, rest) = match args {
        [flag, dir, rest @ ..] if flag == "--dir" => (dir.as_str(), rest),
        _ => ("areas/rbel", args),
    };
    if rest == ["--register-native"] { return registrations(); }
    let selected = match rest {
        [target] if target.starts_with("~@/") || target.contains('#') => {
            let (file, id) = target.split_once('#').ok_or("expected ~@/FILE#ID")?;
            if !file.starts_with("~@/") || id.is_empty() || id.contains('#') {
                return Err("expected rbel test ~@/FILE#ID".into());
            }
            Some(file)
        }
        _ => None,
    };
    let mut cases = discover(Path::new(dir), selected)?;
    let mut native = bindings(&cases)?;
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
        selectors => {
            let mut requested = BTreeSet::new();
            for name in selectors {
                let mut hits = cases.iter().filter(|(key, case)| *key == name || &case.name == name);
                let (key, _) = hits.next().ok_or_else(|| format!("unknown test {name}"))?;
                if hits.next().is_some() { return Err(format!("ambiguous test {name}, use ~@/FILE#ID")); }
                if !requested.insert(key.clone()) { return Err(format!("duplicate test {name}")); }
            }
            cases.retain(|key, _| requested.contains(key));
        }
    }
    if rest.is_empty() && (!native.is_empty()
        || (dir == "areas/rbel" && std::env::var_os("RBEL_NATIVE_TESTS").is_some())) {
        let actual = native_names()?;
        if !actual.iter().eq(native.keys()) {
            let registered = native.keys().cloned().collect();
            for name in actual.symmetric_difference(&registered) { eprintln!("unmatched test: {name}"); }
            return Err("native tests changed; regenerate test-native.rbel.md with test --register-native".into());
        }
    }
    native.retain(|_, key| cases.contains_key(key));
    let mut failed = run_native(&native)?;
    for (name, case) in &cases {
        if name.split_once('#').unwrap().0 == REGISTRY { continue; }
        let start = Instant::now();
        let result = case.check(&case.name, local);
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
