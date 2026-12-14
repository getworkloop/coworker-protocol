//! Bel streams carry bits most-significant first. Each evaluator owns its
//! initial streams and their pending bits, including after image restoration.
use super::{eval::{symbol, text_value}, Value};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::time::Instant;

pub(super) const STDIN: u32 = 0;
pub(super) const STDOUT: u32 = 1;
pub(super) const STDERR: u32 = 2;

enum Port { Input(File, bool), Output(File), Stdin, Stdout, Stderr }

#[derive(Default)]
enum ReadMode {
    #[default]
    Unused,
    Bits,
    Lines(Box<LineBuffer>),
}

struct LineBuffer {
    bytes: [u8; 8192],
    unread: std::ops::Range<usize>,
    partial: Vec<u8>,
}

struct Stream { port: Port, byte: u8, bits: u8, read_mode: ReadMode }

pub(super) struct Streams {
    open: HashMap<u32, Stream>, next: u32,
    processes: Vec<std::rc::Weak<super::subprocess::Process>>,
    pub(super) temporary_directories: Vec<super::subprocess::TemporaryDirectory>,
    pub(super) repl_active: bool,
    pub(super) repl_live: bool,
    pub(super) repl_progress: bool,
    pending: Vec<(u32, Vec<u8>)>,
    utf8: Vec<u8>,
    utf8_stream: u32,
}

impl Default for Streams {
    fn default() -> Self {
        let open = [(STDIN, Port::Stdin), (STDOUT, Port::Stdout), (STDERR, Port::Stderr)]
            .map(|(id, port)| (id, Stream { port, byte: 0, bits: 0, read_mode: ReadMode::Unused })).into();
        Self { open, next: 3, processes: Vec::new(), temporary_directories: Vec::new(), repl_active: false, repl_live: false, repl_progress: false, pending: Vec::new(), utf8: Vec::new(), utf8_stream: STDOUT }
    }
}

impl Drop for Streams {
    fn drop(&mut self) {
        // The evaluator can contain unreachable Bel reference cycles. Reap its
        // children before releasing pipes and temporary directories regardless.
        for process in self.processes.iter().filter_map(std::rc::Weak::upgrade) {
            process.reap();
        }
    }
}

impl Streams {
    #[cfg(unix)]
    pub(super) fn track_process(&mut self, process: &std::rc::Rc<super::subprocess::Process>) {
        self.processes.retain(|process| process.strong_count() != 0);
        self.processes.push(std::rc::Rc::downgrade(process));
    }

    #[cfg(unix)]
    pub(super) fn reserve_pipes(&self, count: u32) -> Result<(), String> {
        self.next.checked_add(count).map(|_| ()).ok_or_else(|| "too many streams".into())
    }

    #[cfg(unix)]
    fn pipe(&mut self, port: Port) -> Value {
        let id = self.next;
        self.next += 1; // start reserves capacity before launching the process.
        self.open.insert(id, Stream { port, byte: 0, bits: 0, read_mode: ReadMode::Unused });
        Value::Stream(id)
    }

    #[cfg(unix)]
    pub(super) fn pipe_input(&mut self, file: File) -> Value { self.pipe(Port::Input(file, false)) }

    #[cfg(unix)]
    pub(super) fn pipe_output(&mut self, file: File) -> Value { self.pipe(Port::Output(file)) }

    #[cfg(unix)]
    pub(super) fn redirect(&self, value: &Value, input: bool) -> Result<std::process::Stdio, String> {
        use std::{os::fd::{BorrowedFd, OwnedFd}, process::Stdio};
        match value {
            Value::Nil => return Ok(Stdio::piped()),
            Value::Symbol(name) if name.as_ref() == "inherit" => return Ok(Stdio::inherit()),
            _ => {}
        }
        let Value::Stream(id) = value else { return Err("subprocess redirect expects a stream, inherit, or nil".into()); };
        let stream = self.open.get(id).ok_or("redirect stream is closed")?;
        if stream.bits != 0 || matches!(stream.read_mode, ReadMode::Lines(_)) {
            return Err("cannot redirect a stream with buffered bits or line reads".into());
        }
        let port: Stdio = match (&stream.port, input) {
            (Port::Input(file, _), true) | (Port::Output(file), false) =>
                file.try_clone().map(Stdio::from).map_err(|e| e.to_string())?,
            (Port::Stdin, true) => Stdio::from(duplicate_fd(0)?),
            (Port::Stdout, false) => Stdio::from(duplicate_fd(1)?),
            (Port::Stderr, false) => Stdio::from(duplicate_fd(2)?),
            _ => return Err("redirect stream has the wrong direction".into()),
        };
        fn duplicate_fd(fd: i32) -> Result<OwnedFd, String> {
            // Standard descriptors remain owned by this process; only clone them.
            unsafe { BorrowedFd::borrow_raw(fd) }.try_clone_to_owned().map_err(|e| e.to_string())
        }
        Ok(port)
    }

    pub(super) fn open(&mut self, path: &str, mode: &Value) -> Result<Value, String> {
        let port = match mode {
            Value::Symbol(name) if name.as_ref() == "in" => {
                let file = File::open(path).map_err(|e| e.to_string())?;
                let regular = file.metadata().map_err(|e| e.to_string())?.is_file();
                Port::Input(file, regular)
            }
            Value::Symbol(name) if name.as_ref() == "out" => Port::Output(File::create(path).map_err(|e| e.to_string())?),
            _ => return Err("ops expects in or out".into()),
        };
        let id = self.next;
        self.next = id.checked_add(1).ok_or("too many streams")?;
        self.open.insert(id, Stream { port, byte: 0, bits: 0, read_mode: ReadMode::Unused });
        Ok(Value::Stream(id))
    }

    pub(super) fn status(&self, stream: &Value) -> Result<Value, String> {
        let Value::Stream(id) = stream else { return Err("stat expects a stream".into()) };
        Ok(symbol(match self.open.get(id).map(|s| &s.port) {
            Some(Port::Input(..) | Port::Stdin) => "in",
            Some(_) => "out",
            None => "closed",
        }))
    }

    pub(super) fn close(&mut self, stream: &Value) -> Result<Value, String> {
        let Value::Stream(id) = stream else { return Err("cls expects a stream".into()) };
        let stream = self.open.get_mut(id).ok_or("stream is closed")?;
        if matches!(stream.port, Port::Output(_) | Port::Stdout | Port::Stderr) {
            if stream.bits != 0 { return Err("incomplete byte on output stream".into()) }
            stream.writer()?.flush().map_err(|e| e.to_string())?;
        }
        self.open.remove(id);
        Ok(Value::Nil)
    }

    fn stream(&mut self, value: &Value, initial: u32) -> Result<&mut Stream, String> {
        let id = match value {
            Value::Nil => initial,
            Value::Stream(id) => *id,
            _ => return Err("expected a stream".into()),
        };
        self.open.get_mut(&id).ok_or_else(|| "stream is closed".into())
    }

    pub(super) fn write_bit(&mut self, bit: &Value, output: &Value) -> Result<Value, String> {
        let Value::Character(c @ ('0' | '1')) = bit else { return Err("wrb expects a bit".into()) };
        let id = match output { Value::Stream(id) => *id, _ => STDOUT };
        let capture = self.repl_active && matches!(id, STDOUT | STDERR);
        let stream = self.stream(output, STDOUT)?;
        if !matches!(stream.port, Port::Output(_) | Port::Stdout | Port::Stderr) {
            return Err("expected an output stream".into());
        }
        let byte = (stream.byte << 1) | u8::from(*c == '1');
        if stream.bits == 7 {
            if !capture {
                let mut writer = stream.writer()?;
                writer.write_all(&[byte]).and_then(|_| writer.flush()).map_err(|e| e.to_string())?;
            }
            stream.bits = 0;
            stream.byte = 0;
            if capture { self.pending.push((id, vec![byte])); }
        } else {
            stream.bits += 1;
            stream.byte = byte;
        }
        Ok(bit.clone())
    }

    pub(super) fn write_text(&mut self, text: &str, output: &Value) -> Result<(), String> {
        let id = match output { Value::Stream(id) => *id, _ => STDOUT };
        let capture = self.repl_active && matches!(id, STDOUT | STDERR);
        let stream = self.stream(output, STDOUT)?;
        let mut trailing = stream.byte;
        let bytes = if stream.bits == 0 {
            Cow::Borrowed(text.as_bytes())
        } else {
            // Append whole UTF-8 bytes after any pending bits in this stream.
            let bits = stream.bits;
            let mask = (1 << bits) - 1;
            Cow::Owned(text.bytes().map(|byte| {
                let full = (trailing << (8 - bits)) | (byte >> bits);
                trailing = byte & mask;
                full
            }).collect())
        };
        if capture {
            let bytes = bytes.into_owned();
            stream.byte = trailing;
            if !bytes.is_empty() { self.pending.push((id, bytes)); }
        } else {
            let mut writer = stream.writer()?;
            writer.write_all(&bytes).and_then(|_| writer.flush()).map_err(|error| error.to_string())?;
            drop(writer);
            stream.byte = trailing;
        }
        Ok(())
    }

    // Preserve incomplete UTF-8 between primitive bit writes. Bel receives text
    // before any terminal write; it owns output framing and transcript state.
    pub(super) fn repl_chunks(&mut self, finish: bool) -> Vec<(u32, String)> {
        let mut chunks = Vec::new();
        for (stream, bytes) in std::mem::take(&mut self.pending) {
            if stream != self.utf8_stream && !self.utf8.is_empty() {
                chunks.push((self.utf8_stream, String::from_utf8_lossy(&self.utf8).into_owned()));
                self.utf8.clear();
            }
            self.utf8_stream = stream;
            self.utf8.extend(bytes);
            loop {
                match std::str::from_utf8(&self.utf8) {
                    Ok(text) => {
                        if !text.is_empty() { chunks.push((stream, text.to_owned())); }
                        self.utf8.clear();
                        break;
                    }
                    Err(error) => {
                        let valid = error.valid_up_to();
                        if valid > 0 {
                            chunks.push((stream, String::from_utf8_lossy(&self.utf8[..valid]).into_owned()));
                            self.utf8.drain(..valid);
                        }
                        if let Some(length) = error.error_len() {
                            chunks.push((stream, "�".into()));
                            self.utf8.drain(..length);
                        } else { break; }
                    }
                }
            }
        }
        if finish && !self.utf8.is_empty() {
            chunks.push((self.utf8_stream, String::from_utf8_lossy(&self.utf8).into_owned()));
            self.utf8.clear();
        }
        chunks
    }

    pub(super) fn wait_for_input(&mut self, input: &Value) -> Result<(), String> {
        let stream = self.stream(input, STDIN)?;
        if matches!(stream.read_mode, ReadMode::Lines(_)) {
            return Err("input stream is already in line mode".into());
        }
        let fd = match &stream.port {
            Port::Stdin => 0,
            Port::Input(file, _) => raw_fd(file),
            _ => return Err("expected an input stream".into()),
        };
        loop {
            match ready(fd, -1) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                result => return result.map_err(|error| error.to_string()),
            }
        }
    }

    pub(super) fn read_line(&mut self, input: &Value) -> Result<Value, String> {
        self.read_line_until(input, None, None)
    }

    pub(super) fn read_line_until(
        &mut self, input: &Value, deadline: Option<Instant>, trace: Option<&super::trace::Trace>,
    ) -> Result<Value, String> {
        let stream = self.stream(input, STDIN)?;
        if !matches!(stream.port, Port::Stdin | Port::Input(..)) {
            return Err("expected an input stream".into());
        }
        match stream.read_mode {
            ReadMode::Bits => return Err("input stream is already in bit mode".into()),
            ReadMode::Unused => {
                stream.read_mode = ReadMode::Lines(Box::new(LineBuffer {
                    bytes: [0; 8192],
                    unread: 0..0,
                    partial: Vec::new(),
                }));
            }
            ReadMode::Lines(_) => {}
        }
        let ReadMode::Lines(buffer) = &mut stream.read_mode else { unreachable!() };

        loop {
            let unread = &buffer.bytes[buffer.unread.clone()];
            if let Some(newline) = unread.iter().position(|&byte| byte == b'\n') {
                let mut frame = std::mem::take(&mut buffer.partial);
                frame.extend_from_slice(&unread[..=newline]);
                buffer.unread.start += newline + 1;
                let text = std::str::from_utf8(&frame).map_err(|_| "invalid UTF-8 input line")?;
                return Ok(text_value(text));
            }
            buffer.partial.extend_from_slice(unread);
            buffer.unread = 0..0;
            let timeout = match deadline {
                None => -1,
                Some(deadline) => match deadline.checked_duration_since(Instant::now()) {
                    Some(remaining) if !remaining.is_zero() =>
                        remaining.as_millis().saturating_add(1).min(i32::MAX as u128) as i32,
                    _ => return Ok(symbol("timeout")),
                },
            };
            let read = match &mut stream.port {
                Port::Stdin => stdin_read(&mut buffer.bytes, timeout),
                Port::Input(file, true) => file.read(&mut buffer.bytes),
                Port::Input(file, false) => {
                    let span = trace.and_then(|trace| trace.begin("io/wait-readable"));
                    let ready = ready(raw_fd(file), timeout);
                    let status = match &ready {
                        Ok(()) => "ready",
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => "timeout",
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => "interrupted",
                        Err(_) => "error",
                    };
                    super::trace::finish(span, status);
                    ready.and_then(|_| file.read(&mut buffer.bytes))
                },
                _ => unreachable!(),
            };
            match read {
                Ok(0) if buffer.partial.is_empty() => return Ok(Value::Nil),
                Ok(0) => {
                    buffer.partial.clear();
                    return Err("truncated input line at EOF".into());
                }
                Ok(bytes) => buffer.unread = 0..bytes,
                Err(error) if matches!(error.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock) => continue,
                Err(error) => return Err(error.to_string()),
            }
        }
    }

    // Bel still owns open/close. A failed decode must leave the original
    // bytes for rdc, including its handling of incomplete characters at EOF.
    pub(super) fn try_read_text(&mut self, input: &Value) -> Result<Option<String>, String> {
        use std::io::Seek;
        let Value::Stream(id) = input else { return Ok(None) };
        let Some(stream) = self.open.get_mut(id) else { return Ok(None) };
        if !matches!(stream.read_mode, ReadMode::Unused) { return Ok(None); }
        let Port::Input(file, true) = &mut stream.port else { return Ok(None) };
        let Ok(start) = file.stream_position() else { return Ok(None) };
        let mut text = String::new();
        if file.read_to_string(&mut text).is_err() {
            file.seek(io::SeekFrom::Start(start)).map_err(|e| e.to_string())?;
            return Ok(None);
        }
        stream.read_mode = ReadMode::Bits;
        Ok(Some(text))
    }

    pub(super) fn read_bit(&mut self, input: &Value) -> Result<Value, String> {
        let stream = self.stream(input, STDIN)?;
        if matches!(stream.read_mode, ReadMode::Lines(_)) {
            return Err("input stream is already in line mode".into());
        }
        if stream.bits == 0 {
            let mut buf = [0];
            let read = match &mut stream.port {
                Port::Input(file, true) => file.read(&mut buf),
                Port::Input(file, false) => read_ready(file, &mut buf),
                Port::Stdin => stdin_read(&mut buf, 0),
                _ => return Err("expected an input stream".into()),
            };
            if read.is_ok() {
                stream.read_mode = ReadMode::Bits;
            }
            match read {
                Ok(0) => return Ok(symbol("eof")),
                Ok(_) => { stream.byte = buf[0]; stream.bits = 8; }
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => return Ok(Value::Nil),
                Err(e) => return Err(e.to_string()),
            }
        }
        stream.bits -= 1;
        Ok(Value::Character(if stream.byte & (1 << stream.bits) == 0 { '0' } else { '1' }))
    }
}

impl Stream {
    fn writer(&mut self) -> Result<Box<dyn Write + '_>, String> {
        match &mut self.port {
            Port::Output(file) => Ok(Box::new(file)),
            Port::Stdout => Ok(Box::new(io::stdout().lock())),
            Port::Stderr => Ok(Box::new(io::stderr().lock())),
            _ => Err("expected an output stream".into()),
        }
    }
}

#[cfg(any(unix, target_os = "wasi"))]
fn ready(fd: i32, timeout: i32) -> io::Result<()> {
    #[repr(C)]
    struct PollFd { fd: i32, events: i16, revents: i16 }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "wasi"))]
    type Count = u32;
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "wasi")))]
    type Count = usize;
    extern "C" { fn poll(fds: *mut PollFd, n: Count, timeout: i32) -> i32; }
    let mut p = PollFd { fd, events: 1, revents: 0 };
    // poll writes only to this single pollfd, for the duration of the call.
    match unsafe { poll(&mut p, 1, timeout) } {
        -1 => Err(io::Error::last_os_error()),
        0 => Err(io::ErrorKind::WouldBlock.into()),
        _ => Ok(()),
    }
}

#[cfg(any(unix, target_os = "wasi"))]
fn raw_fd(file: &File) -> i32 {
    #[cfg(unix)] use std::os::fd::AsRawFd;
    #[cfg(target_os = "wasi")] use std::os::wasi::io::AsRawFd;
    file.as_raw_fd()
}

#[cfg(any(unix, target_os = "wasi"))]
fn read_ready(file: &mut File, buf: &mut [u8; 1]) -> io::Result<usize> {
    ready(raw_fd(file), 0)?;
    file.read(buf)
}

#[cfg(any(unix, target_os = "wasi"))]
fn stdin_read(buf: &mut [u8], timeout: i32) -> io::Result<usize> {
    ready(0, timeout)?;
    extern "C" { fn read(fd: i32, data: *mut std::ffi::c_void, size: usize) -> isize; }
    // Read at most the given slice length after polling.
    match unsafe { read(0, buf.as_mut_ptr().cast(), buf.len()) } {
        -1 => Err(io::Error::last_os_error()),
        n => Ok(n as usize),
    }
}

pub(super) fn physical_characters() -> &'static std::collections::BTreeSet<char> {
    static CHARS: std::sync::OnceLock<std::collections::BTreeSet<char>> = std::sync::OnceLock::new();
    CHARS.get_or_init(|| (0..=255).map(|n| char::from(n as u8))
        .chain(include_str!("../../areas/rbel/bel.rbel.md").chars()).collect())
}

// Supply an implicit UTF-8 mapping only for the intact standard table.  The
// public list remains authoritative after any change, including edits inside
// entries. This avoids allocating a list containing every Unicode scalar.
pub(super) fn standard_characters_intact(mut table: Value) -> bool {
    use std::sync::OnceLock;
    static EXPECTED: OnceLock<Vec<(char, String)>> = OnceLock::new();
    let expected = EXPECTED.get_or_init(|| {
        physical_characters().iter().copied().map(|c| {
            let bits = c.to_string().bytes().flat_map(|byte| (0..8).rev().map(move |shift|
                if byte & (1 << shift) == 0 { '0' } else { '1' })).collect();
            (c, bits)
        }).collect()
    });
    for (character, bits) in expected {
        let Value::Pair(link) = table else { return false };
        let (entry, rest) = link.borrow().clone();
        let Value::Pair(entry) = entry else { return false };
        let (actual, mut actual_bits) = entry.borrow().clone();
        if !matches!(actual, Value::Character(c) if c == *character) { return false }
        for bit in bits.chars() {
            let Value::Pair(cell) = actual_bits else { return false };
            let (actual_bit, tail) = cell.borrow().clone();
            if !matches!(actual_bit, Value::Character(c) if c == bit) { return false }
            actual_bits = tail;
        }
        if !matches!(actual_bits, Value::Nil) { return false }
        table = rest;
    }
    matches!(table, Value::Nil)
}

// The primitive returns an entry in a one-element list, or nil on a miss.
// `decode` only accepts complete scalar UTF-8 sequences; partial sequences are
// left in Bel's existing nonblocking bit buffer. Surrogates have no UTF-8 form.
pub(super) fn unicode_stream_entry(operation: &Value, input: &Value, chars: &Value) -> Result<Value, String> {
    let Value::Symbol(operation) = operation else { return Err("invalid Unicode stream operation".into()) };
    let (character, bits) = match operation.as_ref() {
        "encode" => {
            let Value::Character(character) = input else { return Ok(Value::Nil) };
            let bits = character.to_string().bytes().flat_map(|byte| (0..8).rev().map(move |shift|
                if byte & (1 << shift) == 0 { '0' } else { '1' })).collect::<String>();
            (*character, bits)
        }
        "decode" => {
            let mut bits = String::new();
            let mut cursor = input.clone();
            while let Value::Pair(pair) = cursor {
                let (bit, rest) = pair.borrow().clone();
                match bit { Value::Character(c @ ('0' | '1')) => bits.push(c), _ => return Ok(Value::Nil) }
                if bits.len() > 32 { return Ok(Value::Nil) }
                cursor = rest;
            }
            if !matches!(cursor, Value::Nil) || bits.is_empty() || bits.len() % 8 != 0 { return Ok(Value::Nil) }
            let bytes: Vec<_> = bits.as_bytes().chunks(8).map(|chunk| chunk.iter().fold(0u8, |n, bit| (n << 1) | (bit - b'0'))).collect();
            let Ok(text) = std::str::from_utf8(&bytes) else { return Ok(Value::Nil) };
            let mut text = text.chars();
            let Some(character) = text.next() else { return Ok(Value::Nil) };
            if text.next().is_some() { return Ok(Value::Nil) }
            (character, bits)
        }
        _ => return Err("invalid Unicode stream operation".into()),
    };
    if !standard_characters_intact(chars.clone()) { return Ok(Value::Nil) }
    Ok(Value::pair(Value::pair(Value::Character(character), text_value(&bits)), Value::Nil))
}

pub(super) fn characters() -> Value {
    // Latin-1 covers the reference reader's syntax (including broken bar).
    // Include other characters present in the bundled guide as well.
    Value::list(physical_characters().iter().copied().map(|c| {
        let bits: String = c.to_string().bytes().flat_map(|b| (0..8).rev().map(move |shift|
            if b & (1 << shift) == 0 { '0' } else { '1' })).collect();
        Value::pair(Value::Character(c), text_value(&bits))
    }), Value::Nil)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_stream_entries_preserve_standard_and_custom_tables() {
        use super::super::eval::{identical, proper_list};
        let chars = characters();
        let encoded = unicode_stream_entry(&symbol("encode"), &Value::Character('😀'), &chars).unwrap();
        let entry = proper_list(encoded).unwrap().remove(0);
        let Value::Pair(pair) = entry else { panic!("expected entry") };
        let (character, bits) = pair.borrow().clone();
        assert!(identical(&character, &Value::Character('😀')));
        let decoded = unicode_stream_entry(&symbol("decode"), &bits, &chars).unwrap();
        let Value::Pair(decoded) = proper_list(decoded).unwrap().remove(0) else { panic!("expected entry") };
        assert!(identical(&decoded.borrow().0, &character));
        let partial = text_value("11110000");
        assert!(matches!(unicode_stream_entry(&symbol("decode"), &partial, &chars).unwrap(), Value::Nil));
        let invalid = text_value("11111111");
        assert!(matches!(unicode_stream_entry(&symbol("decode"), &invalid, &chars).unwrap(), Value::Nil));
        let Value::Pair(root) = &chars else { panic!("expected table") };
        let Value::Pair(entry) = root.borrow().0.clone() else { panic!("expected first row") };
        entry.borrow_mut().1 = text_value("11111111");
        assert!(matches!(unicode_stream_entry(&symbol("encode"), &Value::Character('😀'), &chars).unwrap(), Value::Nil));
        assert!(matches!(unicode_stream_entry(&symbol("decode"), &bits, &chars).unwrap(), Value::Nil));
    }

    #[test]
    fn bel_character_stream_round_trips_supplementary_and_respects_custom_table() {
        use super::super::eval::{identical, list, Evaluator};
        fn public_call(e: &mut Evaluator, name: &str, args: Vec<Value>) -> Result<Value, String> {
            e.evaluate_bel(list(std::iter::once(symbol(name)).chain(args.into_iter().map(|v| list([symbol("quote"), v])))))
        }
        let path = std::env::temp_dir().join(format!("rbel-unicode-stream-{}", std::process::id()));
        let path_text = text_value(path.to_str().unwrap());
        let mut e = Evaluator::for_stdin_document().unwrap();
        let output = public_call(&mut e, "open", vec![path_text.clone(), symbol("out")]).unwrap();
        let characters = ['\u{4e00}', '😀', '\u{10ffff}'];
        for character in characters {
            public_call(&mut e, "prc", vec![Value::Character(character), output.clone()]).unwrap();
        }
        public_call(&mut e, "close", vec![output]).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), characters.iter().collect::<String>().as_bytes());
        let input = public_call(&mut e, "open", vec![path_text, symbol("in")]).unwrap();
        for character in characters {
            let got = public_call(&mut e, "rdc", vec![input.clone()]).unwrap();
            assert!(identical(&got, &Value::Character(character)));
        }
        public_call(&mut e, "close", vec![input]).unwrap();
        std::fs::remove_file(path).unwrap();

        let path = std::env::temp_dir().join(format!("rbel-unicode-custom-{}", std::process::id()));
        e.evaluate_bel(super::super::Reader::new("(set chars nil)").read_one().unwrap()).unwrap();
        let output = public_call(&mut e, "open", vec![text_value(path.to_str().unwrap()), symbol("out")]).unwrap();
        assert!(public_call(&mut e, "prc", vec![Value::Character('😀'), output.clone()]).is_err());
        public_call(&mut e, "close", vec![output]).unwrap();
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn unicode_stream_fallback_respects_rebound_public_lookups() {
        use super::super::{eval::Evaluator, Reader};
        let output = std::env::temp_dir().join(format!("rbel-unicode-rebound-out-{}", std::process::id()));
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let source = format!("(let s (open \"{}\" 'out) (set get (fn args nil)) (let value (ccc (fn (escape) (dyn err (fn (message) (escape 'caught)) (do (prc \\a s) 'unexpected)))) (close s) value))", output.display());
        let result = evaluator.evaluate_bel(Reader::new(&source).read_one().unwrap()).unwrap();
        assert!(super::super::eval::identical(&result, &symbol("caught")), "rebound get must invoke the error handler");
        drop(evaluator);
        assert_eq!(std::fs::read(&output).unwrap(), b"");
        std::fs::remove_file(&output).unwrap();

        let input = std::env::temp_dir().join(format!("rbel-unicode-rebound-in-{}", std::process::id()));
        std::fs::write(&input, b"").unwrap();
        let mut control = Evaluator::for_stdin_document().unwrap();
        let source = format!("(let s (open \"{}\" 'in) (set bbuf (list (cons s \"10000110\"))) (rdc s))", input.display());
        let result = control.evaluate_bel(Reader::new(&source).read_one().unwrap()).unwrap();
        assert!(matches!(result, Value::Character('a')), "the buffered bits must decode with canonical gets");
        drop(control);
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let source = format!("(let s (open \"{}\" 'in) (set bbuf (list (cons s \"10000110\"))) (set gets (fn args nil)) (bitc s))", input.display());
        let result = evaluator.evaluate_bel(Reader::new(&source).read_one().unwrap()).unwrap();
        assert!(super::super::eval::identical(&result, &symbol("eof")), "rebound gets must not decode an implicit Unicode mapping");
        drop(evaluator);
        std::fs::remove_file(&input).unwrap();

    }

    #[test]
    fn pending_capability_cannot_be_started_from_bel_with_a_forged_stack() {
        use super::super::{eval::Evaluator, Reader};
        let mut e = Evaluator::for_stdin_document().unwrap();
        let source = "(dyn some (fn args nil) (apply '(lit prim rbel/fast-library) (list 'character-pending-start get (list (rbel/char-from-codepoint (rbel/integer/from-text \"128676\")) chars) nil globe)))";
        let result = e.evaluate_bel(Reader::new(source).read_one().unwrap());
        assert!(result.is_err() || matches!(result, Ok(Value::Nil)), "Bel code obtained a pending token using a fabricated stack");
    }

    #[test]
    fn concurrent_character_lookup_while_other_thread_is_runnable() {
        use super::super::{eval::Evaluator, Reader};
        let mut e = Evaluator::for_stdin_document().unwrap();
        let source = "(do (set character-test-gate nil) (thread (while (no character-test-gate) nil)) (set character-test-result (get (rbel/char-from-codepoint (rbel/integer/from-text \"128677\")) chars)) (set character-test-gate t) character-test-result)";
        e.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        // The scheduler returns the value of the last thread to finish, so
        // inspect the value recorded by the thread that performed the lookup.
        let result = e.evaluate_bel(symbol("character-test-result")).unwrap();
        assert!(matches!(result, Value::Pair(_)), "lookup while another thread runs returned nil");
    }

    #[test]
    fn simultaneous_distinct_character_lookups_both_return_rows() {
        use super::super::{eval::Evaluator, Reader};
        let mut e = Evaluator::for_stdin_document().unwrap();
        let source = "(do (set char-done-a nil char-done-b nil) (thread (do (set char-result-a (get (rbel/char-from-codepoint (rbel/integer/from-text \"128679\")) chars)) (set char-done-a t))) (thread (do (set char-result-b (get (rbel/char-from-codepoint (rbel/integer/from-text \"128680\")) chars)) (set char-done-b t))) (while (or (no char-done-a) (no char-done-b)) nil) nil)";
        e.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        for name in ["char-result-a", "char-result-b"] {
            assert!(matches!(e.evaluate_bel(symbol(name)).unwrap(), Value::Pair(_)), "{name} was nil");
        }
    }

    #[test]
    fn nested_aliased_character_lookup_reuses_row() {
        use super::super::{eval::{identical, Evaluator}, Reader};
        let mut e = Evaluator::for_stdin_document().unwrap();
        let run = |e: &mut Evaluator, source: &str| e.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        run(&mut e, "(set character-get-alias get)");
        run(&mut e, "(def character-nested-lookup (key table) (character-get-alias key table))");
        let source = "(character-nested-lookup (rbel/char-from-codepoint (rbel/integer/from-text \"128678\")) chars)";
        let first = run(&mut e, source);
        assert!(matches!(first, Value::Pair(_)), "nested alias returned nil");
        assert!(identical(&first, &run(&mut e, source)));
    }

    #[test]
    fn direct_and_aliased_character_table_lookup_materialize() {
        use super::super::{eval::Evaluator, Reader};
        let run = |e: &mut Evaluator, source: &str| e.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        let mut direct = Evaluator::for_stdin_document().unwrap();
        assert!(matches!(run(&mut direct, "(get (rbel/char-from-codepoint (rbel/integer/from-text \"128640\")) chars)"), Value::Pair(_)));
        let mut alias = Evaluator::for_stdin_document().unwrap();
        run(&mut alias, "(set character-table-alias chars character-get-alias get)");
        assert!(matches!(run(&mut alias, "(character-get-alias (rbel/char-from-codepoint (rbel/integer/from-text \"128641\")) character-table-alias)"), Value::Pair(_)));
    }

    #[test]
    fn cached_row_key_mutation_and_dynamic_bindings_are_observed() {
        use super::super::{eval::{identical, Evaluator}, Reader};
        let run = |e: &mut Evaluator, source: &str| e.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        let mut e = Evaluator::for_stdin_document().unwrap();
        let unrelated = run(&mut e, "(dyn completely-unrelated-name 'value (get (rbel/char-from-codepoint (rbel/integer/from-text \"128672\")) chars))");
        assert!(matches!(unrelated, Value::Pair(_)));
        let modified = run(&mut e, "(let c (rbel/char-from-codepoint (rbel/integer/from-text \"128673\")) (let row (get c chars) (let replacement (rbel/char-from-codepoint (rbel/integer/from-text \"128674\")) (do (xar row replacement) (and (no (get c chars)) (id row (get replacement chars)))))))");
        assert!(identical(&modified, &symbol("t")));
        let denied = run(&mut e, "(let c (rbel/char-from-codepoint (rbel/integer/from-text \"128675\")) (dyn some (fn args nil) (get c chars)))");
        assert!(matches!(denied, Value::Nil), "a dynamic change to some must remain live");
    }

    #[test]
    fn fresh_reader_and_edited_cached_bits_use_same_entry() {
        use super::super::{eval::{identical, Evaluator}, Reader};
        let path = std::env::temp_dir().join(format!("rbel-unicode-fresh-reader-{}", std::process::id()));
        std::fs::write(&path, "😀").unwrap();
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = format!("(let s (open \"{}\" 'in) (rdc s))", path.display());
        let value = e.evaluate_bel(Reader::new(&read).read_one().unwrap()).unwrap();
        assert!(identical(&value, &Value::Character('😀')));
        let write = format!("(let c (rbel/char-from-codepoint (rbel/integer/from-text \"128512\")) (let row (get c chars) (do (xdr row \"11111111\") (let s (open \"{}\" 'out) (prc c s) (close s)))))", path.display());
        e.evaluate_bel(Reader::new(&write).read_one().unwrap()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), [0xff]);
        let value = e.evaluate_bel(Reader::new(&read).read_one().unwrap()).unwrap();
        assert!(identical(&value, &Value::Character('😀')));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn public_character_table_materializes_stable_rows() {
        use super::super::{eval::{identical, Evaluator}, Reader};
        let mut e = Evaluator::for_stdin_document().unwrap();
        for source in [
            "(let c (rbel/char-from-codepoint (rbel/integer/from-text \"19968\")) (let row (get c chars) (and row (id row (get c chars)) (id row (gets (cdr row) chars)))))",
            "(let c (rbel/char-from-codepoint (rbel/integer/from-text \"128512\")) (let row (get c chars) (and row (id row (get c chars)) (id row (gets (cdr row) chars)))))",
            "(let c (rbel/char-from-codepoint (rbel/integer/from-text \"1114111\")) (let row (get c chars) (and row (id row (get c chars)) (id row (gets (cdr row) chars)))))",
            "(let c (rbel/char-from-codepoint (rbel/integer/from-text \"128513\")) (let row (get c chars) (do (xdr row \"11111111\") (and (id row (get c chars)) (id row (gets \"11111111\" chars))))))",
        ] {
            let result = e.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
            assert!(identical(&result, &symbol("t")), "{source}");
        }
    }

    #[test]
    fn utf8_text_continues_pending_bits_and_requires_an_open_output() {
        let path = std::env::temp_dir().join(format!("rbel-text-stream-{}", std::process::id()));
        let mut streams = Streams::default();
        let output = streams.open(path.to_str().unwrap(), &symbol("out")).unwrap();
        streams.write_bit(&Value::Character('1'), &output).unwrap();
        streams.write_text("é", &output).unwrap();
        for _ in 0..7 {
            streams.write_bit(&Value::Character('0'), &output).unwrap();
        }
        streams.close(&output).unwrap();

        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(bytes, [0xe1, 0xd4, 0x80]);
        assert_eq!(streams.write_text("closed", &output).unwrap_err(), "stream is closed");
        assert_eq!(
            streams.write_text("wrong direction", &Value::Stream(STDIN)).unwrap_err(),
            "expected an output stream",
        );
    }
}
