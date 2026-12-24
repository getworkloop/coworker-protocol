use rbel_host::RbelHost;
use std::{
    ptr,
    sync::mpsc::{channel, Sender},
};

type Task = Box<dyn FnOnce(&mut RbelHost) + Send>;

// One evaluator per connection. Only owned data crosses the worker queue.
#[no_mangle]
pub extern "C" fn room_new(resuming: bool) -> *mut Sender<Task> {
    let (tx, rx) = channel::<Task>();
    let worker = std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(move || {
            let mut host = RbelHost::new()?;
            host.load_document_source(
                std::path::Path::new("mobile.rbel.md"),
                include_str!("../../mobile.rbel.md"),
            )?;
            if resuming {
                host.eval_value("(mobile/begin-resume)")?;
            }
            for task in rx {
                task(&mut host);
            }
            Ok::<(), String>(())
        });
    if worker.is_err() {
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(tx))
}

fn call<T: Send + 'static>(
    tx: &Sender<Task>,
    run: impl FnOnce(&mut RbelHost) -> Result<T, String> + Send + 'static,
) -> Option<T> {
    let (reply, rx) = channel();
    tx.send(Box::new(move |host| {
        let _ = reply.send(run(host).ok());
    }))
    .ok()?;
    rx.recv().ok()?
}

#[no_mangle]
pub extern "C" fn room_update(
    tx: &Sender<Task>,
    id: i64,
    parent: i64,
    open: bool,
    existing: bool,
) -> bool {
    call(tx, move |host| {
        let status = if open { "open" } else { "archived" };
        host.eval_text_arguments(
            if existing {
                "mobile/edit"
            } else {
                "mobile/add"
            },
            &[&id.to_string(), &parent.to_string(), status],
        )?;
        Ok(())
    })
    .is_some()
}

// Swift supplies space for every known conversation, including archived ones.
// The caller's pointer stays on this thread and is valid only for this call.
#[no_mangle]
pub unsafe extern "C" fn room_publish(tx: &Sender<Task>, ids: *mut i64, capacity: isize) -> isize {
    let Some(visible) = call(tx, |host| {
        host.eval_value("(mobile/publish)")?
            .items()?
            .iter()
            .map(|id| id.as_text()?.parse::<i64>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, String>>()
    }) else {
        return -1;
    };
    let count = visible.len() as isize;
    if count > capacity || (count > 0 && ids.is_null()) {
        return -1;
    }
    if count > 0 {
        ptr::copy_nonoverlapping(visible.as_ptr(), ids, visible.len());
    }
    count
}

#[no_mangle]
pub extern "C" fn room_can_send(tx: &Sender<Task>, room: i64) -> bool {
    call(tx, move |host| {
        let value = host.eval_text_value("mobile/can-send?", &room.to_string())?;
        Ok(value.as_symbol() == Some("t"))
    })
    .unwrap_or(false)
}

#[no_mangle]
pub unsafe extern "C" fn room_free(tx: *mut Sender<Task>) {
    drop(Box::from_raw(tx))
}
