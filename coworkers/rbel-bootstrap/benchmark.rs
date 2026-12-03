use super::{document::{self, BlockKind}, document_repl, eval::{proper_list, Evaluator, Scope}};
use std::{collections::HashSet, hint::black_box, io::Write, path::Path, process::{Command, Stdio}, time::Instant};

pub(super) fn run(path: &str) -> Result<(), String> {
    let source = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let lines: Vec<_> = source.lines().collect();
    let mut evaluator = Evaluator::for_document(Path::new(path))?;
    evaluator.protect_bundled_compiler();
    document::run_source(&mut evaluator, Path::new(path), &source, |_, _| Ok(()))?;
    let mut ids = HashSet::new();
    document::scan_document(&mut evaluator, &source, |evaluator, kind, line, body| {
        let BlockKind::Example(name) = kind else { return Ok(None) };
        let id = name.ok_or_else(|| format!("{path}:{line}: benchmark needs an ID"))?;
        if !ids.insert(id.clone()) {
            return Err(format!("{path}:{line}: duplicate benchmark ID {id}"));
        }
        let elapsed = measure(evaluator, lines[line - 1], &body)
            .map_err(|error| format!("{path}:{line} [{id}]: {error}"))?;
        println!("{id} {elapsed:.9}");
        Ok(None)
    })?;
    if ids.is_empty() { return Err(format!("{path}: no benchmark examples")); }
    Ok(())
}

// Each sample reports seconds per operation.
fn measure(evaluator: &mut Evaluator, header: &str, body: &str) -> Result<f64, String> {
    let (examples, _) = document_repl::examples(body)?;
    let [example] = examples.as_slice() else { return Err("expected one expression per fence".into()) };
    let Some((expected, true)) = &example.expectation else { return Err("expected a => result".into()) };
    let directive = |name| header.split_whitespace().find_map(|word| word.strip_prefix(name));
    let timing = directive("timing=").unwrap_or("eval");
    let calls = directive("calls=").unwrap_or("1").parse::<u32>()
        .ok().filter(|count| *count > 0).ok_or("calls must be a positive integer")?;
    if matches!(timing, "repl-reader" | "repl-submit") {
        let repeats = directive("lines=").and_then(|value| value.parse::<usize>().ok())
            .filter(|count| *count > 0).ok_or("REPL benchmarks need a positive lines count")?;
        let line = document_repl::bel_text(example.form.clone())?;
        let source = format!("{line}\n").repeat(repeats);
        if timing == "repl-reader" {
            let (parsed, _) = document_repl::examples(&source)?;
            if parsed.len() != repeats {
                return Err("repl-reader expected one example per line".into());
            }
            document::check_value(evaluator, parsed[0].form.clone(), expected.clone(), true)?;
            let start = Instant::now();
            for _ in 0..calls {
                black_box(document_repl::examples(&source)?);
            }
            return Ok(start.elapsed().as_secs_f64() / f64::from(calls));
        }

        evaluator.load_repl()?;
        let source = super::eval::text_value(&format!("```rbel example\n{source}```\n"));
        let submit = |evaluator: &mut Evaluator| evaluator.runtime_call(
            "rbel/repl-submit", vec![super::Value::Nil, super::Value::Nil, source.clone()],
        );
        let result = proper_list(submit(evaluator)?)?;
        let [accepted, _, _, output] = result.as_slice() else { return Err("invalid REPL submission".into()); };
        document::check_value(evaluator, accepted.clone(), expected.clone(), true)?;
        let output = proper_list(output.clone())?;
        if output.len() != repeats || output.into_iter().any(|line| {
            document_repl::fragments(line).as_deref() != Ok("✓")
        }) {
            return Err("repl-submit expected every example to pass".into());
        }
        let start = Instant::now();
        for _ in 0..calls {
            black_box(submit(evaluator)?);
        }
        return Ok(start.elapsed().as_secs_f64() / f64::from(calls));
    }
    if matches!(timing, "cold" | "cold-text" | "stdin") {
        if calls != 1 { return Err(format!("{timing} requires one call per process")); }
        let input = if timing == "stdin" {
            let token = directive("input=").filter(|token| !token.is_empty())
                .ok_or("stdin benchmarks need an input token")?;
            Some(format!("{token}\n"))
        } else {
            None
        };
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let mut command = Command::new(executable);
        command.arg("--eval").arg(example.form_source);
        let start = Instant::now();
        let output = if let Some(input) = input {
            let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
                .spawn().map_err(|error| error.to_string())?;
            let written = child.stdin.as_mut().expect("spawned with piped stdin").write_all(input.as_bytes());
            let output = child.wait_with_output().map_err(|error| error.to_string())?;
            written.map_err(|error| error.to_string())?;
            output
        } else {
            command.output().map_err(|error| error.to_string())?
        };
        let elapsed = start.elapsed().as_secs_f64();
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        let text = std::str::from_utf8(&output.stdout).map_err(|error| error.to_string())?;
        if timing == "cold-text" {
            let expected = document_repl::bel_text(expected.clone())?;
            if text.strip_suffix('\n') != Some(expected.as_str()) {
                return Err(format!("expected stdout {expected:?} followed by LF, got {text:?}"));
            }
            return Ok(elapsed);
        }
        let actual = document_repl::read_one(evaluator, text)?;
        document::check_value(evaluator, actual, expected.clone(), true)?;
        return Ok(elapsed);
    }
    if timing == "format" {
        let value = evaluator.evaluate_bel(example.form.clone())?;
        let expected = document_repl::bel_text(expected.clone())?;
        let actual = evaluator.format_value(value.clone())?;
        if actual != expected {
            return Err(format!("expected formatted text {expected:?}, got {actual:?}"));
        }
        let start = Instant::now();
        for _ in 0..calls {
            black_box(evaluator.format_value(value.clone())?);
        }
        return Ok(start.elapsed().as_secs_f64() / f64::from(calls));
    }
    if timing == "read-one" {
        let source = document_repl::bel_text(example.form.clone())?;
        let actual = document_repl::read_one(evaluator, &source)?;
        document::check_value(evaluator, actual, expected.clone(), true)?;
        let start = Instant::now();
        for _ in 0..calls {
            black_box(document_repl::read_one(evaluator, &source)?);
        }
        return Ok(start.elapsed().as_secs_f64() / f64::from(calls));
    }
    if timing == "closure" {
        let mut form = proper_list(example.form.clone())?.into_iter();
        let function = form.next().ok_or("expected a closure call")?;
        let callable = evaluator.runtime_form(function)?;
        let args = form.map(|arg| evaluator.runtime_form(arg)).collect::<Result<Vec<_>, _>>()?;
        let scope = Scope::default();
        let actual = evaluator.call(callable.clone(), args.clone(), &scope, 0)?;
        document::check_value(evaluator, actual, expected.clone(), true)?;
        let start = Instant::now();
        for _ in 0..calls {
            black_box(evaluator.call(callable.clone(), args.clone(), &scope, 0)?);
        }
        return Ok(start.elapsed().as_secs_f64() / f64::from(calls));
    }
    if timing != "eval" {
        return Err(format!("unknown timing mode {timing}"));
    }
    document::check_expectation(evaluator, example.form.clone(), expected.clone(), true)?;
    let start = Instant::now();
    for _ in 0..calls {
        black_box(evaluator.evaluate_bel(example.form.clone())?);
    }
    Ok(start.elapsed().as_secs_f64() / f64::from(calls))
}
