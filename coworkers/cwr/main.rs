use rbel_host::RbelHost;
use std::{env, path::Path, process::ExitCode};

fn run() -> Result<bool, String> {
    let project = Path::new("cwr.rbel.md");
    if !project.is_file() {
        return Err("run in a trusted project root containing cwr.rbel.md".into());
    }
    let mut host = RbelHost::new()?;
    host.load_document_source(
        Path::new("terminal.rbel.md"),
        include_str!("../../areas/cwr/adapters/terminal.rbel.md"),
    )?;
    // The example CI action can launch the ordinary RBel interpreter.
    let rbel = env::var("RBEL").unwrap_or_else(|_| {
        env::current_exe()
            .ok()
            .map(|exe| exe.with_file_name("cwr-rbel"))
            .filter(|path| path.is_file())
            .and_then(|path| path.into_os_string().into_string().ok())
            .unwrap_or_else(|| "rbel".into())
    });
    host.eval_text_value(
        "(fn (path) (bel/xdr (get 'rbel/executable globe identical?) path) \"ok\")",
        &rbel,
    )?;
    host.load_document(project)
        .map_err(|e| format!("cwr.rbel.md: {e}"))?;
    // Pass each argument as data, preserving quoting and empty values.
    host.eval_value("(do (set terminal/args nil) \"ok\")")?;
    for arg in env::args_os().skip(1) {
        host.eval_text_value(
            "(fn (arg) (set terminal/args (bel/join arg terminal/args)) \"ok\")",
            arg.to_str().ok_or("expected UTF-8 arguments")?,
        )?;
    }
    let status = host.eval_value(
        "(terminal/main (cwr/open--session (project/open) 'person) (reverse terminal/args))",
    )?;
    Ok(status.as_text()? == "ok")
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            let message = error.strip_prefix("Bel evaluator: ").unwrap_or(&error);
            let message = message
                .strip_prefix('"')
                .and_then(|text| text.strip_suffix('"'))
                .unwrap_or(message);
            eprintln!("cwr: {message}");
            ExitCode::FAILURE
        }
    }
}
