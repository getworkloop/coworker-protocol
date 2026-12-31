// Only trusted, fixed RBel entrypoints. The private pipe carries data, never source.
use rbel_host::{RbelHost, RbelValue as V};
use std::collections::VecDeque;

// Serialize only presentation data. No graph handle crosses the pipe.
fn transport(v: &V) -> Result<serde_json::Value, String> {
    if let Some(name) = v.as_symbol() {
        return Ok(match name {
            "t" => serde_json::Value::Bool(true),
            _ => serde_json::Value::String(name.to_owned()),
        });
    }
    if v.is_text() {
        let s = v.as_text()?;
        return Ok(if s.is_empty() {
            serde_json::Value::Null
        } else {
            s.into()
        });
    }
    Ok(serde_json::Value::Array(
        v.items()?.iter().map(transport).collect::<Result<_, _>>()?,
    ))
}
fn main() -> Result<(), String> {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(run)
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "worker panic")?
}
fn run() -> Result<(), String> {
    let mut host = RbelHost::new()?;
    rbel_host::wire::bind(&mut host);
    if std::env::args().len() == 2 {
        return host.load_document("projects/inference/worker.rbel.md".as_ref());
    }
    host.register_resource(
        "cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d",
        "resources/packs/bfds/pack.rbel.md".as_ref(),
    )?;
    host.load_document("projects/first/runtime.rbel.md".as_ref())?;
    host.bind_value("transport", |v| Ok(V::text(&transport(&v)?.to_string())));
    let mut graphs: VecDeque<(String, usize, V)> = VecDeque::new();
    println!("ready");
    for line in std::io::stdin().lines() {
        let (graph, base, events, view): (String, usize, Vec<Vec<String>>, Vec<String>) =
            serde_json::from_str(&line.map_err(|_| "pipe")?).map_err(|_| "input")?;
        if !graph.starts_with("g-")
            || graph.len() > 70
            || !graph
                .bytes()
                .all(|b| b.is_ascii_hexdigit() || b == b'g' || b == b'-')
        {
            return Err("invalid graph".into());
        }
        let cached = graphs
            .iter()
            .position(|(k, _, _)| *k == graph)
            .and_then(|i| graphs.remove(i));
        // Rebuild from the authoritative journal on a miss or an abandoned commit.
        let (offset, state) = match cached {
            Some((_, n, s)) if n <= base => (n, s),
            _ => (0, V::list(vec![])),
        };
        if base > events.len() {
            return Err("bad revision".into());
        }
        let strings = |row: Vec<String>| V::list(row.iter().map(|s| V::text(s)).collect());
        let next = events.len();
        let args = V::list(vec![
            V::symbol(&graph),
            state,
            V::list(events.into_iter().skip(offset).map(strings).collect()),
            strings(view),
        ]);
        host.bind_value("arguments", move |_| Ok(args.clone()));
        let out = host
            .eval_value(r#"(apply first-app/run (rbel/capability "arguments" nil))"#)?
            .items()?;
        let result = out[1..]
            .iter()
            .map(V::as_text)
            .collect::<Result<Vec<_>, _>>()?;
        println!("{}", serde_json::to_string(&result).unwrap());
        graphs.push_back((graph, next, out[0].clone()));
        if graphs.len() > 8 {
            graphs.pop_front();
        }
    }
    Ok(())
}
