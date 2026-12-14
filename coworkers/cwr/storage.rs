// One binding per canonical checkout path. All clients of a graph, even
// from other checkouts, use the same lock around an RBel read/modify/write.
use cwp_db::{
    serde_json::{self, json, Value},
    Store,
};
use rbel_host::RbelHost;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    rc::Rc,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn directory(path: &Path) -> Result<()> {
    fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(path)?;
    Ok(())
}

fn lock(dir: &Path) -> Result<File> {
    let file = File::options()
        .create(true)
        .append(true)
        .open(dir.join("lock"))?;
    file.lock()?;
    Ok(file)
}

pub const UNBOUND: &str = "no graph bound yet; send a message or use cwr graph bind --id ID";

// The lock remains held until after unlink. An interrupted worker can
// leave a file behind, but the kernel releases its lock for the retry.
struct ResponseLock {
    _file: File,
    path: PathBuf,
}

impl Drop for ResponseLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

pub struct Graph {
    pub id: String,
    dir: PathBuf,
    store: Store,
    guard: Option<File>,
    revisions: BTreeMap<String, i64>,
}

fn query(store: &mut Store, input: Value) -> Result<Value> {
    Ok(serde_json::from_str(&store.request(&input.to_string())?)?)
}

impl Graph {
    pub fn select(bind: Option<&str>, create: bool) -> Result<Self> {
        let base = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
            .ok_or("Set XDG_DATA_HOME or HOME")?
            .join("coworker-protocol/cwr");
        let checkout = env::current_dir()?
            .canonicalize()?
            .into_os_string()
            .into_string()
            .map_err(|_| "expected UTF-8 checkout path")?;
        directory(&base)?;
        let _registry = lock(&base)?;
        let path = base.join("bindings.json");
        let mut bindings: BTreeMap<String, String> = match fs::read(&path) {
            Ok(data) => serde_json::from_slice(&data)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(e.into()),
        };
        let existing = bind.or_else(|| bindings.get(&checkout).map(String::as_str));
        let id = match existing {
            Some(id) if id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit()) => {
                id.to_owned()
            }
            Some(_) => return Err("invalid graph ID".into()),
            None if create => {
                let mut bytes = [0; 16];
                File::open("/dev/urandom")?.read_exact(&mut bytes)?;
                format!("{:032x}", u128::from_be_bytes(bytes))
            }
            None => return Err(UNBOUND.into()),
        };
        let dir = base.join("graphs").join(&id);
        let db = dir.join("graph.sqlite");
        if existing.is_none() {
            directory(&base.join("graphs"))?;
            fs::DirBuilder::new().mode(0o700).create(&dir)?;
        } else if !db.metadata().is_ok_and(|m| m.is_file() && m.len() > 0) {
            return Err(format!("missing graph {id} at {}", db.display()).into());
        }
        let mut store = Store::open(&db)?;
        let root = format!("cwp://local/graphs/{id}");
        if existing.is_none() {
            query(
                &mut store,
                json!({"op":"batch","records":[{"ref":root,"kind":"graph","props":{"checkpoint":"0"}}]}),
            )?;
        } else if query(&mut store, json!({"op":"get","ref":root}))?["kind"] != "graph" {
            return Err("graph identity mismatch".into());
        }
        if bindings.get(&checkout) != Some(&id) {
            bindings.insert(checkout, id.clone());
            let temp = base.join("bindings.next");
            let mut output = File::create(&temp)?;
            output.write_all(&serde_json::to_vec(&bindings)?)?;
            output.sync_all()?;
            fs::rename(temp, path)?;
        }
        Ok(Self {
            id,
            dir,
            store,
            guard: None,
            revisions: BTreeMap::new(),
        })
    }

    fn root(&self) -> String {
        format!("cwp://local/graphs/{}", self.id)
    }

    fn load(&mut self) -> Result<String> {
        if self.guard.is_none() {
            self.guard = Some(lock(&self.dir)?);
        }
        let nodes = query(&mut self.store, json!({"op":"nodes"}))?;
        let mut rows = vec![Value::Null];
        self.revisions.clear();
        for node in nodes.as_array().ok_or("expected stored nodes")? {
            let key = node["ref"].as_str().ok_or("missing reference")?;
            self.revisions.insert(
                key.to_owned(),
                node["revision"].as_i64().ok_or("missing revision")?,
            );
            if key == self.root() {
                rows[0] = node["props"]["checkpoint"].clone();
            } else {
                let data = node["props"]["data"]
                    .as_array()
                    .ok_or("invalid CWR record")?;
                rows.push(Value::String(serde_json::to_string(data)?));
            }
        }
        if rows[0] == "0" && rows.len() == 1 {
            return Ok("[]".into());
        }
        if rows[0]
            .as_str()
            .and_then(|s| s.parse::<u64>().ok())
            .is_none()
        {
            return Err("invalid graph checkpoint".into());
        }
        Ok(serde_json::to_string(&rows)?)
    }

    fn save(&mut self, input: &str) -> Result<String> {
        if self.guard.is_none() {
            return Err("load the graph before writing".into());
        }
        let payload: Value = serde_json::from_str(input)?;
        let (checkpoint, rows) = payload
            .as_array()
            .and_then(|a| a.split_first())
            .ok_or("invalid commit")?;
        let root = self.root();
        let mut batch = vec![
            json!({"ref":root,"kind":"graph","expected":self.revisions[&root],"props":{"checkpoint":checkpoint}}),
        ];
        let resource = |key: &str| format!("{root}/resources/{}", hex(key));
        for row in rows {
            let [kind, key, conversation, reply, data, version]: [String; 6] =
                serde_json::from_value(row.clone())?;
            let reference = if kind == "request" {
                format!("{root}/requests/{}", hex(&key))
            } else {
                resource(&key)
            };
            let expected = self.revisions.get(&reference).copied().unwrap_or(0);
            let data: Value = serde_json::from_str(&data)?;
            batch.push(
                json!({"ref":reference,"kind":kind,"expected":expected,"props":{"data":data}}),
            );
            if !conversation.is_empty() {
                batch.push(json!({"ref":format!("{reference}/placement"),"kind":"message",
                    "source":resource(&conversation),"target":reference,"position":version.parse::<i64>()?}));
            }
            if !reply.is_empty() {
                batch.push(json!({"ref":format!("{reference}/reply"),"kind":"reply_to",
                    "source":reference,"target":resource(&reply)}));
            }
        }
        let revisions = query(&mut self.store, json!({"op":"batch","records":batch}))?;
        for (i, row) in batch.iter().enumerate() {
            self.revisions.insert(
                row["ref"].as_str().unwrap().to_owned(),
                revisions[i].as_i64().unwrap(),
            );
        }
        Ok("true".into())
    }

    pub fn attach(self, host: &mut RbelHost) {
        // Hold one response lock across the unlocked provider call. A
        // second client can still post, but cannot retry this live turn.
        let dir = self.dir.clone();
        let claim = RefCell::new(None);
        host.bind("cwr.claim", move |input| {
            let number: String = serde_json::from_str(input).map_err(|e| e.to_string())?;
            let id = number.parse::<u64>().map_err(|e| e.to_string())?;
            let path = dir.join(format!("response-{id}.lock"));
            let file = File::options()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(|e| e.to_string())?;
            match file.try_lock() {
                Ok(()) => {
                    claim.replace(Some(ResponseLock { _file: file, path }));
                    Ok("true".into())
                }
                Err(std::fs::TryLockError::WouldBlock) => Ok("false".into()),
                Err(e) => Err(e.to_string()),
            }
        });
        let state = Rc::new(RefCell::new(self));
        let reader = state.clone();
        host.bind("cwr.load", move |_| {
            reader.borrow_mut().load().map_err(|e| e.to_string())
        });
        let writer = state.clone();
        host.bind("cwr.save", move |input| {
            writer.borrow_mut().save(input).map_err(|e| e.to_string())
        });
        host.bind("cwr.unlock", move |_| {
            state.borrow_mut().guard = None;
            Ok("true".into())
        });
    }
}

fn hex(key: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(key.len() * 2);
    for byte in key.bytes() {
        write!(out, "{byte:02x}").unwrap();
    }
    out
}
