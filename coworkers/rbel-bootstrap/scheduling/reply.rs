//! A single generation of interest in one driver operation. Pointer identity
//! cannot be recycled while a driver still holds a token.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Clone, Debug)]
pub struct ReplyToken(Arc<AtomicBool>);

impl ReplyToken {
    pub(crate) fn new() -> Self {
        Self(Arc::new(AtomicBool::new(true)))
    }

    #[cfg(feature = "scheduling")]
    pub(crate) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// A hint for drivers to stop work. Commit on the owning thread after
    /// rechecking the current wait, deadline and application authorization.
    pub fn is_live(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub(crate) fn retire(&self) -> bool {
        self.0.swap(false, Ordering::AcqRel)
    }
}
