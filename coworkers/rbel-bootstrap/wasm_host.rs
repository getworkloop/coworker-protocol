//! Experimental WASI embedding ABI; host calls return a complete JSON response.
use super::{document_repl, eval, json, RbelHost, Value};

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
pub unsafe extern "C" fn rbel_eval(input: *const u8, size: usize,
                                    output: *mut u8, capacity: usize) -> i32 {
    let source = match std::str::from_utf8(std::slice::from_raw_parts(input, size)) {
        Ok(source) => source, Err(_) => return i32::MIN,
    };
    let result = RbelHost::new().and_then(|mut host| host.eval_json(source));
    let (is_error, text) = match result { Ok(value) => (false, value), Err(error) => (true, error) };
    if text.len() > capacity || text.len() > i32::MAX as usize { return i32::MIN; }
    std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len());
    if is_error { -(text.len() as i32) } else { text.len() as i32 }
}

// Input is a little-endian document count, followed by length-prefixed UTF-8
// document names and contents, then one length-prefixed UTF-8 expression.
#[no_mangle]
pub unsafe extern "C" fn rbel_eval_documents(input: *const u8, size: usize,
                                              output: *mut u8, capacity: usize) -> i32 {
    fn number(input: &mut &[u8]) -> Result<usize, String> {
        let (head, rest) = input.split_at_checked(4).ok_or("truncated document input")?;
        *input = rest;
        Ok(u32::from_le_bytes(head.try_into().unwrap()) as usize)
    }
    fn text<'a>(input: &mut &'a [u8]) -> Result<&'a str, String> {
        let len = number(input)?;
        let (head, rest) = input.split_at_checked(len).ok_or("truncated document input")?;
        *input = rest;
        std::str::from_utf8(head).map_err(|_| "document input is not UTF-8".into())
    }
    let result = (|| -> Result<String, String> {
        let mut input = std::slice::from_raw_parts(input, size);
        let count = number(&mut input)?;
        if count > 1024 { return Err("too many documents".into()); }
        let mut host = RbelHost::new()?;
        for _ in 0..count {
            let name = text(&mut input)?;
            let source = text(&mut input)?;
            host.load_document_source(std::path::Path::new(name), source)?;
        }
        let expression = text(&mut input)?;
        if !input.is_empty() { return Err("unexpected trailing document input".into()); }
        host.eval_json(expression)
    })();
    let (is_error, text) = match result { Ok(value) => (false, value), Err(error) => (true, error) };
    if text.len() > capacity || text.len() > i32::MAX as usize { return i32::MIN; }
    std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len());
    if is_error { -(text.len() as i32) } else { text.len() as i32 }
}
