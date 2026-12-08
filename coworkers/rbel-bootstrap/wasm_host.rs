//! Experimental WASI embedding ABI; host calls return a complete JSON response.
use super::{document_repl, eval, json, RbelHost, Value};
use std::cell::{Cell, RefCell};

thread_local! {
    static REUSE_EVALUATOR: Cell<bool> = const { Cell::new(false) };
    static SESSION: RefCell<Option<RbelHost>> = const { RefCell::new(None) };
}

#[link(wasm_import_module = "rbel_host")]
extern "C" {
    #[link_name = "call"]
    fn imported_call(name: *const u8, name_len: usize, request: *const u8, request_len: usize,
            response: *mut u8, response_cap: usize) -> i32;
}

pub(super) fn call(name: &str, request: Value) -> Result<Value, String> {
    let encoded = json::request(&eval::list([eval::symbol("encode"), request]))?;
    let encoded = document_repl::bel_text(encoded)?;
    let mut response = vec![0_u8; 1_048_576];
    let n = unsafe { imported_call(name.as_ptr(), name.len(), encoded.as_ptr(), encoded.len(),
                          response.as_mut_ptr(), response.len()) };
    if n == i32::MIN { return Err("host response too large".into()); }
    let length = n.unsigned_abs() as usize;
    if length > response.len() { return Err("host response too large".into()); }
    let text = std::str::from_utf8(&response[..length]).map_err(|_| "host returned invalid UTF-8")?;
    if n < 0 { return Err(format!("host capability {name}: {text}")); }
    json::request(&eval::list([eval::symbol("decode"), eval::text_value(text)]))
        .map_err(|error| format!("host capability {name} returned invalid JSON: {error}"))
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

fn with_evaluator(call: impl FnOnce(&mut RbelHost) -> Result<String, String>) -> Result<String, String> {
    if !REUSE_EVALUATOR.with(Cell::get) {
        return call(&mut RbelHost::new()?);
    }
    SESSION.with(|session| {
        let mut session = session.try_borrow_mut().map_err(|_| "RBel evaluator session is already running")?;
        match &mut *session {
            Some(host) => call(host),
            empty @ None => call(empty.insert(RbelHost::new()?)),
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn rbel_eval(input: *const u8, size: usize,
                                    output: *mut u8, capacity: usize) -> i32 {
    let source = match std::str::from_utf8(std::slice::from_raw_parts(input, size)) {
        Ok(source) => source, Err(_) => return i32::MIN,
    };
    let result = with_evaluator(|host| host.eval_json(source));
    write_result(result, output, capacity)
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
        with_evaluator(|host| host.eval_text_json(receiver, text))
    })();
    write_result(result, output, capacity)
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
        document_host(documents)?.eval_json(expression)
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
        let result = host.eval_text_json(receiver, text)?;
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
