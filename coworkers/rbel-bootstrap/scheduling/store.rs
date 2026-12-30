use host::{RbelHost, RbelValue as V};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::{
    atomic::{AtomicU64, Ordering::Relaxed},
    Arc, RwLock,
};

#[derive(Default)]
pub struct Stats {
    pub reads: Cell<u64>,
    pub writes: Cell<u64>,
    pub input: Cell<u64>,
    pub output: Cell<u64>,
}
impl Stats {
    pub fn reset(&self) {
        self.reads.set(0);
        self.writes.set(0);
        self.input.set(0);
        self.output.set(0)
    }
    pub fn csv(&self) -> String {
        format!(
            "{},{},{},{}",
            self.reads.get(),
            self.writes.get(),
            self.input.get(),
            self.output.get()
        )
    }
}

// Finite proper lists and UTF-8 text only. Nil and empty text coincide in Bel.
fn encode(x: V, b: &mut Vec<u8>, depth: usize) -> Result<(), String> {
    if depth > 64 || b.len() > 1 << 20 {
        return Err("oversized payload".into());
    }
    if x.is_text() {
        let s = x.as_text()?;
        b.push(1);
        b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        b.extend(s.as_bytes())
    } else {
        let items = x.items()?;
        b.push(0);
        b.extend(u32::try_from(items.len()).unwrap().to_le_bytes());
        for i in items {
            encode(i, b, depth + 1)?
        }
    }
    Ok(())
}
// Only decode our own sealed bytes.
fn decode(b: &mut &[u8]) -> V {
    let text = b[0] == 1;
    let n = u32::from_le_bytes(b[1..5].try_into().unwrap()) as usize;
    *b = &b[5..];
    if text {
        let s = V::text(std::str::from_utf8(&b[..n]).unwrap());
        *b = &b[n..];
        s
    } else {
        V::list((0..n).map(|_| decode(b)).collect())
    }
}
static NEXT: AtomicU64 = AtomicU64::new(1);
pub struct Store {
    prefix: String,
    blocks: RwLock<Vec<(bool, Arc<[u8]>)>>,
}
impl Store {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            prefix: format!("b{:x}.", NEXT.fetch_add(1, Relaxed)),
            blocks: Default::default(),
        })
    }
    pub fn count(&self) -> usize {
        self.blocks.read().unwrap().len()
    }
    fn append(&self, encoded: bool, bytes: Vec<u8>) -> String {
        let mut blocks = self.blocks.write().unwrap();
        let i = blocks.len();
        blocks.push((encoded, bytes.into()));
        format!("{}{:x}", self.prefix, i)
    }
    fn get(&self, encoded: bool, token: &str) -> Result<Arc<[u8]>, String> {
        let id = token
            .strip_prefix(&self.prefix)
            .and_then(|x| usize::from_str_radix(x, 16).ok())
            .ok_or("invalid ref")?;
        let blocks = self.blocks.read().unwrap();
        let (kind, bytes) = blocks.get(id).ok_or("missing block")?;
        if *kind != encoded {
            return Err("wrong block type".into());
        }
        Ok(bytes.clone())
    }
    pub fn append_bytes(&self, bytes: Vec<u8>) -> String {
        self.append(false, bytes)
    }
    pub fn get_bytes(&self, token: &str) -> Result<Arc<[u8]>, String> {
        self.get(false, token)
    }
    pub fn bind(self: &Arc<Self>, h: &mut RbelHost) -> Rc<Stats> {
        let stats = Rc::new(Stats::default());
        let s = self.clone();
        let c = stats.clone();
        h.bind_value("append", move |v| {
            let mut bytes = vec![];
            encode(v, &mut bytes, 0)?;
            if bytes.len() > 1 << 20 {
                return Err("oversized block".into());
            }
            c.writes.set(c.writes.get() + 1);
            c.output.set(c.output.get() + bytes.len() as u64);
            Ok(V::text(&s.append(true, bytes)))
        });
        let s = self.clone();
        let c = stats.clone();
        h.bind_value("read", move |v| {
            let token = v.as_text()?;
            let bytes = s.get(true, &token)?;
            c.reads.set(c.reads.get() + 1);
            c.input.set(c.input.get() + bytes.len() as u64);
            Ok(decode(&mut &bytes[..]))
        });
        stats
    }
}
