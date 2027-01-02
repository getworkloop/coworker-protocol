// Vendored Unicode tables keep the standalone rustc build self-contained.
#[allow(unused_attributes, invalid_doc_attributes, mismatched_lifetime_syntaxes, unused_imports, dead_code)]
#[path = "vendor/unicode-segmentation/src/lib.rs"]
mod unicode_segmentation;
#[allow(unused_attributes, invalid_doc_attributes, unused_imports, dead_code)]
#[path = "vendor/unicode-width/src/lib.rs"]
mod unicode_width;
use self::unicode_segmentation::UnicodeSegmentation;
use self::unicode_width::UnicodeWidthStr;

use super::{eval::{Evaluator, list, proper_list, symbol, text_value}, source::{Source, SourceSite}, Reader, Value};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::rc::Rc;
use std::process::{Command, Stdio};

pub(super) fn prepare(mut evaluator: Evaluator, startup: Source, text: &str) -> Result<(Evaluator, Value), String> {
    evaluator.load_repl()?;
    let state = evaluator.in_document(startup, |evaluator| {
        evaluator.runtime_call("rbel/repl-init", vec![text_value(text)])
    })?;
    Ok((evaluator, state))
}

pub(super) fn run(startup: &str) -> Result<(), String> {
    let (evaluator, state, text) = start(startup)?;
    run_prepared(evaluator, state, &text)
}

pub(super) fn start(startup: &str) -> Result<(Evaluator, Value, String), String> {
    let startup = Source::bundled(startup)?;
    let text = startup.read()?;
    #[cfg(not(rbel_startup_images))]
    let (evaluator, state) = prepare(Evaluator::for_stdin_document()?, startup, &text)?;
    #[cfg(rbel_startup_images)]
    let (evaluator, state) = match startup {
        Source::Bundled("repl-start.rbel.md") => {
            Evaluator::restore_embedded(super::source::Document::stdin()?, super::eval::EmbeddedImage::Repl)?
        }
        _ => prepare(Evaluator::for_stdin_document()?, startup, &text)?,
    };
    Ok((evaluator, state, text.to_string()))
}

pub(super) fn run_prepared(mut evaluator: Evaluator, state: Value, text: &str) -> Result<(), String> {
    let _terminal = Terminal::enter()?;
    evaluator.streams.repl_live = true;
    interact(&mut evaluator, state, text, &mut io::stdin().lock(), &mut io::stdout().lock())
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

// Rust also escapes combining marks. Accept marks that extend a base
// character, excluding join controls and invisible tag characters.
pub(super) fn printable(ch: char) -> bool {
    if ch.escape_debug().count() == 1 || matches!(ch, '\'' | '"' | '\\') {
        return true;
    }
    !matches!(ch, '\u{200c}' | '\u{200d}' | '\u{e0020}'..='\u{e007f}')
        && format!("a{ch}").graphemes(true).count() == 1
}

pub(super) fn bel_text(value: Value) -> Result<String, String> {
    if let Some(text) = value.unforced_text() {
        return Ok(text.to_string());
    }
    proper_list(value)?.into_iter().map(|value| match value {
        Value::Character(character) => Ok(character),
        Value::Surrogate(_) => Err("text contains an unpaired surrogate that cannot be encoded as UTF-8".into()),
        _ => Err("expected REPL text".into()),
    }).collect()
}

pub(super) struct Example<'a> {
    pub(super) form_source: &'a str,
    #[cfg(test)]
    source_start: usize,
    #[cfg(test)]
    source_end: usize,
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
        let form_source = &source[start..end];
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
            form_source,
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
    let result = evaluator.runtime_call("rbel/reader-form", vec![cursor, budget.clone()])?;
    match proper_list(result)?.as_slice() {
        [Value::Symbol(status), value, rest] => Ok((status.to_string(), value.clone(), rest.clone())),
        _ => Err("invalid interactive reader result".into()),
    }
}

pub(super) fn read_section(evaluator: &mut Evaluator, kind: &str, cursor: Value) -> Result<Value, String> {
    evaluator.runtime_call("rbel/repl-read", vec![symbol(kind), cursor])
}

pub(super) fn read_one(evaluator: &mut Evaluator, source: &str) -> Result<Value, String> {
    // A complete plain form can use the bootstrap cursor while the certified
    // Bel reader still owns word syntax that needs numeric or other expansion.
    if source.len() <= 16_384 && evaluator.canonical_plain_reader() {
        let mut reader = super::Reader::new(source);
        if let Ok(form) = reader.read_plain(|word| {
            // Component boundaries depend on the enclosing reader frame.
            if word.starts_with('<') && word.len() > 1 {
                return Err("possible component needs the Bel reader");
            }
            let text = text_value(word);
            let digits = word.strip_prefix(['+', '-']).unwrap_or(word);
            if !digits.is_empty() && digits.len() <= 4 && digits.bytes().all(|byte| byte.is_ascii_digit()) {
                // Whole decimal spellings reach this same constructor through
                // the Bel word reader, including its shared literal cells.
                if let Ok(value) = evaluator.runtime_call("rbel/word-number", vec![text.clone()]) {
                    if !matches!(value, Value::Nil) {
                        return Ok(value);
                    }
                }
            }
            evaluator.runtime_call("rbel/reader-word-value", vec![text])
                .map_err(|_| "word needs the Bel reader")
        }) {
            return Ok(form);
        }
    }
    read_one_reference(evaluator, source)
}

fn read_one_reference(evaluator: &mut Evaluator, source: &str) -> Result<Value, String> {
    let (status, value, rest) = reader_result(evaluator, text_value(source), &reader_budget())?;
    match status.as_str() {
        "ok" => {
            let rest = evaluator.runtime_call("rbel/reader-skip", vec![rest])?;
            if !matches!(rest, Value::Nil) {
                return Err("expected exactly one Bel expression".into());
            }
            Ok(value)
        }
        "eof" => Err("expected a Bel expression".into()),
        "invalid" | "incomplete" => Err(bel_text(value)?),
        _ => Err("invalid Bel reader status".into()),
    }
}

fn diagnostic(error: &str) -> Value {
    text_value(error.strip_prefix("Bel evaluator: ").unwrap_or(error))
}

pub(super) fn read_symbol(word: &str) -> Value {
    if word == "nil" { Value::Nil } else { symbol(word) }
}

pub(super) fn space(value: &Value) -> bool {
    matches!(value, Value::Character(c) if c.is_whitespace())
}

pub(super) fn host(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value, String> {
    let [Value::Symbol(operation), args @ ..] = args else {
        return Err("missing REPL host operation".into());
    };
    match (operation.as_ref(), args) {
        ("bel-source?", []) => Ok(Value::truth(evaluator.bel_source)),
        ("reader-budget", []) => Ok(reader_budget()),
        ("printer-tree-budget", []) => Ok(list(std::iter::repeat_n(Value::Nil, 1_024))),
        ("stable-printer-spelling", []) => Ok(if evaluator.stable_printer_spelling() { symbol("t") } else { Value::Nil }),
        ("stable-printer-spelling", [Value::Symbol(mode)]) if mode.as_ref() == "embedded" =>
            Ok(Value::truth(evaluator.stable_embedded_printer_spelling())),
        ("space", [value]) => Ok(if space(value) {
            symbol("t")
        } else {
            Value::Nil
        }),
        ("printable-head", [value]) => Ok(if matches!(value, Value::Pair(pair)
            if matches!(pair.borrow().0, Value::Character(c)
                if !c.is_control() && !matches!(c, '\u{2028}' | '\u{2029}')))
        {
            symbol("t")
        } else {
            Value::Nil
        }),
        ("located", [value, cursor]) => {
            if let Value::Pair(pair) = value {
                pair.source.get_or_init(|| cursor.source_site().cloned()
                    .unwrap_or_else(|| Rc::new(SourceSite { file: None, line: None })));
            }
            Ok(value.clone())
        }
        ("symbol", [word]) => bel_text(word.clone()).map(|word| read_symbol(&word)),
        ("binding-name", [name]) => {
            let result = bel_text(name.clone()).and_then(|name|
                super::document::binding_symbol(evaluator, &name));
            Ok(match result {
                Ok(value) => list([symbol("ok"), value]),
                Err(error) => list([symbol("error"), diagnostic(&error)]),
            })
        }
        ("string-block", [name, body]) => {
            let result = bel_text(body.clone())
                .and_then(|text| super::document::interpolate_string(evaluator, &text))
                .and_then(|value| {
                    if matches!(name, Value::Nil) { return Ok(()); }
                    super::document::bind_value(evaluator, &bel_text(name.clone())?, value,
                        SourceSite { file: None, line: None })
                });
            Ok(match result {
                Ok(()) => list([symbol("ok"), Value::Nil]),
                Err(error) => list([symbol("error"), diagnostic(&error)]),
            })
        }
        ("bind-block", [name, value]) => {
            let result = bel_text(name.clone()).and_then(|name|
                super::document::bind_value(evaluator, &name, value.clone(),
                    SourceSite { file: None, line: None }));
            Ok(match result {
                Ok(()) => list([symbol("ok"), Value::Nil]),
                Err(error) => list([symbol("error"), diagnostic(&error)]),
            })
        }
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
        ("output-start", []) => {
            evaluator.streams.repl_active = true;
            Ok(Value::Nil)
        }
        ("output-stop", []) => {
            let result = evaluator.repl_output(true);
            evaluator.streams.repl_active = false;
            result?;
            Ok(Value::Nil)
        }
        ("progress", [text]) => {
            let text = bel_text(text.clone())?;
            evaluator.repl_set_progress(if text.is_empty() { None } else { Some(&text) })?;
            Ok(Value::Nil)
        }
        ("output-display", [text]) => { evaluator.repl_terminal_write(text.clone())?; Ok(Value::Nil) }
        ("output-live", []) => Ok(if evaluator.streams.repl_live { symbol("t") } else { Value::Nil }),
        ("pair", [value]) => Ok(if matches!(value, Value::Pair(_)) { symbol("t") } else { Value::Nil }),
        ("loaded-output", []) => Ok(list(std::mem::take(&mut evaluator.loaded_output))),
        ("bytes-text", [bytes]) => Ok(text_value(&String::from_utf8_lossy(&editing_bytes(bytes.clone())?))),
        ("backspace-grapheme", [bytes]) => {
            let bytes = editing_bytes(bytes.clone())?;
            let end = match std::str::from_utf8(&bytes) {
                Ok(text) => text.grapheme_indices(true).last().map_or(0, |(index, _)| index),
                Err(_) => {
                    // Preserve the previous byte-oriented behavior for incomplete UTF-8.
                    let mut end = bytes.len();
                    while end > 0 && bytes[end - 1] & 0xc0 == 0x80 { end -= 1; }
                    end.saturating_sub(1)
                }
            };
            Ok(list(bytes[..end].iter().rev().map(|byte| Value::Character(char::from(*byte)))))
        }
        ("continuation-byte", [Value::Character(byte)]) => Ok(if (*byte as u32 & 0xc0) == 0x80 { symbol("t") } else { Value::Nil }),
        _ => Err(format!("invalid REPL host call: {operation}")),
    }
}

fn save(path: &std::path::Path, overwrite: bool, transcript: Value, closing: Value) -> Result<(), String> {
    // Validate text before opening the file so an unencodable character cannot
    // truncate an existing document or leave a partially written transcript.
    let pieces = proper_list(transcript)?.into_iter().rev().map(bel_text).collect::<Result<Vec<_>, _>>()?;
    let closing = bel_text(closing)?;
    let file = std::fs::OpenOptions::new().write(true)
        .create_new(!overwrite).truncate(overwrite)
        .open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut file = io::BufWriter::new(file);
    for piece in pieces {
        file.write_all(piece.as_bytes()).map_err(|error| error.to_string())?;
    }
    if !closing.is_empty() { writeln!(file, "{closing}").map_err(|error| error.to_string())?; }
    file.flush().map_err(|error| error.to_string())
}

pub(super) fn editing_bytes(reversed: Value) -> Result<Vec<u8>, String> {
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

pub(super) fn visible(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).chars().map(|character| match character {
        '\n' | '\t' => character,
        character if character.is_control() => '�',
        character => character,
    }).collect()
}

// Ask the terminal for its current width on every redraw so a resize is reflected
// in the next edit. Non-terminal callers (including tests) use 80 columns.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn terminal_size() -> (usize, usize) {
    #[repr(C)]
    struct WinSize { rows: u16, columns: u16, xpixel: u16, ypixel: u16 }
    unsafe extern "C" { fn ioctl(fd: i32, request: usize, ...) -> i32; }
    #[cfg(target_os = "macos")]
    const TIOCGWINSZ: usize = 0x40087468;
    #[cfg(target_os = "linux")]
    const TIOCGWINSZ: usize = 0x5413;
    let mut size = WinSize { rows: 0, columns: 0, xpixel: 0, ypixel: 0 };
    if unsafe { ioctl(1, TIOCGWINSZ, &mut size) } == 0 && size.columns > 0 {
        (size.columns as usize, (size.rows as usize).max(1))
    } else { (80, 24) }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn terminal_size() -> (usize, usize) { (80, 24) }

// Render explicit physical rows. Keeping the editable view shorter than the
// viewport lets us clear it even after very large pastes. The buffer remains
// untouched; only this view is clipped.
fn display_lines(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut lines = vec![String::new()];
    let mut column = 0;
    for grapheme in text.graphemes(true) {
        if grapheme == "\n" || grapheme == "\r\n" {
            lines.push(String::new());
            column = 0;
            continue;
        }
        if grapheme == "\t" {
            // Expand tabs so the layout does not depend on terminal tab stops.
            let spaces = (8 - column % 8).min(columns.saturating_sub(column));
            lines.last_mut().unwrap().push_str(&" ".repeat(spaces));
            column += spaces;
            continue;
        }
        let width = UnicodeWidthStr::width(grapheme);
        if width > 0 && column + width > columns && column > 0 {
            lines.push(String::new());
            column = 0;
        }
        lines.last_mut().unwrap().push_str(grapheme);
        column += width;
    }
    lines
}

fn display_rows(text: &str, columns: usize) -> usize {
    display_lines(text, columns).len() - 1
}

fn draw(output: &mut impl Write, prompt: &str, pending: &[u8], previous: &mut String) -> io::Result<()> {
    let (columns, height) = terminal_size();
    let columns = columns.max(1);
    let rows = display_rows(previous, columns).min(height.saturating_sub(1));
    write!(output, "\r")?;
    if rows != 0 { write!(output, "\x1b[{}A", rows)?; }
    // Erase individual lines: clearing to the end of the screen from the
    // top row makes tmux preserve the old screen in scrollback on each edit.
    for row in 0..=rows {
        write!(output, "\x1b[2K")?;
        if row < rows { write!(output, "\x1b[1B")?; }
    }
    if rows != 0 { write!(output, "\x1b[{}A", rows)?; }
    let lines = viewport_lines(&format!("{prompt}{}", visible(pending)), columns, height);
    *previous = lines.join("\n");
    write!(output, "{}", lines.join("\r\n"))?;
    output.flush()
}

fn viewport_lines(text: &str, columns: usize, height: usize) -> Vec<String> {
    let mut lines = display_lines(text, columns);
    let limit = height.saturating_sub(1).max(1);
    if lines.len() > limit {
        if limit > 1 {
            lines = lines.split_off(lines.len() - limit + 1);
            lines.insert(0, "…".into());
        } else {
            lines = lines.split_off(lines.len() - 1);
        }
    }
    lines
}

fn runtime(evaluator: &mut Evaluator, name: &str, args: Vec<Value>) -> io::Result<Vec<Value>> {
    evaluator.runtime_call(name, args).and_then(proper_list).map_err(io::Error::other)
}

fn view(evaluator: &mut Evaluator, state: Value) -> io::Result<(String, Vec<u8>)> {
    let fields = runtime(evaluator, "rbel/repl-view", vec![state])?;
    let [prompt, editing] = fields.as_slice() else { return Err(io::Error::other("invalid REPL view")); };
    Ok((bel_text(prompt.clone()).map_err(io::Error::other)?, editing_bytes(editing.clone()).map_err(io::Error::other)?))
}

fn interact(evaluator: &mut Evaluator, mut state: Value, startup: &str,
            input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let mut previous = String::new();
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
        let displayed_input = event == "enter" && prompt != "rbel command> ";
        if displayed_input {
            draw(output, "", &[], &mut previous)?;
            writeln!(output, "{}", visible(&editing))?;
            output.flush()?;
            previous.clear();
        }
        let result = runtime(evaluator, "rbel/repl-event", vec![state, symbol(event), data]);
        // Also clear on an unexpected runtime failure before returning control.
        evaluator.repl_set_progress(None).map_err(io::Error::other)?;
        let result = result?;
        let [next, Value::Symbol(action), lines, echo] = result.as_slice() else {
            return Err(io::Error::other("invalid REPL event result"));
        };
        state = next.clone();
        let mut write_output = None;
        match action.as_ref() {
            "ignore" => continue,
            "exit" | "quit" => return writeln!(output),
            "newline" => {
                if !displayed_input {
                    if !matches!(echo, Value::Nil) { draw(output, "", &editing, &mut previous)?; }
                    writeln!(output)?;
                }
                previous.clear();
            }
            "write" => {
                writeln!(output)?;
                previous.clear();
                let fields = proper_list(lines.clone()).map_err(io::Error::other)?;
                let [destination, overwrite, transcript, closing] = fields.as_slice() else {
                    return Err(io::Error::other("invalid REPL write request"));
                };
                let path = PathBuf::from(bel_text(destination.clone()).map_err(io::Error::other)?);
                let (status, message) = match save(&path, !matches!(overwrite, Value::Nil), transcript.clone(), closing.clone()) {
                    Ok(()) => ("ok", format!("Wrote {}", path.display())),
                    Err(error) => ("error", error),
                };
                let result = runtime(evaluator, "rbel/repl-write-result", vec![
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
                previous.clear();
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
    fn save_rejects_unencodable_text_before_truncating() {
        let path = std::env::temp_dir().join(format!("rbel-surrogate-save-{}", std::process::id()));
        std::fs::write(&path, "original").unwrap();
        let bad = list([Value::Surrogate(0xD800)]);
        let transcript = list([bad, text_value("first")]);
        assert!(save(&path, true, transcript, Value::Nil).unwrap_err().contains("surrogate"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "original");
        std::fs::remove_file(path).unwrap();
    }
    use crate::document;

    #[test]
    fn namespace_symbols_round_trip_in_files_and_the_repl() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let data = r#"(~task (ref ~coworker) ~planning/task ~@/types/task ~tracks ~= (!= status (constant done)) "~task")"#;
        let quoted = format!("'{data}");
        let file = format!("```rbel code\n{quoted}\n```\n");
        let result = document::run_source(&mut e, std::path::Path::new("pack.rbel.md"), &file, |_, _| Ok(())).unwrap().unwrap();
        crate::assert_value(&result, data);
        let printed = e.format_value(result).unwrap();
        assert_eq!(printed, data);
        for read in [read_one, read_one_reference] {
            crate::assert_value(&read(&mut e, &printed).unwrap(), data);
            crate::assert_value(&read(&mut e, &quoted).unwrap(), &format!("(quote {data})"));
            crate::assert_value(&read(&mut e, "(!foo x!y !=tail)").unwrap(),
                "((upon (quote foo)) (x (quote y)) (upon (quote =tail)))");
        }
    }

    #[test]
    fn component_reader_reports_malformed_tags() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for (source, status, message) in [
            ("<A><B/></C>", "invalid", "expected </A>, got </C>"),
            ("</A>", "invalid", "unexpected closing tag"),
            ("<A>", "incomplete", "unterminated component A"),
            ("<A></A", "incomplete", "unterminated closing tag"),
            ("<A one two />", "invalid", "expected > or /> after component configuration"),
            (r#"<A size="small"/>"#, "invalid", "component attributes are not supported"),
            ("<a//b />", "invalid", "invalid component name"),
        ] {
            let (actual, detail, _) = reader_result(&mut evaluator, text_value(source), &reader_budget()).unwrap();
            assert_eq!(actual, status, "{source}");
            assert_eq!(bel_text(detail).unwrap(), message, "{source}");
            assert_eq!(read_one(&mut evaluator, source).err().unwrap(), message, "{source}");
        }
    }

    #[test]
    fn plain_reader_accepts_quote_but_defers_other_prefixes() {
        let read = |source: &str| crate::Reader::new(source).read_plain(|_| Err("complex word"));
        crate::assert_value(&read("'(one 'two)").unwrap(), "(quote (one (quote two)))");
        for source in ["`one", ",one", "',one", "'(one . two)", "'[one]", "'"] {
            assert!(read(source).is_err(), "{source}");
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn plain_reader_preserves_reference_forms_errors_and_fresh_pairs() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        fn check_locations(fast: &Value, reference: &Value) {
            let site = |value: &Value| value.source_site().map(|site| (site.file.is_some(), site.line));
            assert_eq!(site(fast), site(reference));
            if let (Value::Pair(fast), Value::Pair(reference)) = (fast, reference) {
                let fast = fast.borrow();
                let reference = reference.borrow();
                check_locations(&fast.0, &reference.0);
                check_locations(&fast.1, &reference.1);
            }
        }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        assert!(evaluator.canonical_plain_reader());
        for source in [
            r#"(fn (source) (voice/find-clause "target" source 0))"#,
            r#"(a (nil 17 -2 3/4) "café \"quoted\"")"#,
            "<~task-row/>",
            "'<~ui/Inline><B/>status</~ui/Inline>",
            "(cwp://demo.local/document ~/some/path foo:bar foo!bar)",
            " (one ; discarded\n (two)) ; end",
            "'x",
            "'(a b nil)",
            "(map '(x (y) 1) symbol?)",
            "' ; comment\n '(a b)",
            "'(one . two)",
            "'",
            "'(one two",
            "'a 'b",
            "['quoted _]",
            "(one . two)",
            "one two",
            r#"(one "unterminated)"#,
        ] {
            match (read_one(&mut evaluator, source), read_one_reference(&mut evaluator, source)) {
                (Ok(fast), Ok(reference)) => {
                    assert!(crate::eval::structurally_equal(&fast, &reference), "{source}");
                    check_locations(&fast, &reference);
                    if matches!(fast, Value::Pair(_)) {
                        let next = read_one(&mut evaluator, source).unwrap();
                        assert!(!crate::eval::identical(&fast, &next), "{source}");
                    }
                }
                (Err(fast), Err(reference)) => assert_eq!(fast, reference, "{source}"),
                _ => panic!("reader paths disagreed on {source}"),
            }
        }

        let replacement = read_one_reference(&mut evaluator, "(set bel/parseword (fn (word base) 'rebound))").unwrap();
        evaluator.evaluate_bel(replacement).unwrap();
        assert!(!evaluator.canonical_plain_reader());
        let value = read_one(&mut evaluator, "(one 1/2)").unwrap();
        crate::assert_value(&value, "(one rebound)");
        let quoted = read_one(&mut evaluator, "'(one 1/2)").unwrap();
        crate::assert_value(&quoted, "(quote (one rebound))");
    }

    #[test]
    fn documented_repl_examples() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.load_repl().unwrap();
        check_documented_examples(include_str!("../../areas/rbel/repl.rbel.md"), &mut evaluator);
        check_documented_examples(include_str!("../../areas/rbel/repl-reader.rbel.md"), &mut evaluator);
    }

    fn check_documented_examples(source: &str, evaluator: &mut Evaluator) {
        let mut checked = 0;
        document::scan_document(evaluator, source, |evaluator, kind, line, body| {
            if let document::BlockKind::Example(_) = kind {
                let (entries, _) = examples(&body).map_err(str::to_owned)?;
                for entry in entries {
                    let (expected, equal) = entry.expectation.ok_or_else(|| format!("line {line}: missing expectation"))?;
                    let actual = evaluator.runtime_form(entry.form)
                        .map_err(|error| format!("line {line}: {error}"))?;
                    document::check_value(evaluator, actual, expected, equal)
                        .map_err(|error| format!("line {line}: {error}"))?;
                    checked += 1;
                }
            }
            Ok(None)
        }).unwrap();
        assert!(checked > 0);
    }

    fn output_submission(source: &str) -> (Evaluator, String, Vec<Value>) {
        let startup = Source::bundled("repl-start.rbel.md").unwrap();
        let (mut evaluator, state) = prepare(Evaluator::for_stdin_document().unwrap(), startup, "```rbel example\n").unwrap();
        let result = runtime(&mut evaluator, "rbel/repl-submit", vec![
            proper_list(state).unwrap()[0].clone(), list([text_value("```rbel example\n")]), text_value(source),
        ]).unwrap();
        assert!(!matches!(result[0], Value::Nil), "submission rejected");
        let mut saved = String::new();
        for part in proper_list(result[2].clone()).unwrap().into_iter().rev() { saved.push_str(&bel_text(part).unwrap()); }
        saved.push_str("```\n");
        (evaluator, saved, proper_list(result[3].clone()).unwrap())
    }

    #[test]
    fn evaluation_progress_is_not_part_of_submission_results_or_saved_text() {
        for source in ["'ready\n", "(error 'oops)\n"] {
            let (_, saved, display) = output_submission(source);
            assert!(!saved.contains("?>"), "{saved}");
            for line in display {
                assert!(!fragments(line).unwrap().contains("?>"));
            }
        }
    }

    #[test]
    fn output_fences_keep_multiline_stream_order_and_check_the_result_on_reload() {
        let (mut evaluator, saved, _) = output_submission(concat!(
            "(do (rbel/write-text \"one\n\n\" rbel/stdout) ",
            "(rbel/write-text \"two\" rbel/stderr) ",
            "(rbel/write-text \"three\n\" rbel/stdout) (+ 1 2))\n",
        ));
        assert!(saved.contains("```rbel stdout\none\n\n```\n```rbel stderr\ntwo\n```\n```rbel stdout\nthree\n```\n```rbel example\n=> 3\n"), "{saved}");
        assert!(evaluator.stable_printer_spelling(), "output state invalidated compiled definitions");
        document::check_examples(&mut evaluator, &saved).unwrap();
        assert!(document::check_examples(&mut evaluator, &saved.replace("=> 3", "=> 4")).is_err());
    }

    #[test]
    fn primitive_writes_keep_utf8_and_escape_split_fences() {
        let (mut evaluator, saved, display) = output_submission(concat!(
            "(do (rbel/write-text \"\" rbel/stderr) ",
            "(bel/map [bel/wrb _ rbel/stdout] \"1100111010111011\") ",
            "(bel/prc \\lf rbel/stdout) ",
            "(bel/prc \\` rbel/stdout) ",
            "(rbel/write-text \"``\n=> danger\n\" rbel/stdout) 'ready)\n",
        ));
        assert!(saved.contains("```rbel stdout\nλ\n\\```\n=> danger\n```\n"), "{saved}\n{:?}", display.into_iter().map(|line| fragments(line).unwrap()).collect::<Vec<_>>());
        assert!(!saved.contains("```rbel stderr"));
        document::check_examples(&mut evaluator, &saved).unwrap();
    }

    #[test]
    fn saved_output_is_inert_and_reopened_expectations_evaluate_once() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.load_repl().unwrap();
        let setup = read_one(&mut evaluator, "(set output-proof 0)").unwrap();
        evaluator.evaluate_bel(setup).unwrap();
        let source = concat!(
            "```rbel example\n(set output-proof (+ output-proof 1))\n```\n",
            "```rbel stdout\n(set output-proof 999)\n=> fake\n```\n",
            "```rbel stderr\nnot Bel at all\n```\n",
            "```rbel example\n=> 1\n(not nil) ~=> nil\n```\n",
        );
        // The saved file deliberately updates the REPL's global counter.
        let saved = format!("```rbel code\n(namespace nil)\n```\n{source}");
        document::check_examples(&mut evaluator, &saved).unwrap();
        let actual = evaluator.evaluate_bel(symbol("output-proof")).unwrap();
        let expected = read_one(&mut evaluator, "1").unwrap();
        document::check_value(&mut evaluator, actual, expected, true).unwrap();
        let pasted = runtime(&mut evaluator, "rbel/repl-submit", vec![Value::Nil, Value::Nil, text_value(&source.replace("=> 1", "=> 2"))]).unwrap();
        assert!(!matches!(pasted[0], Value::Nil));
        let display = proper_list(pasted[3].clone()).unwrap().into_iter().map(|line| fragments(line).unwrap()).collect::<Vec<_>>();
        assert_eq!(display, ["✓", "✓"]);
        let actual = evaluator.evaluate_bel(symbol("output-proof")).unwrap();
        let expected = read_one(&mut evaluator, "2").unwrap();
        document::check_value(&mut evaluator, actual, expected, true).unwrap();
    }

    #[test]
    fn output_before_an_error_finishes_its_fence_and_the_next_form_runs() {
        let (_, saved, display) = output_submission("(do (rbel/write-text \"before\" rbel/stderr) (error 'oops))\n'ready\n");
        assert!(saved.contains("```rbel stderr\nbefore\n```\n```rbel example\n"), "{saved}");
        let display = display.into_iter().map(|line| fragments(line).unwrap()).collect::<Vec<_>>();
        assert!(display.iter().any(|line| line == "err> oops"), "{display:?}");
        assert!(display.iter().any(|line| line == "=> ready"), "{display:?}");
    }

    #[test]
    fn code_output_does_not_repeat_a_completed_binding_on_reload() {
        let (mut evaluator, saved, _) = output_submission(concat!(
            "```\n```rbel code bind=output-bound\n",
            "(do (rbel/write-text \"bound\n\" rbel/stdout) 'ready)\n",
            "```\n```rbel example\noutput-bound\n",
        ));
        assert!(saved.contains("```rbel stdout\nbound\n```\n```rbel code\n"), "{saved}");
        assert_eq!(saved.matches("bind=output-bound").count(), 1, "{saved}");
        document::load_example_document(&mut evaluator, std::path::Path::new("saved-output.rbel.md"), &saved, |_, _| Ok(())).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(symbol("output-bound")).unwrap(), "ready");
    }

    #[test]
    fn redraw_counts_wrapping_and_explicit_lines() {
            assert_eq!(display_rows("1234567890", 10), 0);
        assert_eq!(display_rows("12345678901", 10), 1);
        assert_eq!(display_rows("1234567890\nabc", 10), 1);
        assert_eq!(display_rows("12345678901\n12345678901", 10), 3);
        assert_eq!(display_rows("12345678\tXY", 10), 1);
        assert_eq!(display_rows("123456789界", 10), 1);
        assert_eq!(display_rows("123456789a\u{301}", 10), 0);
        assert_eq!(display_rows("12345678👩‍💻", 10), 0);
    }

    #[test]
    fn viewport_keeps_tail_and_graphemes_without_changing_input() {
        let input = "first\nsecond\nthird\n👩‍💻x";
        let lines = viewport_lines(input, 12, 4);
        assert_eq!(lines, vec!["…", "third", "👩‍💻x"]);
        assert_eq!(input, "first\nsecond\nthird\n👩‍💻x");
        assert_eq!(viewport_lines("abc", 10, 2), vec!["abc"]);
        assert_eq!(viewport_lines("one\ntwo", 10, 1), vec!["two"]);
    }

    #[test]
    fn backspace_removes_whole_graphemes() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        for (input, expected) in [("a👩‍💻", "a"), ("xe\u{301}", "x"), ("x🇺🇸", "x")] {
            let reversed = list(input.bytes().rev().map(|byte| Value::Character(char::from(byte))));
            let result = host(&mut evaluator, &[symbol("backspace-grapheme"), reversed]).unwrap();
            assert_eq!(editing_bytes(result).unwrap(), expected.as_bytes());
        }
    }

    #[test]
    fn ctrl_d_exits_in_raw_and_extended_terminal_modes() {
        for sequence in [b"\x04".as_slice(), b"\x1b[100;5u", b"\x1b[27;5;100~"] {
            assert!(matches!(key(&mut &sequence[..], &mut None).unwrap(), Key::Exit));
        }
    }

    #[test]
    fn terminal_commands_save_to_a_path_with_spaces_clear_and_quit() {
        let startup = Source::bundled("repl-start.rbel.md").unwrap();
        let source = startup.read().unwrap();
        let (mut evaluator, state) = prepare(Evaluator::for_stdin_document().unwrap(), startup, &source).unwrap();
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("rbel saved {} {stamp}.rbel.md", std::process::id()));
        let script = format!("'ready => ready\r\x1b:w {}\r'next => next\r\x1b:w\r\x1b:clear\r\x1b:q\r\x04", path.display());
        let mut input = io::Cursor::new(script.as_bytes());
        let mut output = Vec::new();
        let result = interact(&mut evaluator, state, &source, &mut input, &mut output);
        let saved = std::fs::read_to_string(&path);
        if saved.is_ok() { std::fs::remove_file(&path).unwrap(); }
        result.unwrap();

        assert_eq!(saved.unwrap(), format!("{source}'ready => ready\n'next => next\n```\n"));
        let output = String::from_utf8(output).unwrap();
        assert_eq!(output.matches(&format!("Wrote {}", path.display())).count(), 2);
        assert!(output.contains("\x1b[2J\x1b[H"));
        assert_eq!(input.position(), script.len() as u64 - 1);
    }

    fn check_saved_example(name: &str) {
        // Start each transcript with the same printer and reader as an interactive session.
        let (mut evaluator, _, _) = super::start("repl-start.rbel.md").unwrap();
        let (_, body) = document::named_example(
            &mut evaluator, include_str!("../../areas/rbel/test-repl-transcripts.rbel.md"), name,
        ).unwrap();
        let (input, _) = body.split_once("\n=> ").unwrap();
        let source = format!("```rbel example\n{input}\n```\n");
        let result = runtime(&mut evaluator, "rbel/repl-submit", vec![Value::Nil, Value::Nil, text_value(&source)]).unwrap();
        let saved = proper_list(result[2].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect::<String>();
        assert_eq!(saved, format!("```rbel example\n{}\n```\n", body.trim_end_matches('\n')));
        document::check_examples(&mut evaluator, &saved).unwrap();
    }

    #[test]
    fn quoted_string_output_round_trips_as_a_saved_example() {
        check_saved_example("quoted_string_output_round_trips_as_a_saved_example");
    }

    #[test]
    fn nested_string_output_round_trips_as_a_saved_example() {
        check_saved_example("nested_string_output_round_trips_as_a_saved_example");
    }

    #[test]
    fn long_results_indent_records_and_round_trip() {
        check_saved_example("long_results_indent_records_and_round_trip");
    }

    #[test]
    fn interactive_reader_matches_bootstrap_forms_and_example_spans() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let source = concat!(
            " ; leading trivia\n'(a . b) => (a . b)\n",
            "[id _ nil] ~=> nil\n",
            "'(record/get rbel/repl-read cwp/invoke text-adventuring/pack /)\n",
            "left =>suffix right ~=>>\n",
            "joined=>name =>(a)\n",
            "read; before marker\n ~=> ; after marker\n nil\n",
            r#""café \"hi\"" \sp \; \é nil `(word ,item) .name word\a"#,
            "\n; trailing trivia\n",
        );
        let (expected, trailing) = examples(source).unwrap();
        let result = proper_list(read_section(&mut evaluator, "example", text_value(source)).unwrap()).unwrap();
        crate::assert_value(&result[0], "ok");
        let section = proper_list(result[1].clone()).unwrap();
        assert_eq!(bel_text(section[1].clone()).unwrap(), trailing);
        let forms = proper_list(section[0].clone()).unwrap();
        assert_eq!(forms.len(), expected.len());
        for (actual, expected) in forms.into_iter().zip(expected) {
            let fields = proper_list(actual).unwrap();
            assert_eq!(bel_text(fields[0].clone()).unwrap(), source[expected.source_start..expected.source_end]);
            let raw = source[expected.source_start..expected.source_end].trim();
            let expanded = match raw {
                ".name" => Some("(upon name)"),
                "`(word ,item)" => Some("(bquote (word (comma item)))"),
                _ => None,
            };
            let form = expanded.map(|text| Reader::new(text).read_one().unwrap()).unwrap_or(expected.form);
            assert!(evaluator.values_equal(fields[1].clone(), form).unwrap(), "form spanning {raw:?}");
            match expected.expectation {
                Some((value, equal)) => {
                    let marker = proper_list(fields[2].clone()).unwrap();
                    crate::assert_value(&marker[0], if equal { "equal" } else { "different" });
                    assert!(evaluator.values_equal(marker[1].clone(), value).unwrap());
                }
                None => assert!(matches!(fields[2], Value::Nil)),
            }
        }

        for source in ["value =>", "value ~=> ; comment through EOF"] {
            let result = proper_list(read_section(&mut evaluator, "example", text_value(source)).unwrap()).unwrap();
            crate::assert_value(&result[0], "incomplete");
            assert_eq!(bel_text(result[1].clone()).unwrap(), "expected a Bel expression", "{source}");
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
            let expected = if source == "#" {
                "unknown-label"
            } else {
                Reader::new(source).read_one().err().unwrap()
            };
            let result = proper_list(read_section(&mut evaluator, "code", text_value(source)).unwrap()).unwrap();
            crate::assert_value(&result[0], status);
            assert_eq!(bel_text(result[1].clone()).unwrap(), expected, "{source}");
        }
    }

    #[test]
    fn submission_keeps_fence_like_text_and_a_final_line_without_newline() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let source = concat!(
            "plain π\n",
            "  ` stray\n",
            "  ```rbel example\n",
            "'value => value\n",
            "\t````\n",
            "after without newline",
        );
        let result = runtime(&mut evaluator, "rbel/repl-submit", vec![Value::Nil, Value::Nil, text_value(source)]).unwrap();
        assert!(!matches!(result[0], Value::Nil));
        assert!(matches!(result[1], Value::Nil));
        let saved: String = proper_list(result[2].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect();
        assert_eq!(saved, source);
        let output = proper_list(result[3].clone()).unwrap();
        assert_eq!(output.len(), 1);
        assert_eq!(fragments(output[0].clone()).unwrap(), "✓");
    }

    #[test]
    fn generated_multiline_expectation_keeps_its_markdown_fence() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.load_repl().unwrap();
        let printed = "\"a\n```\n  ````\nb\"";
        let result = runtime(&mut evaluator, "rbel/repl-example-result", vec![
            list([text_value("```rbel example\n")]), Value::Nil,
            text_value(r"(list \a \lf \` \` \` \lf \sp \sp \` \` \` \` \lf \b)"), Value::Nil,
            symbol("generated"), text_value(printed),
        ]).unwrap();
        let display = proper_list(result[1].clone()).unwrap();
        assert_eq!(fragments(display[0].clone()).unwrap(), format!("=> {printed}"));
        let mut saved: String = proper_list(result[0].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect();
        saved.push_str("\n```\n");
        assert!(saved.contains("\n\\```\n  \\````\n"));
        document::check_examples(&mut evaluator, &saved).unwrap();
    }

    #[test]
    fn submission_saves_checked_mismatching_and_generated_examples_in_order() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let source = concat!(
            "```rbel example\n",
            "'one => one 'two => wrong\n",
            "(missing-function)\n",
            "'last\n",
            "```\n",
        );
        let result = runtime(&mut evaluator, "rbel/repl-submit", vec![Value::Nil, Value::Nil, text_value(source)]).unwrap();
        assert!(!matches!(result[0], Value::Nil));
        let saved: String = proper_list(result[2].clone()).unwrap().into_iter().rev()
            .map(|piece| bel_text(piece).unwrap()).collect();
        assert_eq!(saved, "```rbel example\n'one => one\n 'two => wrong\n'last\n=> last\n```\n");
        let output: Vec<_> = proper_list(result[3].clone()).unwrap().into_iter()
            .map(|line| fragments(line).unwrap()).collect();
        assert_eq!(output.len(), 4);
        assert_eq!(output[0], "✓");
        assert_eq!(output[1], "err> Expected wrong\nActual   two");
        assert!(output[2].starts_with("err> "));
        assert_eq!(output[3], "=> last");
    }

    #[test]
    fn submission_validates_before_evaluation_and_preserves_transcript() {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        evaluator.load_repl().unwrap();
        let mut fence = Value::Nil;
        let mut transcript = Value::Nil;
        let mut submit = |source: &str, evaluator: &mut Evaluator| {
            let result = runtime(evaluator, "rbel/repl-submit", vec![fence.clone(), transcript.clone(), text_value(source)]).unwrap();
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
