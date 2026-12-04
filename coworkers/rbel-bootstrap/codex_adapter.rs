//! Own the optional native Codex adapter for the lifetime of an evaluator.
use super::adapter_frame;
use std::io::{BufReader, Read};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

pub(super) struct CodexAdapter {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl CodexAdapter {
    pub(super) fn start() -> Result<Self, String> {
        let executable =
            std::env::var_os("RBEL_CODEX_ADAPTER").unwrap_or_else(|| "rbel-codex".into());
        let mut child = Command::new(&executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("could not start {:?}: {error}", executable))?;
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Ok(Self {
            child,
            input: Some(input),
            output,
        })
    }

    pub(super) fn turn(&mut self, key: &str, prompt: &str) -> Result<String, String> {
        let exchange = (|| -> std::io::Result<(u8, Option<String>)> {
            adapter_frame::write(self.input.as_mut().unwrap(), key)?;
            adapter_frame::write(self.input.as_mut().unwrap(), prompt)?;
            loop {
                let mut status = [0];
                self.output.read_exact(&mut status)?;
                let text = adapter_frame::read(&mut self.output)?;
                if status[0] == 2 {
                    if let Some(text) = text { eprintln!("{text}"); }
                } else {
                    return Ok((status[0], text));
                }
            }
        })();
        match exchange {
            Ok((0, Some(text))) => Ok(text),
            Ok((1, Some(error))) => Err(error),
            Ok(_) => Err("invalid Codex adapter response".into()),
            Err(error) => Err(format!("Codex adapter I/O failed: {error}")),
        }
    }
}

impl Drop for CodexAdapter {
    fn drop(&mut self) {
        drop(self.input.take());
        for _ in 0..20 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
