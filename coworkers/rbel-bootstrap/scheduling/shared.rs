//! Same-process immutable handles. Only the RBel application understands
//! the contents of a root. Each lane owns its host and executes in FIFO order.
use super::*;
use crate::document_repl::bel_text;
use crate::{
    block_store::{Stats, Store},
    RbelHost,
};

pub(super) struct Arena {
    store: Arc<Store>,
    stats: Rc<Stats>,
    writer: bool,
}

fn bind(host: &mut RbelHost, store: Arc<Store>, writer: bool) {
    let stats = store.bind(host);
    if !writer {
        host.evaluator.capabilities.remove("append");
    }
    host.evaluator.snapshots.shared = Some(Arena {
        store,
        stats,
        writer,
    });
}

pub(crate) fn bind_writer(host: &mut RbelHost) {
    if CLI.load(Ordering::Relaxed) && std::env::var("RBEL_SNAPSHOT_SHARED").as_deref() == Ok("1") {
        bind(host, Store::new(), true);
    }
}

struct Request {
    id: u64,
    slot: usize,
    args: [String; 3],
    cancelled: Arc<AtomicBool>,
}

pub(super) struct Readers {
    lanes: Vec<mpsc::Sender<Request>>,
    pub(super) replies: mpsc::Receiver<(u64, Option<Vec<u8>>)>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Drop for Readers {
    fn drop(&mut self) {
        self.lanes.clear();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl Readers {
    fn start(n: usize, store: Arc<Store>, spec: [String; 4]) -> Result<Self> {
        let (tx, replies) = mpsc::channel();
        let (ready, started) = mpsc::channel::<Result<()>>();
        let mut pool = Self {
            lanes: vec![],
            replies,
            threads: vec![],
        };
        let start = Instant::now();
        for lane in 0..n {
            let (sender, rx) = mpsc::channel::<Request>();
            let (store, ack, tx) = (store.clone(), ready.clone(), tx.clone());
            let [module, init, run, root] = spec.clone();
            let thread = std::thread::Builder::new()
                .name(format!("reader-{lane}"))
                .stack_size(16 << 20)
                .spawn(move || {
                    let tid = std::thread::current().id();
                    let init_host = || -> Result<RbelHost> {
                        let mut host = RbelHost::new()?;
                        bind(&mut host, store, false);
                        host.load_document(std::path::Path::new(&module))?;
                        host.eval_text_value(&init, &root)?;
                        Ok(host)
                    };
                    let mut host = match init_host() {
                        Ok(host) => host,
                        Err(err) => {
                            let _ = ack.send(Err(err));
                            return;
                        }
                    };
                    let stats = host
                        .evaluator
                        .snapshots
                        .shared
                        .as_ref()
                        .unwrap()
                        .stats
                        .clone();
                    trace(format!("lane {lane} {tid:?} {}", stats.csv()));
                    if ack.send(Ok(())).is_err() {
                        return;
                    }
                    drop(ack);
                    // Keep draining accepted jobs after a panic, but never touch a
                    // possibly inconsistent evaluator again.
                    let mut poisoned = false;
                    for req in rx {
                        let mut result = None;
                        if !poisoned && !req.cancelled.load(Ordering::Relaxed) {
                            stats.reset();
                            let [root, version, key] = &req.args;
                            let slot = req.slot;
                            trace(format!("begin {lane} {tid:?} {slot} {root} {version}"));
                            let deadline = Instant::now() + Duration::from_secs(60);
                            host.evaluator.snapshots.deadline = Some(deadline);
                            let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                || -> Result<Vec<u8>> {
                                    let value =
                                        host.eval_text_arguments(&run, &[root, version, key])?;
                                    host.evaluator.encode_graph(&value.0, true, false)
                                },
                            ));
                            host.evaluator.snapshots.deadline = None;
                            if Instant::now() >= deadline {
                                poisoned = true;
                            }
                            match read {
                                Ok(Ok(bytes)) if !poisoned && bytes.len() <= MAX_BYTES => {
                                    result = Some(bytes)
                                }
                                Ok(Err(err)) => trace(format!("failure {lane} {err}")),
                                Err(_) => {
                                    poisoned = true;
                                }
                                _ => {}
                            }
                            trace(format!(
                                "end {lane} {tid:?} {slot} {root} {version} {} {}",
                                stats.csv(),
                                result.as_ref().map_or(0, Vec::len)
                            ));
                        }
                        if tx.send((req.id, result)).is_err() {
                            break;
                        }
                    }
                })
                .map_err(|e| e.to_string())?;
            pool.lanes.push(sender);
            pool.threads.push(thread);
        }
        drop(ready);
        for _ in 0..n {
            started.recv().map_err(|_| "reader startup failed")??;
        }
        trace(format!("pool {n} {}", start.elapsed().as_micros()));
        Ok(pool)
    }
}

pub(super) fn dispatch(e: &mut Evaluator, op: &str, arg: &Value, n: usize) -> Result<Value> {
    let arena = e.snapshots.shared.as_ref().unwrap();
    match op {
        "shared" if arena.writer => Ok(symbol("t")),
        "append" if arena.writer => {
            let bytes = e.encode_graph(arg, true, false)?;
            if bytes.len() > MAX_BYTES {
                return Err("block too large".into());
            }
            arena
                .stats
                .output
                .set(arena.stats.output.get() + bytes.len() as u64);
            arena.stats.writes.set(arena.stats.writes.get() + 1);
            Ok(text_value(&arena.store.append_bytes(bytes)))
        }
        "fetch" => {
            let block = arena.store.get_bytes(&bel_text(arg.clone())?)?;
            arena
                .stats
                .input
                .set(arena.stats.input.get() + block.len() as u64);
            arena.stats.reads.set(arena.stats.reads.get() + 1);
            Evaluator::decode_data(&block)
        }
        "start" if arena.writer && e.snapshots.readers.is_none() => {
            let spec = proper_list(arg.clone())?
                .into_iter()
                .map(bel_text)
                .collect::<Result<Vec<_>>>()?;
            trace(format!(
                "seed {} {}",
                arena.store.count(),
                arena.stats.csv()
            ));
            arena.stats.reset();
            e.snapshots.readers = Some(Readers::start(
                n,
                arena.store.clone(),
                spec.try_into()
                    .map_err(|_| "expected reader specification")?,
            )?);
            Ok(symbol("t"))
        }
        _ => Ok(Value::Nil),
    }
}

pub(super) fn submit(s: &mut Scheduler, reads: Vec<Value>, callbacks: Vec<Value>) -> Result<Value> {
    let Some(pool) = &s.readers else {
        return Ok(Value::Nil);
    };
    let mut jobs = Vec::new();
    for read in reads {
        let [root, version, key]: [String; 3] = proper_list(read)?
            .into_iter()
            .map(bel_text)
            .collect::<Result<Vec<_>>>()?
            .try_into()
            .map_err(|_| "expected pinned request")?;
        let slot = key.parse::<usize>().map_err(|_| "expected slot key")?;
        jobs.push((slot, [root, version, key]));
    }
    let arena = s.shared.as_ref().unwrap();
    let size: usize = jobs
        .iter()
        .flat_map(|(_, args)| args)
        .map(String::len)
        .sum();
    trace(format!(
        "publish {} {} {} {} {}",
        jobs.len(),
        jobs[0].1[0],
        size,
        arena.store.count(),
        arena.stats.csv()
    ));
    arena.stats.reset();
    for ((slot, args), callback) in jobs.into_iter().zip(callbacks) {
        s.next += 1;
        let id = s.next;
        let cancelled = Arc::new(AtomicBool::new(false));
        let lane = slot % pool.lanes.len();
        pool.lanes[lane]
            .send(Request {
                id,
                slot,
                args,
                cancelled: cancelled.clone(),
            })
            .map_err(|_| "reader stopped")?;
        s.pending.insert(id, (callback, cancelled));
    }
    Ok(symbol("t"))
}
