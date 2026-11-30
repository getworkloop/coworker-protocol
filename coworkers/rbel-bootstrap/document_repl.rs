use super::{document, eval::{Evaluator, Scope, fence_words, identical, list, proper_list, symbol, text_value}, source::Source, Reader, Value};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::rc::Rc;
use std::process::{Command, Stdio};

pub(super) fn run(startup: &str) -> Result<(), String> {
    let mut evaluator = Evaluator::for_stdin_document()?;
    evaluator.load_repl()?;
    let startup = Source::bundled(startup)?;
    let text = startup.read()?.into_owned();
    let state = evaluator.at_source(Some(Rc::new(startup)), |evaluator| {
        evaluator.runtime_call("repl-init", vec![text_value(&text)])
    })?;
    let _terminal = Terminal::enter()?;
    interact(&mut evaluator, state, &text, &mut io::stdin().lock(), &mut io::stdout().lock())
        .map_err(|error| error.to_string())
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

pub(super) struct Example {
    #[cfg(test)]
    source_start: usize,
    #[cfg(test)]
    source_end: usize,
    pub(super) form: Value,
    pub(super) expectation: Option<(Value, bool)>,
}

pub(super) fn examples(source: &str) -> Result<(Vec<Example>, &str), &'static str> {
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
        examples.push(Example {
            #[cfg(test)]
            source_start: start,
            #[cfg(test)]
            source_end: end,
            form,
            expectation,
        });
        start = end;
    }
}

pub(super) fn fragments(value: Value) -> Result<String, String> {
    proper_list(value)?.into_iter().map(bel_text).collect()
}

pub(super) fn reader_budget() -> Value {
    list((0..super::READER_NESTING_LIMIT).map(|_| Value::Nil))
}

pub(super) fn reader_result(evaluator: &mut Evaluator, cursor: Value, budget: &Value) -> Result<(String, Value, Value), String> {
    let result = evaluator.runtime_call("reader-form", vec![cursor, budget.clone()])?;
    match proper_list(result)?.as_slice() {
        [Value::Symbol(status), value, rest] => Ok((status.to_string(), value.clone(), rest.clone())),
        _ => Err("invalid interactive reader result".into()),
    }
}

fn consumed_text(mut start: Value, end: &Value) -> Result<Value, String> {
    let mut chars = Vec::new();
    while !identical(&start, end) {
        let Value::Pair(pair) = start else { return Err("reader cursor is outside its input".into()); };
        let (head, tail) = pair.borrow().clone();
        chars.push(head);
        start = tail;
    }
    Ok(list(chars))
}

pub(super) fn read_section(evaluator: &mut Evaluator, kind: &str, mut cursor: Value) -> Result<Value, String> {
    let budget = reader_budget();
    let mut forms = Vec::new();
    loop {
        let (status, form, mut rest) = reader_result(evaluator, cursor.clone(), &budget)?;
        match status.as_str() {
            "eof" => {
                let trailing = if kind == "example" { cursor } else { Value::Nil };
                return Ok(list([symbol("ok"), list([list(forms), trailing])]));
            }
            "ok" => {}
            "invalid" | "incomplete" => return Ok(list([symbol(&status), form])),
            _ => return Err("invalid interactive reader status".into()),
        }
        if kind == "example" {
            let mut expectation = Value::Nil;
            // Inspect only a word at the next form boundary, without rereading the next form.
            let next = evaluator.runtime_call("reader-skip", vec![rest.clone()])?;
            let may_be_marker = matches!(&next, Value::Pair(pair)
                if matches!(&pair.borrow().0, Value::Character('=' | '~')));
            if may_be_marker {
                let (_, marker, after) = reader_result(evaluator, next, &budget)?;
                if let Value::Symbol(marker) = marker {
                    if matches!(marker.as_ref(), "=>" | "~=>") {
                        let (status, value, end) = reader_result(evaluator, after, &budget)?;
                        match status.as_str() {
                            "ok" => {
                                expectation = list([symbol(if marker.as_ref() == "=>" { "equal" } else { "different" }), value]);
                                rest = end;
                            }
                            "eof" => return Ok(list([symbol("incomplete"), text_value("expected a Bel expression")])),
                            _ => return Ok(list([symbol(&status), value])),
                        }
                    }
                }
            }
            forms.push(list([consumed_text(cursor, &rest)?, form, expectation]));
        } else {
            forms.push(form);
        }
        cursor = rest;
    }
}

fn diagnostic(error: &str) -> Value {
    text_value(error.strip_prefix("Bel evaluator: ").unwrap_or(error))
}

fn render_result(evaluator: &mut Evaluator, value: Value) -> Result<Value, String> {
    Ok(text_value(&render_value(evaluator, value, 0)?))
}

fn render_string(evaluator: &mut Evaluator, value: &Value) -> Result<Option<String>, String> {
    let Value::Pair(pair) = value else { return Ok(None) };
    if !matches!(pair.borrow().0, Value::Character(_)) {
        return Ok(None);
    }
    match evaluator.runtime_call("prstring-text", vec![value.clone()])? {
        Value::Nil => Ok(None),
        rendered => bel_text(rendered).map(Some),
    }
}

fn render_value(evaluator: &mut Evaluator, value: Value, indent: usize) -> Result<String, String> {
    if let Some(string) = render_string(evaluator, &value)? {
        return Ok(string);
    }
    let Value::Pair(mut pair) = value else {
        return Ok(value.to_string());
    };

    let mut items = Vec::new();
    loop {
        let (head, tail) = pair.borrow().clone();
        items.push(render_value(evaluator, head, indent + 1)?);
        match tail {
            Value::Pair(next) => {
                if let Some(string) = render_string(evaluator, &Value::Pair(next.clone()))? {
                    items.push(format!(". {string}"));
                    break;
                }
                pair = next;
            }
            Value::Nil => break,
            other => {
                items.push(format!(". {other}"));
                break;
            }
        }
    }
    // Leave four columns for the REPL's result marker and a little margin.
    const RESULT_WIDTH: usize = 76;
    let width = indent + 1 + items.len() + items.iter().map(|item| item.chars().count()).sum::<usize>();
    let separator = if width > RESULT_WIDTH || items.iter().any(|item| item.contains('\n')) {
        format!("\n{}", " ".repeat(indent + 1))
    } else {
        " ".to_owned()
    };
    Ok(format!("({})", items.join(&separator)))
}

pub(super) fn host(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value, String> {
    let [Value::Symbol(operation), args @ ..] = args else {
        return Err("missing REPL host operation".into());
    };
    match (operation.as_ref(), args) {
        ("single-line-string", [value]) => {
            let mut cursor = value.clone();
            let mut visited = std::collections::HashSet::new();
            while let Value::Pair(pair) = cursor {
                if !visited.insert(Rc::as_ptr(&pair)) { return Ok(Value::Nil); }
                let (head, tail) = pair.borrow().clone();
                if !matches!(head, Value::Character(c) if !c.is_control() && !matches!(c, '\u{2028}' | '\u{2029}')) {
                    return Ok(Value::Nil);
                }
                cursor = tail;
            }
            Ok(if matches!(cursor, Value::Nil) { value.clone() } else { Value::Nil })
        }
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
        ("read", [Value::Symbol(kind), source]) => read_section(evaluator, kind, source.clone()),
        ("located", [value]) => {
            let (Value::Pair(pair), Some(source)) = (value, evaluator.source()) else {
                return Ok(value.clone());
            };
            let (car, cdr) = pair.borrow().clone();
            let Value::Pair(mut located) = Value::list([car].into_iter(), cdr) else { unreachable!() };
            Rc::get_mut(&mut located).expect("fresh reader pair").source = Some(source);
            Ok(Value::Pair(located))
        }
        ("iterate", [step, initial]) => {
            let mut state = initial.clone();
            loop {
                let result = evaluator.call(step.clone(), vec![state], &Scope::default(), 0)?;
                match proper_list(result)?.as_slice() {
                    [Value::Symbol(tag), value] if tag.as_ref() == "done" => return Ok(value.clone()),
                    [Value::Symbol(tag), value] if tag.as_ref() == "more" => state = value.clone(),
                    _ => return Err("invalid REPL iteration step".into()),
                }
            }
        }
        ("break", [character]) => Ok(match character {
            Value::Nil => symbol("t"),
            Value::Character(character) if Reader::is_break(*character) => symbol("t"),
            _ => Value::Nil,
        }),
        ("span", [Value::Symbol(kind), source]) => {
            let mut rest = source.clone();
            let mut prefix = Vec::new();
            while let Value::Pair(pair) = rest {
                let (head, tail) = pair.borrow().clone();
                let Value::Character(c) = head else { return Err("reader input must be text".into()); };
                let take = match kind.as_ref() {
                    "space" => c.is_whitespace(),
                    "comment" => c != '\n',
                    "word" => !Reader::is_break(c),
                    _ => return Err("unknown reader span kind".into()),
                };
                if !take {
                    rest = Value::Pair(pair);
                    break;
                }
                if kind.as_ref() == "word" { prefix.push(head); }
                rest = tail;
            }
            Ok(list([list(prefix), rest]))
        }
        ("symbol", [word]) => {
            let word = bel_text(word.clone())?;
            Ok(if word == "nil" { Value::Nil } else { symbol(&word) })
        }
        ("named-character", [word]) => {
            let word = bel_text(word.clone())?;
            Ok(super::NAMED_CHARACTERS.iter().find(|(name, _)| *name == word)
                .map_or(Value::Nil, |(_, character)| Value::Character(*character)))
        }
        ("reverse-onto", [items, tail]) => Ok(Value::list(proper_list(items.clone())?.into_iter().rev(), tail.clone())),
        ("evaluate", [Value::Symbol(kind), form]) => {
            let kind = match kind.as_ref() {
                "code" => "code",
                "example" => "example",
                _ => return Err("invalid RBel block kind".into()),
            };
            Ok(match evaluator.evaluate_in_block(kind, form.clone()) {
                Ok(value) => list([symbol("ok"), value]),
                Err(error) => list([symbol("error"), diagnostic(&error)]),
            })
        }
        ("equal", [actual, expected]) => Ok(if evaluator.values_equal(actual.clone(), expected.clone())? {
            symbol("t")
        } else {
            Value::Nil
        }),
        ("expectation-error", [actual, expectation]) => {
            let fields = proper_list(expectation.clone())?;
            let [Value::Symbol(kind), expected] = fields.as_slice() else {
                return Err("invalid RBel expectation".into());
            };
            Ok(text_value(&document::expectation_error(actual, expected, kind.as_ref() == "equal")))
        }
        ("render", [value]) => render_result(evaluator, value.clone()),
        ("loaded-output", []) => {
            let values = std::mem::take(&mut evaluator.loaded_output);
            values.into_iter().map(|value| render_result(evaluator, value).map(|text| list([text])))
                .collect::<Result<Vec<_>, _>>().map(list)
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
                b"100;5u" | b"27;5;100~" => Key::Exit,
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

fn interact(evaluator: &mut Evaluator, mut state: Value, startup: &str,
            input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let mut previous = 0;
    let mut queued = None;
    write!(output, "{startup}")?;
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
            "clear" => {
                write!(output, "\x1b[2J\x1b[H")?;
                previous = 0;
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
    fn ctrl_d_exits_in_raw_and_extended_terminal_modes() {
        for sequence in [b"\x04".as_slice(), b"\x1b[100;5u", b"\x1b[27;5;100~"] {
            assert!(matches!(key(&mut &sequence[..], &mut None).unwrap(), Key::Exit));
        }
    }

    #[test]
    fn quoted_string_output_round_trips_as_a_saved_example() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let literal = r#""café \"hi\" \\ path""#;
        let source = format!("```rbel example\n{literal}\n```\n");
        let result = runtime(&mut evaluator, "repl-submit", vec![Value::Nil, Value::Nil, text_value(&source)]).unwrap();
        let saved = proper_list(result[2].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect::<String>();
        assert_eq!(saved, format!("```rbel example\n{literal}\n=> {literal}\n```\n"));
        document::check_examples(&mut evaluator, &saved).unwrap();
    }

    #[test]
    fn nested_string_output_round_trips_as_a_saved_example() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let value = r#"((body . "café \"hi\" \\ path") ("reply" . done) (message "nested"))"#;
        let source = format!("```rbel example\n'{value}\n```\n");
        let result = runtime(&mut evaluator, "repl-submit", vec![Value::Nil, Value::Nil, text_value(&source)]).unwrap();
        let saved = proper_list(result[2].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect::<String>();
        assert_eq!(saved, format!("```rbel example\n'{value}\n=> {value}\n```\n"));
        document::check_examples(&mut evaluator, &saved).unwrap();
    }

    #[test]
    fn long_results_indent_records_and_round_trip() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let source = concat!(
            "```rbel example\n",
            "'((message attempt \"I push the door open.\") ",
            "(message narration \"The door sticks for a moment, then swings open.\"))\n",
            "```\n",
        );
        let result = runtime(&mut evaluator, "repl-submit", vec![Value::Nil, Value::Nil, text_value(source)]).unwrap();
        let saved = proper_list(result[2].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect::<String>();
        assert!(saved.contains(concat!(
            "=> ((message attempt \"I push the door open.\")\n",
            " (message narration \"The door sticks for a moment, then swings open.\"))",
        )), "{saved}");
        document::check_examples(&mut evaluator, &saved).unwrap();
    }

    #[test]
    fn interactive_reader_matches_bootstrap_forms_and_example_spans() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let source = concat!(
            " ; leading trivia\n'(a . b) => (a . b)\n",
            "[id _ nil] ~=> nil\n",
            r#""café \"hi\"" \sp \; \é nil `(word ,item) .name"#,
            "\n; trailing trivia\n",
        );
        let (expected, trailing) = examples(source).unwrap();
        let result = proper_list(read_section(&mut evaluator, "example", text_value(source)).unwrap()).unwrap();
        assert_eq!(result[0].to_string(), "ok");
        let section = proper_list(result[1].clone()).unwrap();
        assert_eq!(bel_text(section[1].clone()).unwrap(), trailing);
        let forms = proper_list(section[0].clone()).unwrap();
        assert_eq!(forms.len(), expected.len());
        for (actual, expected) in forms.into_iter().zip(expected) {
            let fields = proper_list(actual).unwrap();
            assert_eq!(bel_text(fields[0].clone()).unwrap(), source[expected.source_start..expected.source_end]);
            assert!(evaluator.values_equal(fields[1].clone(), expected.form).unwrap());
            match expected.expectation {
                Some((value, equal)) => {
                    let marker = proper_list(fields[2].clone()).unwrap();
                    assert_eq!(marker[0].to_string(), if equal { "equal" } else { "different" });
                    assert!(evaluator.values_equal(marker[1].clone(), value).unwrap());
                }
                None => assert!(matches!(fields[2], Value::Nil)),
            }
        }

        let deep = format!("{}nil{}", "(".repeat(128), ")".repeat(128));
        for (source, status) in [
            ("(incomplete", "incomplete"),
            (r#"""#, "incomplete"),
            ("'", "incomplete"),
            ("(a . b c)", "invalid"),
            ("\\unknown", "invalid"),
            ("#", "invalid"),
            (deep.as_str(), "invalid"),
        ] {
            let expected = Reader::new(source).read_one().err().unwrap();
            let result = proper_list(read_section(&mut evaluator, "code", text_value(source)).unwrap()).unwrap();
            assert_eq!(result[0].to_string(), status, "{source}");
            assert_eq!(bel_text(result[1].clone()).unwrap(), expected, "{source}");
        }
    }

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
