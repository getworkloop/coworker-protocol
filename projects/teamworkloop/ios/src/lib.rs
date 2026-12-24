use rbel_host::RbelHost;
use std::{
    ffi::{c_char, CStr, CString},
    ptr,
    sync::mpsc::{channel, Sender},
};

type Request = (bool, String, Sender<Option<String>>);

// One evaluator per connection. Keep the interpreter and its stack off
// the UI thread and drop all room state when the sender closes.
#[no_mangle]
pub extern "C" fn room_new() -> *mut Sender<Request> {
    let (tx, rx) = channel::<Request>();
    let worker = std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(move || {
            let mut host = RbelHost::new()?;
            host.load_document_source(
                std::path::Path::new("mobile.rbel.md"),
                include_str!("../../mobile.rbel.md"),
            )?;
            for (local, line, reply) in rx {
                let result = host.eval_text_json(
                    if local {
                        "mobile/send"
                    } else {
                        "mobile/receive"
                    },
                    &line,
                );
                let _ = reply.send(result.ok());
            }
            Ok::<(), String>(())
        });
    if worker.is_err() {
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(tx))
}

#[no_mangle]
pub unsafe extern "C" fn room_call(
    tx: &Sender<Request>,
    local: bool,
    line: *const c_char,
) -> *mut c_char {
    let Ok(text) = CStr::from_ptr(line).to_str() else {
        return ptr::null_mut();
    };
    let (reply, rx) = channel();
    if tx.send((local, text.into(), reply)).is_err() {
        return ptr::null_mut();
    }
    rx.recv()
        .ok()
        .flatten()
        .and_then(|s| CString::new(s).ok())
        .map_or(ptr::null_mut(), CString::into_raw)
}
#[no_mangle]
pub unsafe extern "C" fn room_free(tx: *mut Sender<Request>) {
    drop(Box::from_raw(tx))
}
#[no_mangle]
pub unsafe extern "C" fn room_release(s: *mut c_char) {
    drop(CString::from_raw(s))
}
