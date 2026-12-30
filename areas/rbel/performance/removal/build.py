"""Build a private timing binary without editing the checkout."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time


def edit(file, old, new):
    path = bootstrap / file
    source = path.read_text()
    assert old in source
    path.write_text(source.replace(old, new))


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    bootstrap = root / 'coworkers/rbel-bootstrap'
    shutil.copytree('coworkers/rbel-bootstrap', bootstrap)
    for name in ('areas', 'projects', 'experiments'):
        (root / name).symlink_to(Path(name).resolve())
    edit('bootstrap.rs', 'mod trace;', '''
mod trace;
thread_local! {
    static DECLINES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static EXHAUSTED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}''')
    edit('character_guard.rs', 'self.lookup_retry.exhausted();',
         'crate::EXHAUSTED.set(crate::EXHAUSTED.get()+1); self.lookup_retry.exhausted();')
    guard = 'planner::decline_keep_capture(args)'
    if guard not in (bootstrap / 'library.rs').read_text():
        guard = 'planner::defer_keep_scan(args)'
    edit('library.rs', guard, '(' + guard + ' && { crate::DECLINES.set(crate::DECLINES.get()+1); true })')
    signature = 'pub(super) fn write_text(&mut self, text: &str, output: &Value) -> Result<(), String> {'
    edit('streams.rs', signature, signature + '''
        if text == "@@" {
            static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            unsafe extern "C" { fn clock() -> std::os::raw::c_long; }
            let wall = START.get_or_init(std::time::Instant::now).elapsed().as_nanos();
            let cpu = unsafe { clock() };
            eprintln!("@@ {wall} {cpu} {} {}", crate::DECLINES.get(), crate::EXHAUSTED.get());
            return Ok(());
        }
''')
    start = time.monotonic()
    subprocess.run([bootstrap / 'build.sh', Path(sys.argv[1]).resolve(), '--no-pgo'], check=True)
    print('build seconds', time.monotonic() - start)
