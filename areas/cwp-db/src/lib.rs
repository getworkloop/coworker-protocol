//! Current-state SQLite graph storage. A trusted host chooses the database
//! path. Requests carry data, never SQL or access to other database files.
pub use serde_json;

use rusqlite::{params, Connection, ErrorCode, OptionalExtension, TransactionBehavior};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::{
    path::Path,
    time::{Duration, Instant},
};

type DbResult<T> = Result<T, Box<dyn std::error::Error>>;
const TIMEOUT: Duration = Duration::from_secs(5);
const APP_ID: i32 = i32::from_be_bytes(*b"CWPD");

pub struct Store(Connection);

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Batch {
        records: Vec<Record>,
    },
    Get {
        #[serde(rename = "ref")]
        key: String,
    },
    Nodes {
        kind: Option<String>,
    },
    Edges {
        #[serde(rename = "ref")]
        key: String,
        kind: String,
        #[serde(default)]
        incoming: bool,
        limit: Option<u32>,
        #[serde(default)]
        offset: u32,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    #[serde(rename = "ref")]
    key: String,
    kind: String,
    #[serde(default)]
    props: Map<String, Value>,
    #[serde(default)]
    expected: i64,
    source: Option<String>,
    target: Option<String>,
    position: Option<i64>,
}

// Inspect format markers in a single snapshot so simultaneous opens
// cannot observe another client's initialization half-way through.
fn initialized(db: &Connection) -> DbResult<bool> {
    let markers = db.query_row(
        "SELECT application_id, user_version, EXISTS(SELECT 1 FROM sqlite_schema)
         FROM pragma_application_id, pragma_user_version",
        [],
        |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, i32>(1)?,
                row.get::<_, bool>(2)?,
            ))
        },
    )?;
    match markers {
        (APP_ID, 1, true) => Ok(true),
        (0, 0, false) => Ok(false),
        _ => Err("unsupported CWP-DB store".into()),
    }
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        Self::initialize(path).map_err(|e| e.to_string())
    }

    fn initialize(path: &Path) -> DbResult<Self> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(TIMEOUT)?;
        db.pragma_update(None, "foreign_keys", true)?;
        let ready = initialized(&db)?;
        // Changing journal mode on simultaneous first opens can return BUSY
        // without invoking SQLite's busy handler. Retry just this setup step.
        let start = Instant::now();
        loop {
            match db.query_row("PRAGMA journal_mode=WAL", [], |r| r.get::<_, String>(0)) {
                Err(e)
                    if e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                        && start.elapsed() < TIMEOUT =>
                {
                    std::thread::sleep(Duration::from_millis(10))
                }
                result => {
                    if result? != "wal" {
                        return Err("WAL unavailable".into());
                    }
                    break;
                }
            }
        }
        if !ready {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            if !initialized(&tx)? {
                tx.execute_batch(include_str!("schema.sql"))?;
                tx.pragma_update(None, "application_id", APP_ID)?;
                tx.pragma_update(None, "user_version", 1)?;
            }
            tx.commit()?;
        }
        Ok(Self(db))
    }

    pub fn request(&mut self, input: &str) -> Result<String, String> {
        self.dispatch(input).map_err(|e| e.to_string())
    }

    fn dispatch(&mut self, input: &str) -> DbResult<String> {
        let db = &mut self.0;
        match serde_json::from_str(input)? {
            Request::Batch { records } => {
                let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let mut revisions = Vec::with_capacity(records.len());
                for record in records {
                    revisions.push(record.write(&tx)?);
                }
                tx.commit()?;
                Ok(serde_json::to_string(&revisions)?)
            }
            Request::Get { key } => {
                validate_ref(&key)?;
                let result = db
                    .query_row(
                        "WITH id AS (SELECT ref_id FROM ref_bindings WHERE canonical_ref=?1)
                     SELECT record FROM node_records JOIN id USING (ref_id)
                     UNION ALL SELECT record FROM edge_records JOIN id USING (ref_id)",
                        [&key],
                        |r| r.get(0),
                    )
                    .optional()?;
                Ok(result.unwrap_or_else(|| "null".into()))
            }
            Request::Nodes { kind: Some(kind) } => records(
                db,
                "SELECT record FROM node_records WHERE kind=?1 ORDER BY ref_id",
                [kind],
            ),
            Request::Nodes { kind: None } => {
                records(db, "SELECT record FROM node_records ORDER BY ref_id", [])
            }
            Request::Edges {
                key,
                kind,
                incoming,
                limit,
                offset,
            } => {
                validate_ref(&key)?;
                let endpoint = if incoming { "target_id" } else { "source_id" };
                records(
                    db,
                    &format!(
                        "SELECT record FROM edge_records
                     WHERE {endpoint}=(SELECT ref_id FROM ref_bindings WHERE canonical_ref=?1)
                       AND kind=?2 ORDER BY position,ref_id LIMIT ?3 OFFSET ?4"
                    ),
                    params![key, kind, limit.map(i64::from).unwrap_or(-1), offset],
                )
            }
        }
    }
}

// Each read uses one snapshot. The views already return complete JSON objects.
fn records(db: &Connection, sql: &str, params: impl rusqlite::Params) -> DbResult<String> {
    let mut stmt = db.prepare_cached(sql)?;
    let mut rows = stmt.query(params)?;
    let mut result = String::from("[");
    while let Some(row) = rows.next()? {
        if result.len() > 1 {
            result.push(',');
        }
        result.push_str(row.get_ref(0)?.as_str()?);
    }
    result.push(']');
    Ok(result)
}

fn validate_ref(key: &str) -> DbResult<()> {
    if !key.starts_with("cwp://")
        || key.len() == 6
        || key.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("expected a cwp:// reference".into());
    }
    Ok(())
}

fn bind(db: &Connection, key: &str) -> DbResult<i64> {
    validate_ref(key)?;
    db.prepare_cached(
        "INSERT INTO ref_bindings(canonical_ref) VALUES (?1) ON CONFLICT DO NOTHING",
    )?
    .execute([key])?;
    Ok(db
        .prepare_cached("SELECT ref_id FROM ref_bindings WHERE canonical_ref=?1")?
        .query_row([key], |r| r.get(0))?)
}

impl Record {
    fn write(self, db: &Connection) -> DbResult<i64> {
        if self.kind.is_empty() || self.expected < 0 {
            return Err("invalid kind or expected revision".into());
        }
        let id = bind(db, &self.key)?;
        let props = serde_json::to_string(&self.props)?;
        // Revision zero means create only. An update replaces properties and
        // edge position while preserving the object's kind and endpoints.
        let changed = match (self.source, self.target, self.position) {
            (None, None, None) if self.expected == 0 => db
                .prepare_cached(
                    "INSERT INTO nodes(ref_id,kind,props,revision) VALUES(?1,?2,jsonb(?3),1)
                 ON CONFLICT(ref_id) DO NOTHING",
                )?
                .execute(params![id, self.kind, props])?,
            (None, None, None) => db
                .prepare_cached(
                    "UPDATE nodes SET props=jsonb(?3),revision=revision+1
                 WHERE ref_id=?1 AND kind=?2 AND revision=?4",
                )?
                .execute(params![id, self.kind, props, self.expected])?,
            (Some(source), Some(target), position) => {
                let source = bind(db, &source)?;
                let target = bind(db, &target)?;
                let position = position.unwrap_or(0);
                if self.expected == 0 {
                    db.prepare_cached(
                        "INSERT INTO edges(ref_id,kind,props,source_id,target_id,position,revision)
                         VALUES(?1,?2,jsonb(?3),?4,?5,?6,1) ON CONFLICT DO NOTHING",
                    )?
                    .execute(params![id, self.kind, props, source, target, position])?
                } else {
                    db.prepare_cached(
                        "UPDATE edges SET props=jsonb(?3),position=?6,revision=revision+1
                         WHERE ref_id=?1 AND kind=?2 AND source_id=?4 AND target_id=?5 AND revision=?7"
                    )?.execute(params![id,self.kind,props,source,target,position,self.expected])?
                }
            }
            _ => return Err("edges require both source and target".into()),
        };
        if changed == 0 {
            return Err(format!("revision-conflict: {}", self.key).into());
        }
        Ok(self.expected + 1)
    }
}

#[cfg(test)]
mod tests;
