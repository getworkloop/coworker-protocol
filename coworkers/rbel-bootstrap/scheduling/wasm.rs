//! One disposable Wasm instance owns one process. JSPI parks the driver
//! during an exchange or yields the executor at a quantum boundary.
use super::*;
use crate::{processes::Processes, Event};
use std::num::NonZeroUsize;

thread_local! {
    static QUANTUM: Cell<Option<NonZeroUsize>> = const { Cell::new(None) };
    static GRANTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn rbel_process_quantum(n: usize) {
    QUANTUM.set(NonZeroUsize::new(n));
}

#[no_mangle]
pub unsafe extern "C" fn rbel_process_grant(ptr: *const u8, size: usize) -> bool {
    let Ok(name) = std::str::from_utf8(std::slice::from_raw_parts(ptr, size)) else {
        return false;
    };
    if !enabled() || name.starts_with("process/") {
        return false;
    }
    GRANTS.with(|g| g.borrow_mut().push(name.to_owned()));
    true
}

pub(super) fn enabled() -> bool {
    QUANTUM.get().is_some()
}

pub(super) fn list(input: &[u8], split: usize) -> Result<Vec<u8>, String> {
    let (receiver, args) = input
        .split_at_checked(split)
        .ok_or("invalid receiver length")?;
    let source = std::str::from_utf8(receiver).map_err(|_| "invalid receiver")?;
    let mut host = match SESSION.with(|s| s.take()) {
        Some(host) => host,
        None => new_session()?,
    };
    let receiver = document_repl::read_one(&mut host.evaluator, source)?;
    let form = if args.is_empty() {
        receiver
    } else {
        let texts = read_texts(args)?;
        let quoted = texts
            .iter()
            .map(|text| eval::list([eval::symbol("quote"), eval::text_value(text)]));
        eval::list(std::iter::once(receiver).chain(quoted))
    };
    for name in GRANTS.with(|g| g.take()) {
        host.bind_request(&name);
    }
    let (_host, value) = evaluate(host, form)?;
    let mut bytes = Vec::new();
    list_result(&value, &mut bytes, 0)?;
    Ok(bytes)
}

pub(super) fn evaluate(mut host: RbelHost, form: Value) -> Result<(RbelHost, Value), String> {
    let Some(quantum) = QUANTUM.get() else {
        let value = host.evaluator.evaluate_bel(form)?;
        return Ok((host, value));
    };
    let mut runtime = Processes::new(NonZeroUsize::MIN, quantum, 0, 0);
    let pid = runtime.submit(host.start_form(form), None)?;
    loop {
        let (_, event) = runtime.tick().ok_or("process stopped")?;
        match event {
            Event::Suspended => {
                let cancelled = unsafe {
                    imported_call(
                        std::ptr::null(),
                        0,
                        std::ptr::null(),
                        0,
                        std::ptr::null_mut(),
                        0,
                    )
                };
                if cancelled != 0 {
                    runtime.cancel(pid);
                }
            }
            Event::Waiting { token, .. } => {
                if !runtime.exchange(pid, token) {
                    runtime.cancel(pid);
                }
            }
            Event::ExpressionComplete(host, value) => return Ok((*host, value.0)),
            Event::Failed(error) => return Err(error),
            Event::Cancelled => return Err("process cancelled".into()),
            Event::Cleaning | Event::SymbolComplete(_) => unreachable!(),
        }
    }
}
