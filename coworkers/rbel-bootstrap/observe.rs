//! Opt-in, bounded snapshots served independently of the evaluator thread.
#[cfg(unix)]
mod native {
    use std::io::Write;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::os::unix::net::UnixListener;
    use std::path::{Path, PathBuf};
    use std::sync::{atomic::{AtomicBool, Ordering}, Mutex, OnceLock};
    use std::time::Instant;

    struct Frame { label: String, started: Instant }
    struct State { frames: Vec<Frame>, omitted: usize }
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    const LIMIT: usize = 16;

    pub struct Server(PathBuf);
    impl Drop for Server { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }

    pub fn start() -> Result<Option<Server>, String> {
        let Some(dir) = std::env::var_os("RBEL_OBSERVE_DIR") else { return Ok(None) };
        start_in(Path::new(&dir), |task| {
            std::thread::Builder::new().spawn(task).map(|_| ())
        }).map(Some)
    }

    fn start_in(
        dir: &Path,
        spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
    ) -> Result<Server, String> {
        if enabled() { return Err("observer already initialized".into()); }
        let metadata = std::fs::symlink_metadata(dir).map_err(|e| e.to_string())?;
        extern "C" { fn geteuid() -> u32; }
        if !metadata.is_dir() || metadata.uid() != unsafe { geteuid() } || metadata.permissions().mode() & 0o077 != 0 {
            return Err("RBEL_OBSERVE_DIR must be an owned directory inaccessible to group and others".into());
        }
        let path = dir.join(format!("rbel-{}.sock", std::process::id()));
        let listener = UnixListener::bind(&path).map_err(|e| e.to_string())?;
        // Own the socket path immediately so every later setup failure removes it.
        let server = Server(path.clone());
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
        STATE.get_or_init(|| Mutex::new(State { frames: Vec::new(), omitted: 0 }));
        spawn(Box::new(move || {
            for mut stream in listener.incoming().flatten() {
                // An observer that stops reading must not prevent future observations.
                let _ = stream.set_write_timeout(Some(std::time::Duration::from_millis(100)));
                let snapshot = {
                    let state = STATE.get().unwrap().lock().unwrap_or_else(|e| e.into_inner());
                    let mut out = format!("RBel process {}\n", std::process::id());
                    if state.frames.is_empty() { out.push_str("activity: unavailable (outside instrumented evaluation)\n"); }
                    for frame in &state.frames {
                        out.push_str(&format!("{}: {:.3}s\n", frame.label, frame.started.elapsed().as_secs_f64()));
                    }
                    if state.omitted > 0 { out.push_str(&format!("additional nested activities omitted: {}\n", state.omitted)); }
                    out.push_str("Call stack, arguments, results and uninstrumented waits: unavailable\n");
                    out
                };
                let _ = stream.write_all(snapshot.as_bytes());
            }
        })).map_err(|e| format!("could not start observer thread: {e}"))?;
        ACTIVE.store(true, Ordering::Release);
        Ok(server)
    }

    pub fn enabled() -> bool { ACTIVE.load(Ordering::Acquire) }

    pub struct Guard(bool);
    pub fn enter(label: &str) -> Guard {
        if !enabled() { return Guard(false); }
        let Some(state) = STATE.get() else { return Guard(false) };
        let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
        if state.frames.len() == LIMIT || state.omitted > 0 { state.omitted += 1; }
        else { state.frames.push(Frame { label: label.chars().take(128).collect(), started: Instant::now() }); }
        Guard(true)
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            if !self.0 { return; }
            let mut state = STATE.get().unwrap().lock().unwrap_or_else(|e| e.into_inner());
            if state.omitted > 0 { state.omitted -= 1; } else { state.frames.pop(); }
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use std::os::unix::fs::DirBuilderExt;

        #[test]
        fn thread_start_failure_removes_socket_and_disables_observation() {
            let dir = std::env::temp_dir().join(format!("rbel-observer-failure-{}", std::process::id()));
            std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
            let result = start_in(&dir, |_| Err(std::io::Error::other("thread unavailable")));
            assert!(matches!(result, Err(error) if error.contains("thread unavailable")));
            assert!(!dir.join(format!("rbel-{}.sock", std::process::id())).exists());
            assert!(!enabled());
            std::fs::remove_dir(dir).unwrap();
        }
    }

}
#[cfg(unix)] pub use native::{enabled, enter, start};
#[cfg(not(unix))] pub fn enabled() -> bool { false }
#[cfg(not(unix))] pub fn enter(_: &str) {}
