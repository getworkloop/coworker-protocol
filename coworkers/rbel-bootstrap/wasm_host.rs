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
