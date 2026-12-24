//! Experimental WASI embedding ABI for text lists and JSON host calls.
use super::{document_repl, eval, json, RbelHost, Value};
use std::cell::{Cell, RefCell};

thread_local! {
    static TEXT_RESULTS: Cell<bool> = const { Cell::new(false) };
    static TEXT_CALLS: Cell<bool> = const { Cell::new(false) };
    static TEXT_SOURCES: Cell<bool> = const { Cell::new(false) };
    static REUSE_EVALUATOR: Cell<bool> = const { Cell::new(false) };
    // Keep an oversized successful evaluation until the host copies it.
    // Re-evaluating to size the buffer could repeat a committed operation.
    static LARGE_RESULT: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
    static SESSION: RefCell<Option<RbelHost>> = const { RefCell::new(None) };
}

#[link(wasm_import_module = "rbel_host")]
extern "C" {
    #[link_name = "call"]
    fn imported_call(name: *const u8, name_len: usize, request: *const u8, request_len: usize,
            response: *mut u8, response_cap: usize) -> i32;
}

// Use the evalList format for text arguments. A leading '(' cannot start
// JSON. Here nil is an empty text field, not a missing value.
fn text_arguments(request: Value) -> Result<Vec<u8>, String> {
    let mut bytes = vec![b'('];
    for item in eval::proper_list(request)? {
        let text = document_repl::bel_text(item)?;
        bytes.push(b's');
        bytes.extend_from_slice(&(text.len() as u32).to_le_bytes());
        bytes.extend_from_slice(text.as_bytes());
    }
    bytes.push(b')');
    Ok(bytes)
}

// Host replies use the same length-prefixed fields as rbel_eval_texts.
// No bytes means no result. A single string has an 's' prefix.
fn text_reply(bytes: &[u8]) -> Result<Value, String> {
    match bytes {
        [] => Ok(Value::Nil),
        [b's', text @ ..] => Ok(eval::text_value(std::str::from_utf8(text)
            .map_err(|_| "host returned invalid UTF-8")?)),
        [b'(', fields @ ..] => {
            let mut fields = fields;
            let mut values = Vec::new();
            while !fields.is_empty() {
                values.push(eval::text_value(read_text(&mut fields)?));
            }
            Ok(eval::list(values))
        }
        _ => Err("invalid host text reply".into()),
    }
}

// Older hosts only recognize JSON and text lists. Opt in separately from
// source reads so a browser that only supports those keeps its existing ABI.
#[no_mangle]
pub extern "C" fn rbel_enable_text_calls() {
    TEXT_CALLS.with(|enabled| enabled.set(true));
}

pub(super) fn call(name: &str, request: Value) -> Result<Value, String> {
    let texts = matches!(&request, Value::Pair(pair)
        if super::RbelValue(pair.borrow().0.clone()).is_text());
    let scalar = TEXT_CALLS.with(Cell::get) && super::RbelValue(request.clone()).is_text();
    let encoded = if scalar {
        format!("s{}", document_repl::bel_text(request)?).into_bytes()
    } else if texts {
        text_arguments(request)?
    } else {
        let value = json::request(&eval::list([eval::symbol("encode"), request]))?;
        document_repl::bel_text(value)?.into_bytes()
    };
    let response = exchange(name, &encoded)?;
    // Scalar null (including a source directory) stays distinct from empty
    // text, which has an s prefix. Text lists use nil for no result.
    if scalar && response.is_empty() {
        return Ok(eval::symbol("null"));
    }
    // A scalar request can still return arbitrary JSON. Only text replies
    // start with an unquoted s.
    if texts || (scalar && response.starts_with(b"s")) {
        return text_reply(&response).map_err(|error| format!("host capability {name}: {error}"));
    }
    let text = std::str::from_utf8(&response).map_err(|_| "host returned invalid UTF-8")?;
    json::request(&eval::list([eval::symbol("decode"), eval::text_value(text)]))
        .map_err(|error| format!("host capability {name} returned invalid JSON: {error}"))
}

// A host opts in before loading its first document. Older clients still send JSON.
// The single-text prefix distinguishes an empty file from a directory (no bytes).
#[no_mangle]
pub extern "C" fn rbel_enable_text_sources() {
    TEXT_SOURCES.with(|enabled| enabled.set(true));
}

pub(super) fn text_sources_enabled() -> bool {
    TEXT_SOURCES.with(Cell::get)
}

pub(super) fn read_source(key: &str) -> Result<Option<String>, String> {
    let response = exchange("read-source", format!("s{key}").as_bytes())?;
    match response.as_slice() {
        [] => Ok(None),
        [b's', text @ ..] => Ok(Some(std::str::from_utf8(text).map_err(|_| "invalid UTF-8 source")?.to_owned())),
        _ => Err("invalid source reply".into()),
    }
}

fn exchange(name: &str, encoded: &[u8]) -> Result<Vec<u8>, String> {
    let mut response = vec![0_u8; 1_048_576];
    let mut n = unsafe { imported_call(name.as_ptr(), name.len(), encoded.as_ptr(), encoded.len(),
                          response.as_mut_ptr(), response.len()) };
    // A positive length beyond capacity reserves the completed response.
    // A null request copies it without executing the capability twice.
    if n > response.len() as i32 {
        response.resize(n as usize, 0);
        n = unsafe { imported_call(std::ptr::null(), 0, std::ptr::null(), 0,
                                   response.as_mut_ptr(), response.len()) };
    }
    if n == i32::MIN { return Err("host response too large".into()); }
    let length = n.unsigned_abs() as usize;
    if length > response.len() { return Err("host response too large".into()); }
    response.truncate(length);
    if n < 0 {
        let text = std::str::from_utf8(&response).map_err(|_| "host returned invalid UTF-8")?;
        return Err(format!("host capability {name}: {text}"));
    }
    Ok(response)
}

#[no_mangle]
pub extern "C" fn rbel_alloc(size: usize) -> *mut u8 {
    let buffer = vec![0_u8; size].into_boxed_slice();
    Box::into_raw(buffer) as *mut u8
}

#[no_mangle]
pub unsafe extern "C" fn rbel_free(pointer: *mut u8, size: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer, size)));
}

#[no_mangle]
pub extern "C" fn rbel_enable_reuse() {
    REUSE_EVALUATOR.with(|reuse| reuse.set(true));
}

fn new_session() -> Result<RbelHost, String> {
    let mut host = RbelHost::new()?;
    host.use_source_capability()?;
    Ok(host)
}

fn with_evaluator<T>(call: impl FnOnce(&mut RbelHost) -> Result<T, String>) -> Result<T, String> {
    if !REUSE_EVALUATOR.with(Cell::get) {
        return call(&mut new_session()?);
    }
    SESSION.with(|session| {
        let mut session = session.try_borrow_mut().map_err(|_| "RBel evaluator session is already running")?;
        match &mut *session {
            Some(host) => call(host),
            empty @ None => call(empty.insert(new_session()?)),
        }
    })
}

// Load an entry from the host's read-source directory into the same session
// used by rbel_eval and rbel_eval_text. The document loader owns nested paths.
#[no_mangle]
pub unsafe extern "C" fn rbel_load(input: *const u8, size: usize,
                                    output: *mut u8, capacity: usize) -> i32 {
    let result = with_evaluator(|host| {
        let entry = std::str::from_utf8(std::slice::from_raw_parts(input, size))
            .map_err(|_| "invalid UTF-8 source path")?;
        host.load_document(std::path::Path::new(entry))?;
        // A successful text load only acknowledges completion.
        Ok(if text_sources_enabled() { String::new() } else { "null".into() })
    });
    write_result(result, output, capacity)
}

// Older clients parse all evaluation results as JSON. Opt in separately
// from capability calls, which travel in the opposite direction.
#[no_mangle]
pub extern "C" fn rbel_enable_text_results() {
    TEXT_RESULTS.with(|enabled| enabled.set(true));
}

fn evaluation_result(value: super::RbelValue) -> Result<String, String> {
    if TEXT_RESULTS.with(Cell::get) && value.is_text() {
        // An unquoted s cannot start JSON. A lone s represents empty text.
        Ok(format!("s{}", value.as_text()?))
    } else {
        value.to_json()
    }
}

#[no_mangle]
pub unsafe extern "C" fn rbel_eval(input: *const u8, size: usize,
                                    output: *mut u8, capacity: usize) -> i32 {
    let source = match std::str::from_utf8(std::slice::from_raw_parts(input, size)) {
        Ok(source) => source, Err(_) => return i32::MIN,
    };
    let result = with_evaluator(|host| evaluation_result(host.eval_value(source)?));
    transfer(result.map(String::into_bytes), output, capacity)
}

// Retain a completed result once, even if the caller needs a larger buffer.
unsafe fn transfer(result: Result<Vec<u8>, String>, output: *mut u8, capacity: usize) -> i32 {
    LARGE_RESULT.with(|slot| slot.take());
    match result {
        Err(error) => write_result(Err(error), output, capacity),
        Ok(bytes) if bytes.len() > capacity => {
            if REUSE_EVALUATOR.with(Cell::get) {
                LARGE_RESULT.with(|slot| slot.replace(Some(bytes)));
            }
            i32::MIN
        }
        Ok(bytes) => {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, bytes.len());
            bytes.len() as i32
        }
    }
}

// Return the byte length and transfer ownership of the allocation to the
// caller, who releases it with rbel_free. Return zero for other overflows.
#[no_mangle]
pub unsafe extern "C" fn rbel_take_large_result(pointer: *mut *mut u8) -> usize {
    let Some(bytes) = LARGE_RESULT.with(|slot| slot.take()) else { return 0; };
    let bytes = bytes.into_boxed_slice();
    let size = bytes.len();
    pointer.write_unaligned(Box::into_raw(bytes) as *mut u8);
    size
}

// Input holds the UTF-8 receiver source followed by the UTF-8 text argument.
#[no_mangle]
pub unsafe extern "C" fn rbel_eval_text(input: *const u8, size: usize,
                                         output: *mut u8, capacity: usize, receiver_size: usize) -> i32 {
    let result = (|| {
        let (receiver, text) = std::slice::from_raw_parts(input, size)
            .split_at_checked(receiver_size).ok_or("invalid text receiver length")?;
        let receiver = std::str::from_utf8(receiver).map_err(|_| "text receiver is not UTF-8")?;
        let text = std::str::from_utf8(text).map_err(|_| "text argument is not UTF-8")?;
        with_evaluator(|host| evaluation_result(host.eval_text_value(receiver, text)?))
    })();
    transfer(result.map(String::into_bytes), output, capacity)
}

unsafe fn write_result(result: Result<String, String>, output: *mut u8, capacity: usize) -> i32 {
    let (is_error, text) = match result { Ok(value) => (false, value), Err(error) => (true, error) };
    if text.len() > capacity || text.len() > i32::MAX as usize { return i32::MIN; }
    std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len());
    if is_error { -(text.len() as i32) } else { text.len() as i32 }
}

fn read_u32(input: &mut &[u8]) -> Result<usize, String> {
    let (head, rest) = input.split_at_checked(4).ok_or("truncated document input")?;
    *input = rest;
    Ok(u32::from_le_bytes(head.try_into().unwrap()) as usize)
}

fn read_text<'a>(input: &mut &'a [u8]) -> Result<&'a str, String> {
    let len = read_u32(input)?;
    let (head, rest) = input.split_at_checked(len).ok_or("truncated document input")?;
    *input = rest;
    std::str::from_utf8(head).map_err(|_| "document input is not UTF-8".into())
}

// Multiple arguments follow the receiver as length-prefixed UTF-8 strings.
// Validate the entire frame before invoking a receiver that may commit a write.
#[no_mangle]
pub unsafe extern "C" fn rbel_eval_texts(input: *const u8, size: usize,
                                          output: *mut u8, capacity: usize, receiver_size: usize) -> i32 {
    let input = std::slice::from_raw_parts(input, size);
    let result = with_evaluator(|host| evaluation_result(apply_texts(host, input, receiver_size)?));
    transfer(result.map(String::into_bytes), output, capacity)
}

fn apply_texts(host: &mut RbelHost, input: &[u8], receiver_size: usize) -> Result<super::RbelValue, String> {
    let (receiver, mut data) = input.split_at_checked(receiver_size).ok_or("invalid text receiver length")?;
    let receiver = std::str::from_utf8(receiver).map_err(|_| "text receiver is not UTF-8")?;
    let mut texts = Vec::new();
    while !data.is_empty() {
        texts.push(read_text(&mut data)?);
    }
    host.eval_text_arguments(receiver, &texts)
}

// Evaluate an expression, or call a receiver when text arguments follow it.
#[no_mangle]
pub unsafe extern "C" fn rbel_eval_list(input: *const u8, size: usize,
                                        output: *mut u8, capacity: usize, receiver_size: usize) -> i32 {
    let input = std::slice::from_raw_parts(input, size);
    let result = with_evaluator(|host| {
        let value = if size == receiver_size {
            host.eval_value(std::str::from_utf8(input).map_err(|_| "invalid UTF-8 expression")?)?
        } else {
            apply_texts(host, input, receiver_size)?
        };
        let mut bytes = Vec::new();
        list_result(&value.0, &mut bytes, 0)?;
        Ok(bytes)
    });
    transfer(result, output, capacity)
}

// The outer value is a list. Inside it, nil represents a missing field.
// Text and symbol names share a length-prefixed UTF-8 representation.
fn list_result(value: &Value, out: &mut Vec<u8>, depth: usize) -> Result<(), String> {
    if depth >= 128 { return Err("list result nested too deeply".into()); }
    let literal = matches!(value, Value::Pair(pair)
        if matches!(&pair.borrow().0, Value::Symbol(tag) if tag.as_ref() == "lit"));
    if literal {
        if depth == 0 { return Err("expected a list result".into()); }
        let integer = super::RbelValue(value.clone()).integer_text()
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|n| n.unsigned_abs() <= 9_007_199_254_740_991)
            .ok_or("expected a JavaScript safe integer")?;
        out.push(b'i');
        out.extend_from_slice(&(integer as f64).to_le_bytes());
        return Ok(());
    }
    if depth > 0 {
        match value {
            Value::Nil => { out.push(b'n'); return Ok(()); }
            Value::Symbol(name) => {
                out.push(b's');
                out.extend_from_slice(&name.len().to_le_bytes());
                out.extend_from_slice(name.as_bytes());
                return Ok(());
            }
            _ => {}
        }
    }

    // Stream character lists straight into Wasm memory, without first
    // collecting a copy of every character in a long message.
    let text = depth > 0 && super::RbelValue(value.clone()).is_text();
    out.push(if text { b's' } else { b'(' });
    let start = out.len();
    if text { out.extend_from_slice(&[0; 4]); }
    let mut cursor = value.clone();
    let mut slow = cursor.clone();
    let mut advance_slow = false;
    while let Value::Pair(cell) = cursor {
        let (head, tail) = cell.borrow().clone();
        if text {
            let Value::Character(ch) = head else { return Err("expected UTF-8 text".into()); };
            out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
        } else {
            list_result(&head, out, depth + 1)?;
        }
        cursor = tail;
        if advance_slow {
            if let Value::Pair(link) = slow { slow = link.borrow().1.clone(); }
        }
        advance_slow = !advance_slow;
        if matches!((&cursor, &slow), (Value::Pair(a), Value::Pair(b)) if std::rc::Rc::ptr_eq(a, b)) {
            return Err("cyclic list result".into());
        }
    }
    if !matches!(cursor, Value::Nil) { return Err("expected a proper list result".into()); }
    if text {
        let bytes = out.len() - start - 4;
        out[start..start + 4].copy_from_slice(&bytes.to_le_bytes());
    } else {
        out.push(b')');
    }
    Ok(())
}

fn read_documents<'a>(input: &mut &'a [u8]) -> Result<Vec<(&'a str, &'a str)>, String> {
    let count = read_u32(input)?;
    if count > 1024 {
        return Err("too many documents".into());
    }
    (0..count).map(|_| Ok((read_text(input)?, read_text(input)?))).collect()
}

fn document_host(documents: Vec<(&str, &str)>) -> Result<RbelHost, String> {
    let mut host = RbelHost::new()?;
    for (name, source) in documents {
        host.load_document_source(std::path::Path::new(name), source)?;
    }
    Ok(host)
}

// Input is a little-endian document count, followed by length-prefixed UTF-8
// document names and contents, then one length-prefixed UTF-8 expression.
#[no_mangle]
pub unsafe extern "C" fn rbel_eval_documents(input: *const u8, size: usize,
                                              output: *mut u8, capacity: usize) -> i32 {
    let result = (|| -> Result<String, String> {
        let mut input = std::slice::from_raw_parts(input, size);
        let documents = read_documents(&mut input)?;
        let expression = read_text(&mut input)?;
        if !input.is_empty() {
            return Err("unexpected trailing document input".into());
        }
        evaluation_result(document_host(documents)?.eval_value(expression)?)
    })();
    write_result(result, output, capacity)
}

// Use the document frame followed by a length-prefixed receiver and raw UTF-8
// text. A successful call replaces the reusable session with this evaluator.
#[no_mangle]
pub unsafe extern "C" fn rbel_eval_documents_text(input: *const u8, size: usize,
                                                   output: *mut u8, capacity: usize) -> i32 {
    let evaluate = || -> Result<(RbelHost, String), String> {
        let mut input = std::slice::from_raw_parts(input, size);
        let documents = read_documents(&mut input)?;
        let receiver = read_text(&mut input)?;
        let text = std::str::from_utf8(input).map_err(|_| "text argument is not UTF-8")?;
        let mut host = document_host(documents)?;
        let result = evaluation_result(host.eval_text_value(receiver, text)?)?;
        Ok((host, result))
    };

    if !REUSE_EVALUATOR.with(Cell::get) {
        return write_result(evaluate().map(|(_, result)| result), output, capacity);
    }
    let result = SESSION.with(|session| {
        let mut session = session.try_borrow_mut().map_err(|_| "RBel evaluator session is already running")?;
        let (host, result) = evaluate()?;
        if result.len() <= capacity && result.len() <= i32::MAX as usize {
            *session = Some(host);
        }
        Ok(result)
    });
    write_result(result, output, capacity)
}

// Spike: keep a single evaluator alive across host turns.
#[no_mangle]
pub extern "C" fn spike_host_new() -> *mut RbelHost {
    match RbelHost::new() {
        Ok(host) => Box::into_raw(Box::new(host)),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn spike_primitive_host_new() -> *mut RbelHost {
    match RbelHost::new() {
        Ok(mut host) => {
            if host.evaluator.enable_spike_async().is_err() { return std::ptr::null_mut(); }
            Box::into_raw(Box::new(host))
        }
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn spike_host_free(host: *mut RbelHost) {
    if !host.is_null() { drop(Box::from_raw(host)); }
}

#[no_mangle]
pub unsafe extern "C" fn spike_host_eval(host: *mut RbelHost, input: *const u8, size: usize,
                                        output: *mut u8, capacity: usize) -> i32 {
    if host.is_null() { return i32::MIN; }
    if (*host).evaluator.spike_suspended.is_some() || (*host).spike_output.is_some() { return i32::MIN; }
    let source = match std::str::from_utf8(std::slice::from_raw_parts(input, size)) {
        Ok(source) => source, Err(_) => return i32::MIN,
    };
    let (failed, result) = match (*host).eval_json(source) {
        Ok(value) => (false, value),
        Err(error) => {
            (*host).evaluator.spike_suspended = None;
            (true, error)
        }
    };
    write_spike_result(host, failed, result, output, capacity)
}

// Resume the saved reference interpreter stack with a decoded JSON value.
#[no_mangle]
pub unsafe extern "C" fn spike_host_resume(host: *mut RbelHost, input: *const u8, size: usize,
                                          output: *mut u8, capacity: usize) -> i32 {
    if host.is_null() || (*host).spike_output.is_some() { return i32::MIN; }
    let source = match std::str::from_utf8(std::slice::from_raw_parts(input, size)) {
        Ok(source) => source, Err(_) => return i32::MIN,
    };
    let mut consumed = false;
    let result = (|| {
        let value = json::request(&eval::list([eval::symbol("decode"), eval::text_value(source)]))?;
        let (_, stack, results, machine) = (*host).evaluator.spike_suspended.take().ok_or("no pending request")?;
        consumed = true;
        let value = (*host).evaluator.runtime_call("mev", vec![stack, Value::pair(value, results), machine])?;
        let encoded = json::request(&eval::list([eval::symbol("encode"), value]))?;
        document_repl::bel_text(encoded)
    })();
    let (failed, text) = match result {
        Ok(value) => (false, value),
        Err(error) => {
            if consumed { (*host).evaluator.spike_suspended = None; }
            (true, error)
        }
    };
    write_spike_result(host, failed, text, output, capacity)
}

// Preserve completed output when the caller needs a larger buffer.
unsafe fn write_spike_result(host: *mut RbelHost, failed: bool, text: String,
                             output: *mut u8, capacity: usize) -> i32 {
    if text.len() > capacity || text.len() > i32::MAX as usize {
        (*host).spike_output = Some((failed, text));
        return i32::MIN;
    }
    std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len());
    if failed { -(text.len() as i32) } else { text.len() as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn spike_host_take_output(host: *mut RbelHost, output: *mut u8, capacity: usize) -> i32 {
    if host.is_null() { return i32::MIN; }
    let Some((failed, text)) = (*host).spike_output.take() else { return i32::MIN; };
    write_spike_result(host, failed, text, output, capacity)
}

#[no_mangle]
pub unsafe extern "C" fn spike_host_pending(host: *const RbelHost) -> i32 {
    if host.is_null() { return -1; }
    i32::from((*host).evaluator.spike_suspended.is_some())
}

// Deliver an asynchronous host failure with the same error prefix as a synchronous call.
#[no_mangle]
pub unsafe extern "C" fn spike_host_resume_error(host: *mut RbelHost, input: *const u8, size: usize,
                                                output: *mut u8, capacity: usize) -> i32 {
    if host.is_null() || (*host).spike_output.is_some() { return i32::MIN; }
    let message = match std::str::from_utf8(std::slice::from_raw_parts(input, size)) {
        Ok(message) => message, Err(_) => return i32::MIN,
    };
    let Some((name, _, _, _)) = &(*host).evaluator.spike_suspended else { return i32::MIN; };
    let host_error = format!("host capability {name}: {message}");
    let formatted = (*host).evaluator.error_text(eval::symbol(&host_error));
    let error = format!("Bel evaluator: {formatted}");
    (*host).evaluator.spike_suspended = None;
    write_spike_result(host, true, error, output, capacity)
}


#[no_mangle]
pub unsafe extern "C" fn spike_host_request_id(host: *const RbelHost) -> u64 {
    if host.is_null() || (*host).evaluator.spike_suspended.is_none() { return 0; }
    (*host).evaluator.spike_request_id
}

// A request identifier prevents an old response from resuming a later request.
#[no_mangle]
pub unsafe extern "C" fn spike_host_resume_checked(host: *mut RbelHost, request_id: u64,
                                                   input: *const u8, size: usize,
                                                   output: *mut u8, capacity: usize) -> i32 {
    if request_id == 0 || spike_host_request_id(host) != request_id { return i32::MIN; }
    spike_host_resume(host, input, size, output, capacity)
}

#[no_mangle]
pub unsafe extern "C" fn spike_host_resume_error_checked(host: *mut RbelHost, request_id: u64,
                                                         input: *const u8, size: usize,
                                                         output: *mut u8, capacity: usize) -> i32 {
    if request_id == 0 || spike_host_request_id(host) != request_id { return i32::MIN; }
    spike_host_resume_error(host, input, size, output, capacity)
}


// Prototype browser adapter for the exact document REPL state machine.
struct BrowserRepl { evaluator: super::eval::Evaluator, state: Value }
thread_local! { static BROWSER_REPL: RefCell<Option<BrowserRepl>> = const { RefCell::new(None) }; }

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"'); out
}

fn browser_view(session: &mut BrowserRepl) -> Result<(String, String), String> {
    let result = session.evaluator.runtime_call("rbel/repl-view", vec![session.state.clone()])?;
    let fields = super::eval::proper_list(result)?;
    let [prompt, editing] = fields.as_slice() else { return Err("invalid REPL view".into()) };
    let bytes = document_repl::editing_bytes(editing.clone())?;
    Ok((document_repl::bel_text(prompt.clone())?, String::from_utf8(bytes).map_err(|_| "invalid UTF-8 input")?))
}

fn browser_event(session: &mut BrowserRepl, kind: &str, data: Value) -> Result<(String, Vec<String>), String> {
    let result = session.evaluator.runtime_call("rbel/repl-event", vec![session.state.clone(), super::eval::symbol(kind), data])?;
    let fields = super::eval::proper_list(result)?;
    let [next, Value::Symbol(action), lines, _echo] = fields.as_slice() else { return Err("invalid REPL event".into()) };
    session.state = next.clone();
    let output = if action.as_ref() == "newline" {
        super::eval::proper_list(lines.clone())?.into_iter().map(document_repl::fragments).collect::<Result<Vec<_>,_>>()?
    } else { Vec::new() };
    Ok((action.to_string(), output))
}

fn browser_init(input: &[u8]) -> Result<(String, String), String> {
    let source = std::str::from_utf8(input).map_err(|_| "invalid UTF-8 source")?;
    let mut host = RbelHost::new()?;
    if let Some(entry) = source.strip_prefix("file\0") {
        host.use_source_capability()?;
        host.load_document(std::path::Path::new(entry))?;
    } else {
        host.load_document_source(std::path::Path::new("page.rbel.md"), source)?;
    }
    let origin = super::source::Source::bundled("repl-start.rbel.md")?;
    let (evaluator, state) = document_repl::prepare(host.evaluator, origin, "```rbel example\n")?;
    let mut session = BrowserRepl { evaluator, state };
    let (prompt, editing) = browser_view(&mut session)?;
    BROWSER_REPL.with(|slot| *slot.borrow_mut() = Some(session));
    Ok((prompt, editing))
}

struct BrowserEvent { action: String, prompt: String, editing: String, lines: Vec<String> }

fn browser_submit(input: &[u8]) -> Result<BrowserEvent, String> {
    let text = std::str::from_utf8(input).map_err(|_| "invalid UTF-8 input")?.replace("\r\n", "\n").replace('\r', "\n");
    BROWSER_REPL.with(|slot| {
        let mut session = slot.try_borrow_mut().map_err(|_| "REPL is busy")?;
        let session = session.as_mut().ok_or("REPL is not initialized")?;
        // Replace the editor buffer through the REPL's own input events.
        while !browser_view(session)?.1.is_empty() { browser_event(session, "backspace", Value::Nil)?; }
        let bytes = super::eval::list(text.bytes().map(|byte| Value::Character(char::from(byte))).collect::<Vec<_>>());
        browser_event(session, "paste", bytes)?;
        let (action, lines) = browser_event(session, "enter", Value::Nil)?;
        let (prompt, editing) = browser_view(session)?;
        Ok(BrowserEvent { action, prompt, editing, lines })
    })
}

// Each field is a little-endian UTF-8 byte count followed by the text.
// Init returns prompt and editing. Submit prepends action and appends each line.
#[no_mangle]
pub unsafe extern "C" fn rbel_document_repl_texts(init: u32, input: *const u8, size: usize, output: *mut u8, capacity: usize) -> i32 {
    let input = std::slice::from_raw_parts(input, size);
    let result = (|| -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        let mut field = |text: String| {
            bytes.extend_from_slice(&(text.len() as u32).to_le_bytes());
            bytes.extend_from_slice(text.as_bytes());
        };
        match init {
            1 => {
                let (prompt, editing) = browser_init(input)?;
                field(prompt);
                field(editing);
            }
            0 => {
                let event = browser_submit(input)?;
                field(event.action);
                field(event.prompt);
                field(event.editing);
                for line in event.lines { field(line); }
            }
            _ => return Err("invalid REPL operation".into()),
        }
        Ok(bytes)
    })();
    transfer(result, output, capacity)
}

// Cached site clients still call the original JSON exports.
#[no_mangle]
pub unsafe extern "C" fn rbel_document_repl_init(input: *const u8, size: usize, output: *mut u8, capacity: usize) -> i32 {
    let result = browser_init(std::slice::from_raw_parts(input, size)).map(|(prompt, editing)| {
        format!("{{\"prompt\":{},\"editing\":{}}}", json_string(&prompt), json_string(&editing))
    });
    write_result(result, output, capacity)
}

#[no_mangle]
pub unsafe extern "C" fn rbel_document_repl_submit(input: *const u8, size: usize, output: *mut u8, capacity: usize) -> i32 {
    let result = browser_submit(std::slice::from_raw_parts(input, size)).map(|BrowserEvent { action, prompt, editing, lines }| {
        format!("{{\"action\":{},\"prompt\":{},\"editing\":{},\"lines\":[{}]}}", json_string(&action), json_string(&prompt), json_string(&editing), lines.iter().map(|v| json_string(v)).collect::<Vec<_>>().join(","))
    });
    write_result(result, output, capacity)
}
