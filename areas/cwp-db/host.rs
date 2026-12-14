// Bind one host-selected database to an RBel document.
use std::{cell::RefCell, env, path::Path, process::ExitCode};

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().collect();
    let [_, database, document] = args.as_slice() else {
        return Err("usage: cwp-db DATABASE DOCUMENT.rbel.md".into());
    };
    let store = RefCell::new(cwp_db::Store::open(Path::new(database))?);
    let mut host = rbel_host::RbelHost::new()?;
    host.bind("cwp-db", move |input| store.borrow_mut().request(input));
    host.load_document(Path::new(document))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cwp-db: {error}");
            ExitCode::FAILURE
        }
    }
}
