// Used only in disposable diagnostic builds made by heap-build.py.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

#[global_allocator]
static HEAP: Counted = Counted;
struct Counted;
static CALLS: AtomicU64 = AtomicU64::new(0);
static REQUESTED: AtomicU64 = AtomicU64::new(0);
static RELEASED: AtomicU64 = AtomicU64::new(0);

fn record(ptr: *mut u8, requested: usize) -> *mut u8 {
    if !ptr.is_null() {
        CALLS.fetch_add(1, Relaxed);
        REQUESTED.fetch_add(requested as u64, Relaxed);
    }
    ptr
}

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(System.alloc(layout), layout.size())
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(System.alloc_zeroed(layout), layout.size())
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let next = System.realloc(ptr, layout, size);
        if !next.is_null() {
            RELEASED.fetch_add(layout.size() as u64, Relaxed);
        }
        record(next, size)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        RELEASED.fetch_add(layout.size() as u64, Relaxed);
        System.dealloc(ptr, layout)
    }
}

pub(crate) struct Interval { calls: u64, requested: u64, released: u64 }

impl Interval {
    pub(crate) fn start() -> Self {
        Self { calls: CALLS.load(Relaxed), requested: REQUESTED.load(Relaxed), released: RELEASED.load(Relaxed) }
    }
}

impl Drop for Interval {
    fn drop(&mut self) {
        let calls = CALLS.load(Relaxed) - self.calls;
        let bytes = REQUESTED.load(Relaxed) - self.requested;
        let freed = RELEASED.load(Relaxed) - self.released;
        eprintln!("heap-interval calls={calls} requested_bytes={bytes} live_delta={}", i128::from(bytes) - i128::from(freed));
    }
}
