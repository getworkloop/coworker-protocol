mod ops;
#[path = "../../coworkers/rbel-bootstrap/scheduling/store.rs"]
mod store;
use host::{RbelHost, RbelValue as V};
use std::{cell::RefCell, rc::Rc, sync::Arc, time::Instant};
use store::*;
type Res<T> = Result<T, String>;
struct Worker {
    h: RbelHost,
    stats: Rc<Stats>,
    data: Rc<RefCell<V>>,
}
impl Worker {
    fn new(s: &Arc<Store>) -> Res<Self> {
        let mut h = RbelHost::new()?;
        let stats = s.bind(&mut h);
        let data = Rc::new(RefCell::new(V::text("")));
        let d = data.clone();
        h.bind_value("data", move |_| Ok(d.borrow().clone()));
        h.load_document("tree.rbel.md".as_ref())?;
        Ok(Self { h, stats, data })
    }
    fn batch(&mut self, rows: Vec<V>) -> Res<V> {
        self.data.replace(V::list(rows));
        self.h
            .eval_value("(set levels (bt/bt-batch levels (rbel/capability \"data\" nil)))")
    }
    fn call(&mut self, f: &str, args: &[&str]) -> Res<V> {
        self.h
            .eval_text_arguments(f, args)
            .map_err(|e| format!("{f} {args:?} {e}"))
    }
}
fn main() -> Res<()> {
    if std::env::args().nth(1).as_deref() == Some("test") {
        return ops::test();
    }
    if let Some(n) = std::env::args().nth(1).and_then(|x| x.parse().ok()) {
        return bench(n);
    }
    let s = Store::new();
    let mut w = Worker::new(&s)?;
    for a in std::env::args().skip(1) {
        println!("{}", w.h.eval_printed(&a)?)
    }
    Ok(())
}
fn key(i: usize) -> String {
    let z = (i as u64).wrapping_mul(0x9e3779b97f4a7c15);
    format!(
        "{:08x}-{:04x}-4abc-9def-{:012x}/event/{:08x}",
        i * 1913,
        z >> 48,
        z & 0xffffffffffff,
        z as u32
    )
}
fn val(i: usize) -> String {
    format!("v{i:08x}")
}
fn report(n: usize, name: &str, k: usize, ns: u128, w: &Worker, s: &Store) {
    println!("{n},{name},{k},{ns},{},{}", w.stats.csv(), s.count())
}
fn bench(n: usize) -> Res<()> {
    assert!((17..=1_000_000).contains(&n));
    let s = Store::new();
    let mut w = Worker::new(&s)?;
    println!("n,phase,ops,ns,reads,writes,bytes_in,bytes_out,blocks");
    w.h.eval_value("(set levels nil)")?;
    let mut total = 0;
    for i in (0..n).step_by(256) {
        let end = n.min(i + 256);
        let rows = (i..end)
            .map(|j| V::list(vec![V::text(&key(j * 2)), V::text(&val(j))]))
            .collect();
        let t = Instant::now();
        w.batch(rows)?;
        total += t.elapsed().as_nanos();
        let peak = guard();
        if i % 65536 == 0 {
            eprintln!("built {end} peak={peak} ns={total} blocks={}", s.count())
        }
    }
    let t = Instant::now();
    let root = w.h.eval_value("(bt/bt-finish levels)")?;
    total += t.elapsed().as_nanos();
    report(n, "bulk", n, total, &w, &s);
    let r = root.as_text()?;
    let seen = Rc::new(std::cell::Cell::new(0usize));
    let count = seen.clone();
    w.h.bind_value("check", move |v| {
        for row in v.items()? {
            let a = row.items()?;
            let j = count.get();
            assert_eq!(a.len(), 2);
            assert_eq!(a[0].as_text()?, key(j * 2));
            assert_eq!(a[1].as_text()?, val(j));
            count.set(j + 1);
        }
        Ok(V::text(""))
    });
    w.stats.reset();
    let t = Instant::now();
    w.call("bt/bt-visit", &[&r])?;
    assert_eq!(seen.get(), n);
    eprintln!("validated {n} peak={}", guard());
    report(n, "validate", n, t.elapsed().as_nanos(), &w, &s);
    for j in [0, n / 2, n - 1] {
        assert_eq!(w.call("bt/bt-get", &[&r, &key(2 * j)])?.as_text()?, val(j))
    }
    ops::run(n, &mut w, &s, &r)
}

// Darwin and Linux 64-bit rusage start with two timevals then maxrss.
fn guard() -> u64 {
    unsafe extern "C" {
        fn getrusage(who: i32, usage: *mut i64) -> i32;
    }
    let mut usage = [0i64; 32];
    assert_eq!(unsafe { getrusage(0, usage.as_mut_ptr()) }, 0);
    let rss = usage[4] as u64 * if cfg!(target_os = "macos") { 1 } else { 1024 };
    assert!(rss < 1024 * 1024 * 1024, "peak RSS guard {rss}");
    rss
}
