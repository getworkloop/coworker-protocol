//! Test-only asynchronous provider. Simulate non-cancellable work so a
//! completion can race with disconnect. The permit bounds orphaned work too.
use super::*;
// This binary has no asynchronous providers enabled in ordinary builds.
#[cfg(not(feature = "test-gate"))]
pub fn start(
    _: &str,
    _: String,
    _: u64,
    _: mpsc::Sender<(u64, String)>,
    _: Arc<Semaphore>,
) -> bool {
    false
}

#[cfg(feature = "test-gate")]
pub fn start(
    name: &str,
    key: String,
    id: u64,
    tx: mpsc::Sender<(u64, String)>,
    slots: Arc<Semaphore>,
) -> bool {
    if std::env::var_os("RBEL_TEST_GATE").is_none()
        || name != "test/wait"
        || !matches!(key.as_str(), "a" | "b" | "c" | "d")
    {
        return false;
    }
    let Ok(permit) = slots.try_acquire_owned() else {
        return false;
    };
    tokio::spawn(async move {
        let _permit = permit;
        std::fs::write(format!("{key}.entered"), "").unwrap();
        for _ in 0..3000 {
            if std::path::Path::new(&format!("{key}.release")).exists() {
                let _ = tx.send((id, key)).await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    });
    true
}
