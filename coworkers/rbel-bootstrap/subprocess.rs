//! Native child processes. Pipe endpoints join the evaluator's existing streams.
use super::{
    document_repl::bel_text,
    eval::{integer, list, proper_list, symbol, text_value, unsigned_value},
    Value,
};
use std::rc::Rc;
#[cfg(unix)]
use std::{
    cell::RefCell,
    os::fd::OwnedFd,
    process::{Child, Command, ExitStatus},
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Completion {
    Exit(u32),
    Signal(u32),
}

pub(super) fn request(
    streams: &mut super::streams::Streams,
    request: &Value,
    trace: Option<&super::trace::Trace>,
) -> Result<Value, String> {
    let fields = proper_list(request.clone())?;
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    if let Some(result) = hosted::dispatch(streams, &fields) {
        return result;
    }
    match fields.as_slice() {
        [Value::Symbol(op), args @ ..] if op.as_ref() == "start" =>
            super::trace::observe(trace, "subprocess/start", || start(streams, args)),
        [Value::Symbol(op), input, deadline] if op.as_ref() == "read-line" => {
            let deadline = match deadline {
                Value::Nil => None,
                Value::Deadline(deadline) => Some(*deadline),
                _ => return Err("subprocess/read-line expects a deadline or nil".into()),
            };
            let _observation = super::observe::enter("waiting for subprocess line (may also process buffered input)");
            let span = trace.and_then(|trace| trace.begin("subprocess/read-line"));
            let result = streams.read_line_until(input, deadline, trace);
            let outcome = match &result {
                Err(_) => "error",
                Ok(Value::Nil) => "eof",
                Ok(Value::Symbol(name)) if name.as_ref() == "timeout" => "timeout",
                Ok(_) => "ok",
            };
            super::trace::finish(span, outcome);
            result
        }
        [Value::Symbol(op), seconds] if op.as_ref() == "deadline" => {
            let seconds = integer(seconds)
                .and_then(|n| u64::try_from(n).ok())
                .ok_or("deadline needs a nonnegative number of seconds")?;
            Instant::now()
                .checked_add(Duration::from_secs(seconds))
                .map(Value::Deadline)
                .ok_or_else(|| "deadline is out of range".into())
        }
        [Value::Symbol(op), name] if op.as_ref() == "getenv" => {
            let name = bel_text(name.clone())?;
            match std::env::var(name) {
                Ok(value) => Ok(text_value(&value)),
                Err(std::env::VarError::NotPresent) => Ok(Value::Nil),
                Err(error) => Err(error.to_string()),
            }
        }
        [Value::Symbol(op)] if op.as_ref() == "temp-directory" => {
            let directory = TemporaryDirectory::create()?;
            let path = directory
                .0
                .to_str()
                .ok_or("temporary directory path is not UTF-8")?;
            let value = text_value(path);
            streams.temporary_directories.push(directory);
            Ok(value)
        }
        [Value::Symbol(op), Value::Process(process)] => match op.as_ref() {
            "wait" => {
                let _observation = super::observe::enter("waiting for subprocess exit");
                super::trace::observe(trace, "subprocess/wait", || process.wait())?;
                Ok(Value::Nil)
            }
            "pid" => Ok(unsigned_value(process.pid()?)),
            "status" => Ok(match process.status()? {
                None => Value::Nil,
                Some(Completion::Exit(n)) => list([symbol("exit"), unsigned_value(n)]),
                Some(Completion::Signal(n)) => list([symbol("signal"), unsigned_value(n)]),
            }),
            _ => Err("unknown subprocess operation".into()),
        },
        [Value::Symbol(op), Value::Process(process), force] if op.as_ref() == "kill" => {
            process.kill(!matches!(force, Value::Nil))?;
            Ok(Value::Nil)
        }
        _ => Err("invalid subprocess host request".into()),
    }
}

pub(super) struct TemporaryDirectory(PathBuf);

impl TemporaryDirectory {
    fn create() -> Result<Self, String> {
        #[cfg(unix)]
        {
            use std::{
                fs::{DirBuilder, File},
                io::Read,
                os::unix::fs::DirBuilderExt,
            };
            let mut random = File::open("/dev/urandom").map_err(|error| error.to_string())?;
            let parent = std::env::temp_dir();
            loop {
                let mut suffix = [0; 16];
                random
                    .read_exact(&mut suffix)
                    .map_err(|error| error.to_string())?;
                let name = format!("rbel-{:032x}", u128::from_ne_bytes(suffix));
                let path = parent.join(name);
                match DirBuilder::new().mode(0o700).create(&path) {
                    Ok(()) => return Ok(Self(path)),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(error.to_string()),
                }
            }
        }
        #[cfg(not(unix))]
        {
            Err("temporary directories require a native Unix host".into())
        }
    }
}

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) struct Process {
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    host_id: String,
    #[cfg(unix)]
    child: RefCell<Child>,
}

impl Process {
    pub(super) fn wait(&self) -> Result<(), String> {
        #[cfg(unix)]
        {
            self.child
                .borrow_mut()
                .wait()
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        #[cfg(not(unix))]
        {
            Err("subprocesses require a native Unix host".into())
        }
    }

    pub(super) fn status(&self) -> Result<Option<Completion>, String> {
        #[cfg(unix)]
        {
            self.child
                .borrow_mut()
                .try_wait()
                .map(|s| s.map(completion))
                .map_err(|e| e.to_string())
        }
        #[cfg(not(unix))]
        {
            Err("subprocesses require a native Unix host".into())
        }
    }

    pub(super) fn pid(&self) -> Result<u32, String> {
        #[cfg(unix)]
        {
            Ok(self.child.borrow().id())
        }
        #[cfg(not(unix))]
        {
            Err("subprocesses require a native Unix host".into())
        }
    }

    pub(super) fn kill(&self, force: bool) -> Result<(), String> {
        #[cfg(unix)]
        {
            let mut child = self.child.borrow_mut();
            if child.try_wait().map_err(|e| e.to_string())?.is_some() {
                return Ok(());
            }
            if force {
                return child.kill().map_err(|e| e.to_string());
            }
            extern "C" {
                fn kill(pid: i32, signal: i32) -> i32;
            }
            // The unreaped child owns this PID; SIGINT is 2 on supported Unix hosts.
            let pid = i32::try_from(child.id()).map_err(|_| "subprocess PID out of range")?;
            if unsafe { kill(pid, 2) } == -1 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            Ok(())
        }
        #[cfg(not(unix))]
        {
            let _ = force;
            Err("subprocesses require a native Unix host".into())
        }
    }
}

#[cfg(unix)]
fn completion(status: ExitStatus) -> Completion {
    use std::os::unix::process::ExitStatusExt;
    match status.code() {
        Some(code) => Completion::Exit(code as u32),
        None => Completion::Signal(status.signal().unwrap_or(0) as u32),
    }
}

impl Process {
    pub(super) fn reap(&self) {
        #[cfg(unix)]
        {
            let mut child = self.child.borrow_mut();
            if !matches!(child.try_wait(), Ok(Some(_))) {
                let _ = child.kill();
            }
            let _ = child.wait();
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.reap();
    }
}

pub(super) fn start(
    streams: &mut super::streams::Streams,
    args: &[Value],
) -> Result<Value, String> {
    if args.len() < 4 {
        return Err("subprocess/start expects stdout stdin stderr executable and arguments".into());
    }
    // Validate all text before starting anything. Command takes argv directly.
    let words = args[3..]
        .iter()
        .map(|v| super::document_repl::bel_text(v.clone()))
        .collect::<Result<Vec<_>, _>>()?;
    #[cfg(unix)]
    {
        streams.reserve_pipes(3)?;
        let stdout = streams.redirect(&args[0], false)?;
        let stdin = streams.redirect(&args[1], true)?;
        let stderr = streams.redirect(&args[2], false)?;
        let child = Command::new(&words[0])
            .args(&words[1..])
            .stdout(stdout)
            .stdin(stdin)
            .stderr(stderr)
            .spawn()
            .map_err(|e| format!("subprocess/start: {e}"))?;
        // Own the child immediately, including any subsequent pipe setup failure.
        let process = Rc::new(Process {
            child: RefCell::new(child),
        });
        streams.track_process(&process);
        let mut child = process.child.borrow_mut();
        let output = child
            .stdout
            .take()
            .map(|pipe| streams.pipe_input(OwnedFd::from(pipe).into()));
        let input = child
            .stdin
            .take()
            .map(|pipe| streams.pipe_output(OwnedFd::from(pipe).into()));
        let errors = child
            .stderr
            .take()
            .map(|pipe| streams.pipe_input(OwnedFd::from(pipe).into()));
        drop(child);
        Ok(list([
            Value::Process(process),
            output.unwrap_or(Value::Nil),
            input.unwrap_or(Value::Nil),
            errors.unwrap_or(Value::Nil),
        ]))
    }
    #[cfg(not(unix))]
    {
        let _ = (streams, words);
        Err("subprocesses require a native Unix host".into())
    }
}

#[cfg(all(target_os = "wasi", rbel_wasm_embed))]
#[path = "hosted_subprocess.rs"]
pub(super) mod hosted;

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::eval::{proper_list, symbol, text_value};
    use crate::streams::Streams;
    use std::time::{Duration, Instant};

    fn launch(streams: &mut Streams, words: &[&str]) -> Vec<Value> {
        let args: Vec<_> = [Value::Nil, Value::Nil, Value::Nil]
            .into_iter()
            .chain(words.iter().map(|s| text_value(s)))
            .collect();
        proper_list(start(streams, &args).unwrap()).unwrap()
    }
    fn process(values: &[Value]) -> &Process {
        let Value::Process(p) = &values[0] else {
            panic!("not a process")
        };
        p
    }
    fn close_pipes(streams: &mut Streams, values: &[Value]) {
        for stream in &values[1..] {
            if !matches!(stream, Value::Nil) {
                streams.close(stream).unwrap();
            }
        }
    }

    #[test]
    fn cat_uses_bel_streams_and_eof_and_status_survives_wait() {
        let mut streams = Streams::default();
        let values = launch(&mut streams, &["/bin/cat"]);
        let p = process(&values);
        assert_eq!(p.status().unwrap(), None);
        assert!(p.pid().unwrap() > 0);
        assert!(matches!(streams.read_bit(&values[1]).unwrap(), Value::Nil));
        streams.write_text("hello é\n", &values[2]).unwrap();
        streams.close(&values[2]).unwrap();
        let line = streams.read_line(&values[1]).unwrap();
        assert_eq!(crate::document_repl::bel_text(line).unwrap(), "hello é\n");
        assert!(matches!(streams.read_line(&values[1]).unwrap(), Value::Nil));
        p.wait().unwrap();
        p.wait().unwrap();
        assert_eq!(p.status().unwrap(), Some(Completion::Exit(0)));
        assert!(matches!(streams.read_line(&values[3]).unwrap(), Value::Nil));
        streams.close(&values[1]).unwrap();
        streams.close(&values[3]).unwrap();
        assert!(streams.read_bit(&values[1]).is_err());
    }

    #[test]
    fn timed_line_read_preserves_partial_bytes() {
        let mut streams = Streams::default();
        let values = launch(&mut streams, &["/bin/cat"]);
        streams.write_text("partial", &values[2]).unwrap();
        let deadline = Instant::now() + Duration::from_millis(100);
        let read = streams.read_line_until(&values[1], Some(deadline), None).unwrap();
        assert!(matches!(read, Value::Symbol(value) if value.as_ref() == "timeout"));
        streams.write_text(" line\n", &values[2]).unwrap();
        streams.close(&values[2]).unwrap();
        let line = streams.read_line(&values[1]).unwrap();
        assert_eq!(bel_text(line).unwrap(), "partial line\n");
        process(&values).wait().unwrap();
        streams.close(&values[1]).unwrap();
        streams.close(&values[3]).unwrap();
    }

    #[test]
    fn dropping_streams_reaps_children_even_if_a_handle_survives() {
        let mut streams = Streams::default();
        let values = launch(&mut streams, &["/bin/sleep", "30"]);
        drop(streams);
        assert_eq!(
            process(&values).status().unwrap(),
            Some(Completion::Signal(9))
        );
    }

    #[test]
    fn private_directory_is_removed_with_its_owner() {
        use std::os::unix::fs::PermissionsExt;
        let directory = TemporaryDirectory::create().unwrap();
        let path = directory.0.clone();
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o700
        );
        std::fs::write(path.join("fixture"), "temporary").unwrap();
        drop(directory);
        assert!(!path.exists());
    }

    #[test]
    fn argv_is_literal_and_streams_and_nonzero_exit_are_separate() {
        let mut streams = Streams::default();
        let values = launch(
            &mut streams,
            &[
                "/bin/sh",
                "-c",
                "printf '%s\\n' \"$1\"; printf 'diagnostic\\n' >&2; exit 7",
                "fixture",
                "$(echo no); * space",
            ],
        );
        streams.close(&values[2]).unwrap();
        assert_eq!(
            crate::document_repl::bel_text(streams.read_line(&values[1]).unwrap()).unwrap(),
            "$(echo no); * space\n"
        );
        assert_eq!(
            crate::document_repl::bel_text(streams.read_line(&values[3]).unwrap()).unwrap(),
            "diagnostic\n"
        );
        process(&values).wait().unwrap();
        assert_eq!(
            process(&values).status().unwrap(),
            Some(Completion::Exit(7))
        );
        streams.close(&values[1]).unwrap();
        streams.close(&values[3]).unwrap();
    }

    #[test]
    fn polling_both_pipes_drains_more_than_pipe_capacity() {
        let mut streams = Streams::default();
        let values = launch(&mut streams, &["/bin/sh", "-c", "i=0; while [ $i -lt 8192 ]; do printf '0123456789abcdef'; printf 'fedcba9876543210' >&2; i=$((i+1)); done"]);
        streams.close(&values[2]).unwrap();
        let mut bits = [0usize; 2];
        let mut done = [false; 2];
        let deadline = Instant::now() + Duration::from_secs(15);
        while !done.iter().all(|x| *x) {
            assert!(Instant::now() < deadline, "pipes did not finish");
            for (i, stream) in [values[1].clone(), values[3].clone()].iter().enumerate() {
                if done[i] {
                    continue;
                }
                match streams.read_bit(stream).unwrap() {
                    Value::Character('0' | '1') => bits[i] += 1,
                    Value::Symbol(tag) if tag.as_ref() == "eof" => done[i] = true,
                    Value::Nil => std::thread::yield_now(),
                    _ => panic!("unexpected stream result"),
                }
            }
        }
        assert_eq!(bits, [8192 * 16 * 8; 2]);
        process(&values).wait().unwrap();
        streams.close(&values[1]).unwrap();
        streams.close(&values[3]).unwrap();
    }

    #[test]
    fn redirection_uses_existing_streams_without_closing_them() {
        let path = std::env::temp_dir().join(format!("rbel-subprocess-{}", std::process::id()));
        let mut streams = Streams::default();
        let output = streams
            .open(path.to_str().unwrap(), &symbol("out"))
            .unwrap();
        let args = [
            output.clone(),
            Value::Nil,
            output.clone(),
            text_value("/bin/sh"),
            text_value("-c"),
            text_value("printf out; printf err >&2"),
        ];
        let values = proper_list(start(&mut streams, &args).unwrap()).unwrap();
        assert!(matches!(values[1], Value::Nil));
        assert!(matches!(values[3], Value::Nil));
        streams.close(&values[2]).unwrap();
        process(&values).wait().unwrap();
        streams.write_text("!", &output).unwrap();
        streams.close(&output).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"outerr!");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn forced_and_interrupt_termination_and_last_handle_cleanup() {
        let mut streams = Streams::default();
        for force in [false, true] {
            let values = launch(&mut streams, &["/bin/sleep", "30"]);
            process(&values).kill(force).unwrap();
            process(&values).wait().unwrap();
            assert_eq!(
                process(&values).status().unwrap(),
                Some(Completion::Signal(if force { 9 } else { 2 }))
            );
            process(&values).kill(force).unwrap();
            close_pipes(&mut streams, &values);
        }
        let values = launch(&mut streams, &["/bin/sleep", "30"]);
        let pid = process(&values).pid().unwrap() as i32;
        close_pipes(&mut streams, &values);
        drop(values);
        extern "C" {
            fn waitpid(pid: i32, status: *mut i32, flags: i32) -> i32;
        }
        let mut status = 0;
        // Drop has already reaped the child, so waitpid must fail with ECHILD.
        assert_eq!(unsafe { waitpid(pid, &mut status, 1) }, -1);
        assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(10));
    }

    #[test]
    fn invalid_launches_fail_before_returning_handles() {
        let mut streams = Streams::default();
        for args in [
            vec![],
            vec![
                Value::Nil,
                Value::Nil,
                Value::Nil,
                text_value("/not/a/program"),
            ],
            vec![
                Value::Nil,
                Value::Nil,
                Value::Nil,
                text_value("/bin/cat"),
                text_value("a\0b"),
            ],
            vec![
                Value::Stream(0),
                Value::Nil,
                Value::Nil,
                text_value("/bin/cat"),
            ],
        ] {
            assert!(start(&mut streams, &args).is_err());
        }
        assert!(streams.redirect(&Value::Stream(999), true).is_err());
    }

    #[test]
    fn public_api_and_printer_work_through_the_bel_evaluator() {
        let mut evaluator = crate::eval::Evaluator::for_stdin_document().unwrap();
        let value = evaluator.evaluate_bel(crate::Reader::new(
            "(let (p out in err) (subprocess/start nil nil nil \"/bin/cat\")\n\
               (bel/prc \\a in) (bel/cls in)\n\
               (let first (bel/rdb out)\n\
                 (subprocess/wait p)\n\
                 (let result (list (type p) (bel/id p p) (subprocess/status p) (bel/number (subprocess/pid p)))\n\
                   (bel/cls out) (bel/cls err) result)))"
        ).read_one().unwrap()).unwrap();
        assert_eq!(evaluator.format_value(value).unwrap(), "(subprocess t 0 t)");
        let values = launch(&mut evaluator.streams, &["/bin/cat"]);
        assert_eq!(
            evaluator.format_value(values[0].clone()).unwrap(),
            "<subprocess>"
        );
        #[cfg(any(rbel_startup_images, rbel_startup_builder))]
        assert_eq!(
            evaluator.encode_startup(&values[0]).unwrap_err(),
            "startup image contains a subprocess handle"
        );
        close_pipes(&mut evaluator.streams, &values);
        process(&values).wait().unwrap();
        let status = request(
            &mut evaluator.streams,
            &list([symbol("status"), values[0].clone()]),
            None,
        )
        .unwrap();
        assert_eq!(evaluator.format_value(status).unwrap(), "(exit 0)");
    }
}
