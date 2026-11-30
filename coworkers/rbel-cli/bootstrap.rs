mod check;
mod cwr;
mod document_repl;
mod fixtures;
mod eval;

use std::cell::RefCell;
use std::collections::HashSet;
use std::fmt::{self, Display, Formatter};
use std::iter::Peekable;
use std::io::{self, IsTerminal, Read};
use std::process::ExitCode;
use std::rc::Rc;
use std::str::Chars;

#[derive(Clone)]
enum Value {
    Nil,
    Symbol(Rc<str>),
    Character(char),
    Closure(Rc<eval::Closure>),
    Primitive(eval::Primitive),
    Imported(Rc<eval::ImportedFunction>),
    Pair(Rc<RefCell<(Value, Value)>>),
}

impl Value {
    fn list(items: impl DoubleEndedIterator<Item = Self>, tail: Self) -> Self {
        items.rev().fold(tail, |cdr, car| {
            Self::Pair(Rc::new(RefCell::new((car, cdr))))
        })
    }
}

const NAMED_CHARACTERS: [(&str, char); 5] =
    [("bel", '\x07'), ("tab", '\t'), ("lf", '\n'), ("cr", '\r'), ("sp", ' ')];

impl Display for Value {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nil => f.write_str("nil"),
            Self::Symbol(name) => f.write_str(name),
            Self::Character(character) => {
                for (name, value) in NAMED_CHARACTERS {
                    if value == *character {
                        return write!(f, "\\{name}");
                    }
                }
                write!(f, "\\{character}")
            }
            Self::Closure(_) => f.write_str("#<closure>"),
            Self::Primitive(_) | Self::Imported(_) => f.write_str("#<primitive>"),
            Self::Pair(_) => {
                f.write_str("(")?;
                let mut tail = self.clone();
                while let Self::Pair(pair) = tail {
                    let (car, cdr) = &*pair.borrow();
                    write!(f, "{car}")?;
                    match cdr {
                        Self::Nil => return f.write_str(")"),
                        Self::Pair(_) => f.write_str(" ")?,
                        other => return write!(f, " . {other})"),
                    }
                    tail = cdr.clone();
                }
                unreachable!("pair formatter advances only to another pair")
            }
        }
    }
}

struct Reader<'a> {
    input: Peekable<Chars<'a>>,
    symbols: HashSet<Rc<str>>,
}

impl<'a> Reader<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            input: source.chars().peekable(),
            symbols: HashSet::new(),
        }
    }

    fn symbol(&mut self, name: &str) -> Value {
        if name == "nil" {
            return Value::Nil;
        }
        if let Some(symbol) = self.symbols.get(name) {
            return Value::Symbol(symbol.clone());
        }
        let symbol: Rc<str> = Rc::from(name);
        self.symbols.insert(symbol.clone());
        Value::Symbol(symbol)
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.input.peek() {
                Some(c) if c.is_whitespace() => {
                    self.input.next();
                }
                Some(';') => {
                    self.input.by_ref().find(|c| *c == '\n');
                }
                _ => return,
            }
        }
    }

    fn is_break(c: char) -> bool {
        c.is_whitespace() || r#"()'\";[]`,¦#"#.contains(c)
    }

    fn word(&mut self, first: char) -> String {
        let mut word = String::from(first);
        while let Some(c) = self.input.next_if(|c| !Self::is_break(*c)) {
            word.push(c);
        }
        word
    }

    fn read_character(&mut self) -> Result<Value, &'static str> {
        let first = self.input.next().ok_or("expected a character after backslash")?;
        if Self::is_break(first) {
            return Ok(Value::Character(first));
        }
        let name = self.word(first);
        if name.len() == first.len_utf8() {
            return Ok(Value::Character(first));
        }
        NAMED_CHARACTERS
            .iter()
            .find(|(label, _)| *label == name)
            .map(|(_, character)| Value::Character(*character))
            .ok_or("unknown named character")
    }

    fn read_string(&mut self) -> Result<Value, &'static str> {
        let mut characters = Vec::new();
        while let Some(c) = self.input.next() {
            match c {
                '"' => return Ok(Value::list(characters.into_iter(), Value::Nil)),
                '\\' => characters.push(Value::Character(
                    self.input.next().ok_or("unterminated string escape")?,
                )),
                _ => characters.push(Value::Character(c)),
            }
        }
        Err("unterminated string")
    }

    fn read_list(&mut self, depth: usize, end: char) -> Result<Value, &'static str> {
        let mut items = Vec::new();
        loop {
            self.skip_trivia();
            match self.input.peek().copied() {
                Some(c) if c == end => {
                    self.input.next();
                    return Ok(Value::list(items.into_iter(), Value::Nil));
                }
                Some('.') if self.input.clone().nth(1).is_none_or(Self::is_break) => {
                    self.input.next();
                    if items.is_empty() {
                        return Err("expected an element before dot");
                    }
                    let tail = self.read_form(depth)?;
                    self.skip_trivia();
                    if self.input.next() != Some(end) {
                        return Err("expected closing parenthesis after dotted tail");
                    }
                    return Ok(Value::list(items.into_iter(), tail));
                }
                None => return Err("unterminated list"),
                _ => items.push(self.read_form(depth)?),
            }
        }
    }

    fn read_form(&mut self, depth: usize) -> Result<Value, &'static str> {
        if depth >= 128 {
            return Err("expression nesting exceeds the bootstrap reader limit");
        }
        self.skip_trivia();
        match self.input.next() {
            Some('(') => self.read_list(depth + 1, ')'),
            Some('[') => {
                let body = self.read_list(depth + 1, ']')?;
                let parameter = self.symbol("_");
                let parameters = Value::list([parameter].into_iter(), Value::Nil);
                let function = self.symbol("fn");
                Ok(Value::list([function, parameters, body].into_iter(), Value::Nil))
            },
            Some(')') => Err("unexpected closing parenthesis"),
            Some(prefix @ ('\'' | '`' | ',')) => {
                let expression = self.read_form(depth + 1)?;
                let name = match prefix {
                    '\'' => "quote",
                    '`' => "quasiquote",
                    _ => "unquote",
                };
                Ok(Value::list([self.symbol(name), expression].into_iter(), Value::Nil))
            }
            Some('\\') => self.read_character(),
            Some('"') => self.read_string(),
            Some(c) if Self::is_break(c) => Err("syntax is outside the bootstrap reader subset"),
            Some(c) => {
                let name = self.word(c);
                if name == "." {
                    return Err("unexpected dot");
                }
                Ok(self.symbol(&name))
            }
            None => Err("expected a Bel expression"),
        }
    }

    fn read_one(&mut self) -> Result<Value, &'static str> {
        let expression = self.read_form(0)?;
        self.skip_trivia();
        if self.input.peek().is_some() {
            return Err("expected exactly one Bel expression");
        }
        Ok(expression)
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [] => run_stdin(),
        [mode, path] if mode == "--apply-fixtures" => fixtures::apply(path, "team-meeting.md"),
        [mode, path, target] if mode == "--apply-fixtures" => fixtures::apply(path, target),
        [mode, invocation, grant] if mode == "--invoke-fixture" => cwr::invoke(invocation, grant),
        [mode, path] if mode == "check" => {
            let report = std::fs::read_to_string(path)
                .map_err(|error| format!(" {error}"))
                .and_then(|document| check::check_document(&document, path, std::io::stdout().lock()));
            return match report {
                Ok(true) => ExitCode::SUCCESS,
                Ok(false) => ExitCode::FAILURE,
                Err(error) => {
                    eprintln!("rbel: {path}:{error}");
                    ExitCode::FAILURE
                }
            };
        }
        [mode, source] if mode == "--read" => Reader::new(source)
            .read_one()
            .map(|value| println!("{value}"))
            .map_err(String::from),
        [mode, sources @ ..] if mode == "--eval" && !sources.is_empty() => {
            eval::Evaluator::load().and_then(|evaluator| print_evaluations(evaluator, sources))
        }
        [mode, path, sources @ ..] if mode == "--eval-with" && !sources.is_empty() => {
            load_document(path, |_| {}).and_then(|evaluator| print_evaluations(evaluator, sources))
        }
        [path] if !path.starts_with('-') && path != "check" => load_document(path, |value| println!("{value}")).map(|_| ()),
        _ => {
            eprintln!("usage: rbel [<file>] | --read '<expression>' | --eval '<expression>' ... | --eval-with <file> '<expression>' ... | check <file> | --apply-fixtures <file> [target]");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rbel: {error}");
            ExitCode::FAILURE
        }
    }
}

fn load_document(path: &str, report: impl FnMut(Value)) -> Result<eval::Evaluator, String> {
    let document = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let evaluator = eval::Evaluator::for_document(std::path::Path::new(path))?;
    evaluate_document(path, &document, evaluator, report)
}

fn evaluate_document(
    label: &str,
    document: &str,
    mut evaluator: eval::Evaluator,
    report: impl FnMut(Value),
) -> Result<eval::Evaluator, String> {
    check::load_document_code(&mut evaluator, document, report)
        .map_err(|error| format!("{label}:{error}"))?;
    Ok(evaluator)
}

fn run_stdin() -> Result<(), String> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        return document_repl::run(eval::Evaluator::load()?);
    }
    let mut document = String::new();
    stdin.lock().read_to_string(&mut document)
        .map_err(|error| format!("stdin: {error}"))?;
    evaluate_document("stdin", &document, eval::Evaluator::for_stdin_document()?, |value| {
        println!("{value}");
    }).map(|_| ())
}

fn print_evaluations(mut evaluator: eval::Evaluator, sources: &[String]) -> Result<(), String> {
    for source in sources {
        let value = evaluator.evaluate_bel(Reader::new(source).read_one()?)?;
        println!("{value}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stdin_document_matches_file_with_relative_imports() {
        let path = "MAIN.rbel.md";
        let source = "```rbel code\n(let-from (pack) (import \"./areas/cwp/cwp.rbel.md\")\n  (pack 'test nil nil))\n```\n";
        let mut file_values = Vec::new();
        let evaluator = eval::Evaluator::for_document(std::path::Path::new(path)).unwrap();
        evaluate_document(path, source, evaluator, |value| {
            file_values.push(value.to_string());
        }).unwrap();

        let mut stdin_values = Vec::new();
        let evaluator = eval::Evaluator::for_stdin_document().unwrap();
        evaluate_document("stdin", source, evaluator, |value| {
            stdin_values.push(value.to_string());
        }).unwrap();
        assert!(!file_values.is_empty());
        assert_eq!(stdin_values, file_values);
    }

    #[test]
    fn checked_in_bel_evaluates_literals() {
        let mut evaluator = eval::Evaluator::load().unwrap();
        for literal in ["t", "nil", r"\a"] {
            let form = Reader::new(literal).read_one().unwrap();
            assert_eq!(evaluator.evaluate_bel(form).unwrap().to_string(), literal);
        }
    }

    #[test]
    fn checked_in_bel_resolves_and_calls_functions() {
        let mut evaluator = eval::Evaluator::load().unwrap();
        for (source, expected) in [
            ("(no nil)", "t"),
            ("(no 'a)", "nil"),
            ("(atom '(a))", "nil"),
            ("(atom (no nil))", "t"),
        ] {
            let form = Reader::new(source).read_one().unwrap();
            assert_eq!(evaluator.evaluate_bel(form).unwrap().to_string(), expected);
        }
        for (source, error) in [
            ("(unknown nil)", "(unboundb unknown)"),
            ("(no)", "underargs"),
            ("(no nil nil)", "overargs"),
        ] {
            let form = Reader::new(source).read_one().unwrap();
            assert!(matches!(evaluator.evaluate_bel(form), Err(message) if message.ends_with(error)));
        }
    }

    #[test]
    fn pairs_preserve_identity_and_share_mutations() {
        let mut reader = Reader::new("(a)");
        let Value::Pair(pair) = reader.read_one().unwrap() else {
            panic!("expected a pair");
        };
        let alias = pair.clone();
        let Value::Pair(other) = Reader::new("(a)").read_one().unwrap() else {
            panic!("expected a pair");
        };
        assert!(!Rc::ptr_eq(&pair, &other));

        pair.borrow_mut().0 = reader.symbol("b");
        assert_eq!(Value::Pair(alias).to_string(), "(b)");
        assert_eq!(Value::Pair(other).to_string(), "(a)");
    }
}
