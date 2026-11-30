use super::{document, eval::{Evaluator, Scope, fence_words, list, proper_list, symbol, text_value}, source::SCRATCH, Reader, Value};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const OPEN_EXAMPLE: &str = "```rbel example\n";

pub(super) fn run(mut evaluator: Evaluator) -> Result<(), String> {
    evaluator.load_repl()?;
    let _terminal = Terminal::enter()?;
    let result = interact(&mut evaluator, &mut io::stdin().lock(), &mut io::stdout().lock());
    result.map_err(|error| error.to_string())
}

struct Terminal(String);

impl Terminal {
    fn enter() -> Result<Self, String> {
        let saved = Command::new("stty").arg("-g").stdin(Stdio::inherit())
            .output().map_err(|error| error.to_string())?;
        if !saved.status.success() {
            return Err("could not read terminal settings".into());
        }
        let terminal = Self(String::from_utf8_lossy(&saved.stdout).trim().to_owned());
        let status = Command::new("stty")
            .args(["-icanon", "-echo", "-icrnl", "-ixon", "-isig", "min", "0", "time", "1"])
            .status().map_err(|error| error.to_string())?;
        if !status.success() {
            return Err("could not configure terminal input".into());
        }
        print!("\x1b[?2004h\x1b[>4;2m");
        Ok(terminal)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        print!("\x1b[?2004l\x1b[>4m");
        let _ = io::stdout().flush();
        let _ = Command::new("stty").arg(&self.0).status();
    }
}

pub(super) fn bel_text(value: Value) -> Result<String, String> {
    proper_list(value)?.into_iter().map(|value| match value {
        Value::Character(character) => Ok(character),
        _ => Err("expected REPL text".into()),
    }).collect()
}

pub(super) struct Example<'a> {
    source: &'a str,
    pub(super) form: Value,
    pub(super) expectation: Option<(Value, bool)>,
}

pub(super) fn examples(source: &str) -> Result<(Vec<Example<'_>>, &str), &'static str> {
    let mut reader = Reader::new(source);
    let mut start = 0;
    let mut examples = Vec::new();
    loop {
        reader.skip_trivia();
        if reader.input.peek().is_none() {
            return Ok((examples, &source[start..]));
        }
        let form = reader.read_form(0)?;
        let end = source.len() - reader.input.rest().len();
        // Use the same tokenizer to distinguish an expectation marker from a symbol in a form.
        let mut marker = Reader::new(reader.input.rest());
        marker.skip_trivia();
        let expectation = match marker.input.peek() {
            Some('=' | '~') => marker.read_form(0),
            _ => Ok(Value::Nil),
        };
        let expectation = match expectation {
            Ok(Value::Symbol(marker)) if matches!(marker.as_ref(), "=>" | "~=>") => {
                reader.read_form(0)?;
                Some((reader.read_form(0)?, marker.as_ref() == "=>"))
            }
            _ => None,
        };
        let end = if expectation.is_some() { source.len() - reader.input.rest().len() } else { end };
        examples.push(Example { source: &source[start..end], form, expectation });
        start = end;
    }
}

pub(super) fn fragments(value: Value) -> Result<String, String> {
    proper_list(value)?.into_iter().map(bel_text).collect()
}

fn read_section(kind: &str, source: &str) -> Result<Value, String> {
    if kind == "example" {
        let (parsed, trailing) = examples(source)?;
        let forms = parsed.into_iter().map(|example| {
            let expectation = match example.expectation {
                Some((value, equal)) => list([symbol(if equal { "equal" } else { "different" }), value]),
                None => Value::Nil,
            };
            list([text_value(example.source), example.form, expectation])
        }).collect::<Vec<_>>();
        return Ok(list([list(forms), text_value(trailing)]));
    }
    let mut forms = Vec::new();
    document::read_forms(source, None, |form| {
        forms.push(form);
        Ok(None)
    })?;
    Ok(list([list(forms), Value::Nil]))
}

fn diagnostic(error: &str) -> Value {
    text_value(error.strip_prefix("Bel evaluator: ").unwrap_or(error))
}

pub(super) fn host(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value, String> {
    let [Value::Symbol(operation), args @ ..] = args else {
        return Err("missing REPL host operation".into());
    };
    match (operation.as_ref(), args) {
        ("fold", [function, initial, values]) => {
            proper_list(values.clone())?.into_iter().try_fold(initial.clone(), |state, value| {
                evaluator.call(function.clone(), vec![state, value], &Scope::default(), 0)
            })
        }
        ("reverse", [values]) => Ok(list(proper_list(values.clone())?.into_iter().rev())),
        ("flatten", [parts]) => Ok(text_value(&fragments(parts.clone())?)),
        ("lines", [source]) => {
            let mut lines = Vec::new();
            let source = bel_text(source.clone())?;
            let mut plain = String::new();
            for line in source.split_inclusive('\n') {
                if line.trim_start().starts_with('`') {
                    if !plain.is_empty() {
                        lines.push(list([text_value(&plain), Value::Nil]));
                        plain.clear();
                    }
                    lines.push(list([text_value(line), fence_words(line)]));
                } else {
                    plain.push_str(line);
                }
            }
            if !plain.is_empty() { lines.push(list([text_value(&plain), Value::Nil])); }
            Ok(list(lines))
        }
        ("read", [Value::Symbol(kind), source]) => {
            let source = bel_text(source.clone())?;
            Ok(match read_section(kind, &source) {
                Ok(parsed) => list([symbol("ok"), parsed]),
                Err(error) => {
                    let status = match error.as_str() {
                        "unterminated list" | "unterminated string" | "unterminated string escape"
                        | "expected a Bel expression" | "expected a character after backslash" => "incomplete",
                        _ => "invalid",
                    };
                    list([symbol(status), text_value(&error)])
                }
            })
        }
        ("code", [form]) => {
            let result = evaluator.document_output(form.clone()).and_then(|show| {
                evaluator.evaluate_bel(form.clone()).map(|value| if show {
                    list([text_value(&value.to_string())])
                } else {
                    Value::Nil
                })
            });
            Ok(match result {
                Ok(display) => list([symbol("ok"), display]),
                Err(error) => list([symbol("error"), diagnostic(&error)]),
            })
        }
        ("example", [form, expectation]) => {
            let fields = proper_list(expectation.clone())?;
            if let [Value::Symbol(kind), expected] = fields.as_slice() {
                let result = document::check_expectation(evaluator, form.clone(), expected.clone(), kind.as_ref() == "equal");
                Ok(match result {
                    Ok(()) => list([symbol("checked"), Value::Nil]),
                    Err(error) => list([symbol("mismatch"), diagnostic(&error)]),
                })
            } else {
                Ok(match evaluator.evaluate_bel(form.clone()) {
                    Ok(value) => list([symbol("generated"), text_value(&value.to_string())]),
                    Err(error) => list([symbol("error"), diagnostic(&error)]),
                })
            }
        }
        ("bytes-text", [bytes]) => Ok(text_value(&String::from_utf8_lossy(&editing_bytes(bytes.clone())?))),
        ("command", [bytes]) => {
            let bytes = editing_bytes(bytes.clone())?;
            let text = String::from_utf8_lossy(&bytes);
            let text = text.trim();
            let (verb, path) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
            Ok(list([symbol(verb), text_value(path.trim())]))
        }
        ("continuation-byte", [Value::Character(byte)]) => Ok(if (*byte as u32 & 0xc0) == 0x80 { symbol("t") } else { Value::Nil }),
        ("same-text", [left, right]) => Ok(if bel_text(left.clone())? == bel_text(right.clone())? {
            symbol("t")
        } else {
            Value::Nil
        }),
        _ => Err(format!("invalid REPL host call: {operation}")),
    }
}

fn save(path: &std::path::Path, overwrite: bool, transcript: Value, closing: Value) -> Result<(), String> {
    let file = std::fs::OpenOptions::new().write(true)
        .create_new(!overwrite).truncate(overwrite)
        .open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut file = io::BufWriter::new(file);
    for piece in proper_list(transcript)?.into_iter().rev() {
        file.write_all(bel_text(piece)?.as_bytes()).map_err(|error| error.to_string())?;
    }
    let closing = bel_text(closing)?;
    if !closing.is_empty() { writeln!(file, "{closing}").map_err(|error| error.to_string())?; }
    file.flush().map_err(|error| error.to_string())
}

fn editing_bytes(reversed: Value) -> Result<Vec<u8>, String> {
    proper_list(reversed)?.into_iter().rev().map(|value| match value {
        Value::Character(character) => u8::try_from(character as u32).map_err(|_| "invalid REPL byte".into()),
        _ => Err("invalid REPL byte".into()),
    }).collect()
}

enum Key {
    Text(u8),
    Paste(Vec<u8>),
    Enter,
    Newline,
    Esc,
    Backspace,
    Exit,
    Ignore,
}

fn byte(input: &mut impl Read) -> io::Result<Option<u8>> {
    let mut byte = [0];
    Ok((input.read(&mut byte)? != 0).then_some(byte[0]))
}

fn key(input: &mut impl Read, queued: &mut Option<u8>) -> io::Result<Key> {
    let next = match queued.take() {
        Some(byte) => Some(byte),
        None => byte(input)?,
    };
    Ok(match next {
        Some(b'\r') => Key::Enter,
        Some(b'\n') => Key::Newline,
        Some(3 | 4) => Key::Exit,
        Some(8 | 127) => Key::Backspace,
        Some(27) => {
            let Some(first) = byte(input)? else { return Ok(Key::Esc) };
            if first != b'[' {
                *queued = Some(first);
                return Ok(Key::Esc);
            }
            let mut sequence = Vec::new();
            while let Some(next) = byte(input)? {
                sequence.push(next);
                if (0x40..=0x7e).contains(&next) || sequence.len() == 32 {
                    break;
                }
            }
            match sequence.as_slice() {
                b"13;2u" | b"27;2;13~" => Key::Newline,
                b"200~" => {
                    let mut paste = Vec::new();
                    loop {
                        if let Some(next) = byte(input)? {
                            paste.push(next);
                            if paste.ends_with(b"\x1b[201~") {
                                paste.truncate(paste.len() - 6);
                                break;
                            }
                        }
                    }
                    Key::Paste(paste)
                }
                _ => Key::Ignore,
            }
        }
        Some(byte) if byte >= b' ' || byte == b'\t' => Key::Text(byte),
        _ => Key::Ignore,
    })
}

fn visible(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).chars().map(|character| match character {
        '\n' | '\t' => character,
        character if character.is_control() => '�',
        character => character,
    }).collect()
}

fn draw(output: &mut impl Write, prompt: &str, pending: &[u8], previous: &mut usize) -> io::Result<()> {
    write!(output, "\r")?;
    if *previous != 0 {
        write!(output, "\x1b[{}A", *previous)?;
    }
    write!(output, "\x1b[J{prompt}{}", visible(pending))?;
    *previous = pending.iter().filter(|&&byte| byte == b'\n').count();
    output.flush()
}

fn runtime(evaluator: &mut Evaluator, name: &str, args: Vec<Value>) -> io::Result<Vec<Value>> {
    evaluator.runtime_call(name, args).and_then(proper_list).map_err(io::Error::other)
}

fn view(evaluator: &mut Evaluator, state: Value) -> io::Result<(String, Vec<u8>)> {
    let fields = runtime(evaluator, "repl-view", vec![state])?;
    let [prompt, editing] = fields.as_slice() else { return Err(io::Error::other("invalid REPL view")); };
    Ok((bel_text(prompt.clone()).map_err(io::Error::other)?, editing_bytes(editing.clone()).map_err(io::Error::other)?))
}

fn interact(evaluator: &mut Evaluator, input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let scratch = format!("{SCRATCH}{OPEN_EXAMPLE}");
    let mut state = evaluator.runtime_call("repl-init", vec![text_value(&scratch), fence_words(OPEN_EXAMPLE)])
        .map_err(io::Error::other)?;
    let mut previous = 0;
    let mut queued = None;
    write!(output, "{scratch}")?;
    let (mut prompt, mut editing) = view(evaluator, state.clone())?;
    draw(output, &prompt, &editing, &mut previous)?;
    loop {
        let (event, data) = match key(input, &mut queued)? {
            Key::Ignore => continue,
            Key::Text(byte) => ("text", Value::Character(char::from(byte))),
            Key::Paste(bytes) => {
                let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n").replace('\r', "\n");
                ("paste", list(text.bytes().map(|byte| Value::Character(char::from(byte))).collect::<Vec<_>>()))
            }
            Key::Newline => ("newline", Value::Nil),
            Key::Backspace => ("backspace", Value::Nil),
            Key::Esc => ("escape", Value::Nil),
            Key::Exit => ("exit", Value::Nil),
            Key::Enter => ("enter", Value::Nil),
        };
        let result = runtime(evaluator, "repl-event", vec![state, symbol(event), data])?;
        let [next, Value::Symbol(action), lines, echo] = result.as_slice() else {
            return Err(io::Error::other("invalid REPL event result"));
        };
        state = next.clone();
        let mut write_output = None;
        match action.as_ref() {
            "ignore" => continue,
            "exit" | "quit" => return writeln!(output),
            "newline" => {
                if !matches!(echo, Value::Nil) { draw(output, "", &editing, &mut previous)?; }
                writeln!(output)?;
                previous = 0;
            }
            "write" => {
                writeln!(output)?;
                previous = 0;
                let fields = proper_list(lines.clone()).map_err(io::Error::other)?;
                let [destination, overwrite, transcript, closing] = fields.as_slice() else {
                    return Err(io::Error::other("invalid REPL write request"));
                };
                let path = PathBuf::from(bel_text(destination.clone()).map_err(io::Error::other)?);
                let (status, message) = match save(&path, !matches!(overwrite, Value::Nil), transcript.clone(), closing.clone()) {
                    Ok(()) => ("ok", format!("Wrote {}", path.display())),
                    Err(error) => ("error", error),
                };
                let result = runtime(evaluator, "repl-write-result", vec![
                    state, destination.clone(), symbol(status), text_value(&message),
                ])?;
                let [next, line] = result.as_slice() else {
                    return Err(io::Error::other("invalid REPL write result"));
                };
                state = next.clone();
                write_output = Some(vec![line.clone()]);
            }
            "draw" => {}
            _ => return Err(io::Error::other("invalid REPL terminal action")),
        }
        let lines = match write_output {
            Some(lines) => lines,
            None => proper_list(lines.clone()).map_err(io::Error::other)?,
        };
        for line in lines {
            writeln!(output, "{}", visible(fragments(line).map_err(io::Error::other)?.as_bytes()))?;
        }
        (prompt, editing) = view(evaluator, state.clone())?;
        draw(output, &prompt, &editing, &mut previous)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submission_validates_before_evaluation_and_preserves_transcript() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let mut fence = Value::Nil;
        let mut transcript = Value::Nil;
        let mut submit = |source: &str, evaluator: &mut Evaluator| {
            let result = runtime(evaluator, "repl-submit", vec![fence.clone(), transcript.clone(), text_value(source)]).unwrap();
            fence = result[1].clone();
            transcript = result[2].clone();
            result
        };
        assert!(matches!(submit("````RBEL type=code name=demo\n(set probe 'ready)\n(probe", &mut evaluator)[0], Value::Nil));
        assert!(evaluator.evaluate_bel(symbol("probe")).is_err());

        let result = submit(concat!(
            "````RBEL type=code name=demo\n(set probe 'ready)\n(missing-function)\n",
            "````\n```rbel code pending\n(set probe 'wrong)\n```\n",
            "```rbel example=check\n; preserve this comment\nprobe\n",
        ), &mut evaluator);
        assert!(!matches!(result[0], Value::Nil));
        let saved: String = proper_list(result[2].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect();
        assert!(saved.contains("(set probe 'wrong)"));
        assert!(saved.ends_with("; preserve this comment\nprobe\n=> ready\n"));
        let display = proper_list(result[3].clone()).unwrap();
        assert!(fragments(display[0].clone()).unwrap().starts_with("err> "));
        assert_eq!(fragments(display[1].clone()).unwrap(), "=> ready");
    }
}
