//! Opt-in, private cache for one trusted project. The log is append-only.
//! Ignore the cache on any error. Never use it to create or repair a log.
use super::{Connection, RbelHost, Result};
use ring::{digest, hmac};
use std::{
    env, fs,
    io::{Read, Write},
    path::PathBuf,
    rc::Rc,
    time::Instant,
};

const FORMAT: &[u8] = b"cwr-data-v1";
const MAX: u64 = (128 << 20) + 40;

struct Cache {
    db: Rc<Connection>,
    dir: PathBuf,
    key: hmac::Key,
}

impl Cache {
    fn prefix(&self, binding: &[u8], position: i64) -> Result<digest::Digest> {
        if position < 1 {
            return Err("invalid position".into());
        }
        let mut hash = digest::Context::new(&digest::SHA256);
        hash.update(FORMAT);
        hash.update(&(binding.len() as u64).to_le_bytes());
        hash.update(binding);
        hash.update(&position.to_le_bytes());
        let mut stmt = self
            .db
            .prepare("SELECT position,entry FROM log WHERE position <= ? ORDER BY position")?;
        let mut rows = stmt.query([position])?;
        for n in 1..=position {
            let row = rows.next()?.ok_or("truncated prefix")?;
            if row.get::<_, i64>(0)? != n {
                return Err("missing entry".into());
            }
            let entry = row.get_ref(1)?.as_str()?;
            hash.update(&(entry.len() as u64).to_le_bytes());
            hash.update(entry.as_bytes());
        }
        Ok(hash.finish())
    }

    fn load(&self, binding: &[u8]) -> Result<(i64, Vec<u8>)> {
        let mut bytes = Vec::new();
        fs::File::open(self.dir.join("state"))?
            .take(MAX + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() < 41 || bytes.len() as u64 > MAX {
            return Err("cache length".into());
        }
        let position = i64::from_le_bytes(bytes[..8].try_into()?);
        let prefix = self.prefix(binding, position)?;
        // Authenticate the prefix, revision header and all cached bytes
        // before the runtime allocates any graph values.
        let tag = bytes.split_off(bytes.len() - 32);
        bytes.splice(..8, prefix.as_ref().iter().copied());
        hmac::verify(&self.key, &bytes, &tag).map_err(|_| "unverified cache")?;
        bytes.drain(..32);
        Ok((position, bytes))
    }

    fn save(&self, binding: &[u8], position: i64, data: &[u8]) -> Result<()> {
        let prefix = self.prefix(binding, position)?;
        let mut mac = hmac::Context::with_key(&self.key);
        mac.update(prefix.as_ref());
        mac.update(data);
        let temp = self.dir.join(format!("state.{}.tmp", std::process::id()));
        let mut out = fs::File::create_new(&temp)?;
        let result = (|| {
            out.write_all(&position.to_le_bytes())?;
            out.write_all(data)?;
            out.write_all(mac.sign().as_ref())?;
            out.sync_all()?;
            fs::rename(&temp, self.dir.join("state"))
        })();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        Ok(result?)
    }
}

pub fn install(host: &mut RbelHost, db: Rc<Connection>) -> Option<&'static str> {
    let Some(dir) = env::var_os("RBEL_GRAPH_CACHE").map(PathBuf::from) else {
        return None;
    };
    if !dir.is_absolute() {
        return None;
    }
    // Publication replaces state. Never read or replace the live SQLite log,
    // even when the cache directory or database was opened through an alias.
    let dir = dir.canonicalize().ok()?;
    let log = fs::canonicalize(db.path()?).ok()?;
    match dir.join("state").canonicalize() {
        Ok(state) if state == log => return None,
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return None,
        _ => {}
    }
    let Ok(key) = fs::read(dir.join("key")) else {
        return None;
    };
    if key.len() != 32 {
        return None;
    }
    let cache = Rc::new(Cache {
        db,
        dir,
        key: hmac::Key::new(hmac::HMAC_SHA256, &key),
    });
    let reader = cache.clone();
    let build = env::var_os("RBEL_BUILD_CACHE").is_some();
    host.bind_data_cache(
        move |binding| {
            if build {
                return None;
            }
            let result = reader.load(binding).ok();
            eprintln!(
                "snapshot {}",
                if result.is_some() { "verified" } else { "miss" }
            );
            result
        },
        move |binding, position, bytes| {
            if build {
                let start = Instant::now();
                match cache.save(binding, position, bytes) {
                    Ok(()) => eprintln!(
                        "snapshot saved {position} {} {:?}",
                        bytes.len(),
                        start.elapsed()
                    ),
                    Err(_) => eprintln!("snapshot save failed"),
                }
            }
        },
    );
    Some(if build {
        "(project/open 'launch 'build)"
    } else {
        "(project/open 'launch 'read)"
    })
}
