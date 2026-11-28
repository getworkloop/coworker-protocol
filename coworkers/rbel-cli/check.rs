use super::{eval::Evaluator, Reader, Value};
use std::{io::Write, time::Instant};

#[derive(Clone, Copy)]
enum BlockKind {
    Code,
    Example,
}

pub(super) fn check_document(
    source: &str,
    path: &str,
    mut output: impl Write,
) -> Result<bool, String> {
    let started = Instant::now();
    let mut evaluator = Evaluator::load().map_err(|error| format!(" {error}"))?;
    let mut passed = 0;
    let mut failed = 0;
    visit_blocks(source, |kind, line, body| {
        match kind {
            BlockKind::Code => load_code(&mut evaluator, body, &mut |_| {})
                .map_err(|error| format!("{line}: {error}"))?,
            BlockKind::Example => {
                let started = Instant::now();
                let result = check_example(&mut evaluator, body);
                let duration = started.elapsed().as_millis();
                let mark = if result.is_ok() { '✓' } else { '✗' };
                writeln!(output, "{mark} {path}:{line} ({duration} ms)")
                    .map_err(|error| format!(" {error}"))?;
                match result {
                    Ok(()) => passed += 1,
                    Err(diagnostic) => {
                        failed += 1;
                        for line in diagnostic.lines() {
                            writeln!(output, "  {line}").map_err(|error| format!(" {error}"))?;
                        }
                    }
                }
            }
        }
        Ok(())
    })?;

    if passed + failed == 0 {
        return Err(" no supported examples found".into());
    }
    writeln!(
        output,
        "\n{passed} passed, {failed} failed ({} ms total)",
        started.elapsed().as_millis()
    )
    .map_err(|error| format!(" {error}"))?;
    Ok(failed == 0)
}

pub(super) fn load_document_code(evaluator: &mut Evaluator, source: &str, mut report: impl FnMut(Value)) -> Result<(), String> {
    visit_blocks(source, |kind, line, body| match kind {
        BlockKind::Code => load_code(evaluator, body, &mut report).map_err(|error| format!("{line}: {error}")),
        BlockKind::Example => Ok(()),
    })
}

fn visit_blocks(
    source: &str,
    mut visit: impl FnMut(BlockKind, usize, &str) -> Result<(), String>,
) -> Result<(), String> {
    let mut lines = source.lines().enumerate();

    while let Some((offset, line)) = lines.next() {
        let line = line.trim();
        let fence = line.bytes().take_while(|byte| *byte == b'`').count();
        if fence < 3 {
            continue;
        }
        let kind = match line[fence..].split_whitespace().collect::<Vec<_>>().as_slice() {
            [language, "code"] if language.eq_ignore_ascii_case("rbel") => Some(BlockKind::Code),
            [language, "example"] if language.eq_ignore_ascii_case("rbel") => Some(BlockKind::Example),
            [language, tag] if language.eq_ignore_ascii_case("rbel")
                && (tag.starts_with("code=") || tag.starts_with("example=")) =>
            {
                return Err(format!("{}: named blocks are outside the bootstrap checker subset", offset + 1));
            }
            _ => None,
        };
        let mut body = String::new();
        let mut closed = false;
        for (_, line) in lines.by_ref() {
            let trimmed = line.trim();
            if trimmed.len() >= fence && trimmed.bytes().all(|byte| byte == b'`') {
                closed = true;
                break;
            }
            if kind.is_some() {
                body.push_str(line);
                body.push('\n');
            }
        }
        let Some(kind) = kind else { continue };
        if !closed {
            return Err(format!("{}: unclosed RBel block", offset + 1));
        }
        let line = offset + 1;
        visit(kind, line, &body)?;
    }
    Ok(())
}

fn load_code(evaluator: &mut Evaluator, source: &str, report: &mut impl FnMut(Value)) -> Result<(), String> {
    let mut reader = Reader::new(source);
    loop {
        reader.skip_trivia();
        if reader.input.peek().is_none() {
            return Ok(());
        }
        if let Some(value) = evaluator.load_document_form(reader.read_form(0)?)? {
            report(value);
        }
    }
}

fn check_example(evaluator: &mut Evaluator, source: &str) -> Result<(), String> {
    let mut reader = Reader::new(source);
    let expression = reader.read_form(0)?;
    let operator = reader.read_form(0)?;
    let super::Value::Symbol(operator) = operator else {
        return Err("expected => or ~=> after example expression".into());
    };
    let should_equal = match operator.as_ref() {
        "=>" => true,
        "~=>" => false,
        _ => return Err("expected => or ~=> after example expression".into()),
    };
    reader.skip_trivia();
    let expected = reader.read_form(0)?;
    reader.skip_trivia();
    if reader.input.peek().is_some() {
        return Err("unexpected content after expected value".into());
    }
    let actual = evaluator.evaluate_bel(expression)?;
    if evaluator.values_equal(actual.clone(), expected.clone())? == should_equal {
        return Ok(());
    }
    let expectation = if should_equal { "Expected" } else { "Expected a value different from" };
    Err(format!("{expectation} {expected}\nActual   {actual}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_edit_scope_uses_one_grant_for_both_cases() {
        let source = include_str!("../../projects/cwp-launch/examples/document-edit/trace.rbel.md");
        let mut output = Vec::new();
        assert!(check_document(source, "trace.rbel.md", &mut output).unwrap());
        let report = String::from_utf8(output).unwrap();
        assert_eq!(report.matches("✓").count(), 8);
        assert!(report.contains("8 passed, 0 failed"));
        let mismatch = source.replacen("\n=> t\n", "\n=> nil\n", 1);
        let mut output = Vec::new();
        assert!(!check_document(&mismatch, "trace.rbel.md", &mut output).unwrap());
        let report = String::from_utf8(output).unwrap();
        assert!(report.contains("  Expected nil\n  Actual   t"));
        assert!(report.find('✗').unwrap() < report.rfind('✓').unwrap());
        assert!(report.contains("7 passed, 1 failed"));
    }
}
