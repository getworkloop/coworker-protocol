use super::{document, eval::Evaluator, source::SCRATCH, Reader, Value};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const OPEN_EXAMPLE: &str = "```rbel example\n";

pub(super) fn run(mut evaluator: Evaluator) -> Result<(), String> {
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

#[derive(Clone, Copy)]
enum Fence {
    Code(usize),
    Example(usize),
    Other(usize),
}

impl Fence {
    fn open(line: &str) -> Option<Self> {
        let line = line.trim();
        let width = line.bytes().take_while(|byte| *byte == b'`').count();
        if width < 3 {
            return None;
        }
        let mut info = line[width..].split_whitespace();
        Some(match (info.next(), info.next(), info.next()) {
            (Some(language), Some("code"), Some("bootstrap")) if language.eq_ignore_ascii_case("rbel") => Self::Code(width),
            (Some(language), Some(tag), None) if language.eq_ignore_ascii_case("rbel") => {
                match tag {
                    "example" => Self::Example(width),
                    tag if tag == "code" || tag.starts_with("code=") => Self::Code(width),
                    _ => Self::Other(width),
                }
            }
            _ => Self::Other(width),
        })
    }

    fn closes(self, line: &str) -> bool {
        let width = match self {
            Self::Code(width) | Self::Example(width) | Self::Other(width) => width,
        };
        let line = line.trim();
        line.len() >= width && line.bytes().all(|byte| byte == b'`')
    }
}

struct Document {
    text: String,
    fence: Option<Fence>,
    path: Option<PathBuf>,
}

impl Document {
    fn prompt(&self) -> &'static str {
        match self.fence {
            Some(Fence::Example(_)) => "rbel example> ",
            Some(Fence::Code(_)) => "rbel code> ",
            _ => "rbel md> ",
        }
    }

    fn save(&mut self, path: &str) -> Result<String, String> {
        let path = if path.is_empty() {
            self.path.clone().ok_or("write needs a file path")?
        } else {
            PathBuf::from(path)
        };
        let mut file = std::fs::OpenOptions::new().write(true)
            .create_new(self.path.as_ref() != Some(&path))
            .truncate(self.path.as_ref() == Some(&path))
            .open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        file.write_all(self.text.as_bytes()).map_err(|error| error.to_string())?;
        if let Some(fence) = self.fence {
            let width = match fence {
                Fence::Code(width) | Fence::Example(width) | Fence::Other(width) => width,
            };
            writeln!(file, "{}", "`".repeat(width)).map_err(|error| error.to_string())?;
        }
        let message = format!("Wrote {}", path.display());
        self.path = Some(path);
        Ok(message)
    }
}

enum Part<'a> {
    Text(&'a str),
    Code(&'a str),
    Examples(Vec<Example<'a>>),
}

pub(super) struct Example<'a> {
    source: &'a str,
    pub(super) form: Value,
    pub(super) expectation: Option<(Value, bool)>,
}

fn remaining(reader: &Reader) -> usize {
    reader.input.clone().map(char::len_utf8).sum()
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
        let end = source.len() - remaining(&reader);
        // Use the same tokenizer to distinguish an expectation marker from a symbol in a form.
        let tail: String = reader.input.clone().collect();
        let expectation = match Reader::new(&tail).read_form(0) {
            Ok(Value::Symbol(marker)) if matches!(marker.as_ref(), "=>" | "~=>") => {
                reader.read_form(0)?;
                Some((reader.read_form(0)?, marker.as_ref() == "=>"))
            }
            _ => None,
        };
        let end = if expectation.is_some() { source.len() - remaining(&reader) } else { end };
        examples.push(Example { source: &source[start..end], form, expectation });
        start = end;
    }
}

fn parse_submission<'a>(
    source: &'a str,
    mut fence: Option<Fence>,
) -> Result<(Vec<Part<'a>>, Option<Fence>), &'static str> {
    let mut parts = Vec::new();
    let mut body_start = 0;
    let mut offset = 0;
    let parse_body = |parts: &mut Vec<Part<'a>>, body: &'a str, fence| {
        match fence {
            Some(Fence::Code(_)) => {
                let mut reader = Reader::new(body);
                reader.skip_trivia();
                while reader.input.peek().is_some() {
                    reader.read_form(0)?;
                    reader.skip_trivia();
                }
                parts.push(Part::Code(body));
            }
            Some(Fence::Example(_)) => {
                let (parsed, trailing) = examples(body)?;
                parts.push(Part::Examples(parsed));
                parts.push(Part::Text(trailing));
            }
            _ => parts.push(Part::Text(body)),
        }
        Ok(())
    };
    for line in source.split_inclusive('\n') {
        let next = offset + line.len();
        if let Some(current) = fence {
            if current.closes(line) {
                parse_body(&mut parts, &source[body_start..offset], fence)?;
                parts.push(Part::Text(line));
                body_start = next;
                fence = None;
            }
        } else if let Some(open) = Fence::open(line) {
            parts.push(Part::Text(&source[body_start..next]));
            body_start = next;
            fence = Some(open);
        }
        offset = next;
    }
    parse_body(&mut parts, &source[body_start..], fence)?;
    Ok((parts, fence))
}

fn submit(
    document: &mut Document,
    evaluator: &mut Evaluator,
    pending: &str,
    output: &mut impl Write,
) -> io::Result<bool> {
    let source = format!("{pending}\n");
    let (parts, fence) = match parse_submission(&source, document.fence) {
        Ok(parsed) => parsed,
        Err("unterminated list" | "unterminated string" | "expected a Bel expression") => {
            writeln!(output, "Incomplete Bel form")?;
            return Ok(false);
        }
        Err(error) => {
            write_error(output, error)?;
            return Ok(false);
        }
    };
    let mut first_example = true;
    for part in parts {
        match part {
            Part::Text(text) => {
                document.text.push_str(text);
                first_example = true;
            }
            Part::Code(code) => {
                document.text.push_str(code);
                let mut values = Vec::new();
                let result = document::load_code(evaluator, code, &mut |value| values.push(value));
                for value in values {
                    writeln!(output, "{}", visible(value.to_string().as_bytes()))?;
                }
                if let Err(error) = result {
                    write_error(output, &error)?;
                }
            }
            Part::Examples(examples) => for example in examples {
                if !first_example && !example.source.starts_with('\n') {
                    document.text.push('\n');
                }
                first_example = false;
                if let Some((expected, equal)) = example.expectation {
                    document.text.push_str(example.source);
                    match document::check_expectation(evaluator, example.form, expected, equal) {
                        Ok(()) => writeln!(output, "✓")?,
                        Err(error) => write_error(output, &error)?,
                    }
                } else {
                    match evaluator.evaluate_bel(example.form) {
                        Ok(value) => {
                            let result = format!("=> {value}");
                            writeln!(output, "{}", visible(result.as_bytes()))?;
                            document.text.push_str(example.source);
                            document.text.push('\n');
                            document.text.push_str(&result);
                        }
                        Err(error) => write_error(output, &error)?,
                    }
                }
            },
        }
    }
    document.fence = fence;
    Ok(true)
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

fn write_error(output: &mut impl Write, error: &str) -> io::Result<()> {
    let detail = error.strip_prefix("Bel evaluator: ").unwrap_or(error);
    writeln!(output, "err> {}", visible(detail.as_bytes()))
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

fn interact(evaluator: &mut Evaluator, input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let mut document = Document {
        text: format!("{SCRATCH}{OPEN_EXAMPLE}"),
        fence: Some(Fence::Example(3)),
        path: None,
    };
    let mut pending = Vec::new();
    let mut command = None::<Vec<u8>>;
    let mut previous = 0;
    let mut queued = None;
    write!(output, "{SCRATCH}{OPEN_EXAMPLE}")?;
    draw(output, document.prompt(), &pending, &mut previous)?;
    loop {
        let event = key(input, &mut queued)?;
        match event {
            Key::Ignore => continue,
            Key::Text(byte) => command.as_mut().unwrap_or(&mut pending).push(byte),
            Key::Paste(bytes) if command.is_none() => {
                let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n").replace('\r', "\n");
                pending.extend_from_slice(text.as_bytes());
            }
            Key::Paste(_) => continue,
            Key::Newline if command.is_none() => pending.push(b'\n'),
            Key::Newline => continue,
            Key::Backspace => {
                let editing = command.as_mut().unwrap_or(&mut pending);
                while editing.pop().is_some_and(|byte| (byte & 0xc0) == 0x80) {}
            }
            Key::Esc if command.is_some() => command = None,
            Key::Esc => command = Some(Vec::new()),
            Key::Exit => {
                writeln!(output)?;
                return Ok(());
            }
            Key::Enter => {
                if command.is_none() && matches!(document.fence, Some(Fence::Example(_))) {
                    draw(output, "", &pending, &mut previous)?;
                }
                writeln!(output)?;
                previous = 0;
                if let Some(command_input) = command.take() {
                    let command_text = String::from_utf8_lossy(&command_input);
                    let (verb, path) = command_text.trim().split_once(char::is_whitespace)
                        .unwrap_or((command_text.trim(), ""));
                    let result = match verb {
                        ":w" => document.save(path.trim()),
                        ":q" => return Ok(()),
                        _ => Err("commands: :w [path], :q".into()),
                    };
                    match result {
                        Ok(message) => writeln!(output, "{}", visible(message.as_bytes()))?,
                        Err(error) => write_error(output, &error)?,
                    }
                } else if submit(&mut document, evaluator, &String::from_utf8_lossy(&pending), output)? {
                    pending.clear();
                }
            }
        }
        let (prompt, editing) = match &command {
            Some(command) => ("rbel command> ", command.as_slice()),
            None => (document.prompt(), pending.as_slice()),
        };
        draw(output, prompt, editing, &mut previous)?;
    }
}
