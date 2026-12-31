#[path = "../../coworkers/rbel-bootstrap/scheduling/store.rs"]
mod store;
use host::{RbelHost, RbelValue as V};
use std::{cell::Cell, rc::Rc, sync::Arc, time::Instant};
use store::Store;

// Only generic text transport. Chunk boundaries are Unicode scalars,
// identical to the former RBel take/drop loop.
fn split_text(value: V) -> Result<V, String> {
    let text = value.as_text()?;
    let mut start = 0;
    let mut parts = Vec::new();
    for (offset, _) in text.char_indices().skip(240000).step_by(240000) {
        parts.push(V::text(&text[start..offset]));
        start = offset;
    }
    parts.push(V::text(&text[start..]));
    Ok(V::list(parts))
}

fn join_text(value: V) -> Result<V, String> {
    let mut text = String::new();
    for part in value.items()? {
        text.push_str(&part.as_text()?);
    }
    Ok(V::text(&text))
}

// Bulk import only. UTF-8 lexicographic order preserves scalar order.
// The host cannot interpret or change an opaque row's payload.
fn sort_text_rows(value: V) -> Result<V, String> {
    let mut keyed = Vec::new();
    for row in value.items()? {
        let key = row.items()?.first().ok_or("missing sort key")?.as_text()?;
        keyed.push((key, row));
    }
    keyed.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(V::list(keyed.into_iter().map(|(_, row)| row).collect()))
}

fn worker(store: &Arc<Store>, doc: &str, manifest: String) -> Result<String, String> {
    let start = Instant::now();
    let mut h = RbelHost::new()?;
    host::wire::bind(&mut h);
    h.bind_value("sort-text-rows", sort_text_rows);
    h.bind_value("split-text", split_text);
    h.bind_value("join-text", join_text);
    let stats = store.bind(&mut h);
    let shared = store.clone();
    let last = Rc::new(Cell::new(start));
    h.bind_value("phase", move |v| {
        let now = Instant::now();
        println!(
            "{},{:.6},{},{},{}",
            v.as_text()?,
            now.duration_since(last.replace(now)).as_secs_f64(),
            stats.csv(),
            shared.count(),
            peak()
        );
        stats.reset();
        Ok(V::text(""))
    });
    h.bind_value("manifest", move |_| Ok(V::text(&manifest)));
    h.load_document(doc.as_ref())?;
    h.eval_value("published")?.as_text()
}

fn main() -> Result<(), String> {
    let store = Store::new();
    println!("phase,seconds,reads,writes,bytes_in,bytes_out,blocks,peak_bytes");
    let roots = worker(&store, "trial.rbel.md", String::new())?;
    if !roots.is_empty() {
        let mut docs = vec!["reader.rbel.md"];
        if std::env::var("CWR_PAIRED_ROOTS").as_deref() == Ok("1") {
            docs.push("control.rbel.md");
        }
        for doc in docs {
            let arena = store.clone();
            let manifest = roots.clone();
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || worker(&arena, doc, manifest))
                .unwrap()
                .join()
                .unwrap()?;
        }
    }
    Ok(())
}
fn peak() -> u64 {
    unsafe extern "C" {
        fn getrusage(who: i32, usage: *mut i64) -> i32;
    }
    let mut usage = [0i64; 32];
    assert_eq!(unsafe { getrusage(0, usage.as_mut_ptr()) }, 0);
    let rss = usage[4] as u64 * if cfg!(target_os = "macos") { 1 } else { 1024 };
    rss
}

#[test]
fn text_boundary() -> Result<(), String> {
    for n in [239999, 240000, 240001, 480000, 480001] {
        let text = "🦀".repeat(n);
        let chunks = split_text(V::text(&text))?;
        assert_eq!(chunks.items()?.len(), n.div_ceil(240000));
        for chunk in chunks.items()? {
            assert!(chunk.as_text()?.len() <= 960000);
        }
        assert_eq!(join_text(chunks)?.as_text()?, text);
    }
    Ok(())
}
