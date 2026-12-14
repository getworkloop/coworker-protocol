use super::*;
use serde_json::json;
use std::sync::Barrier;
use std::{fs, thread};

fn store() -> Store {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("schema.sql")).unwrap();
    Store(db)
}

fn query(db: &mut Store, req: Value) -> Value {
    serde_json::from_str(&db.request(&req.to_string()).unwrap()).unwrap()
}

#[test]
fn competing_creators_commit_only_one_create() {
    let temp = std::env::temp_dir().join(format!("cwp-db-test-{}", std::process::id()));
    fs::create_dir(&temp).unwrap();
    let path = temp.join("graph.sqlite");
    let barrier = Barrier::new(4);
    let create = json!({"op":"batch","records":[{"ref":"cwp://demo/n","kind":"note"}]}).to_string();
    thread::scope(|scope| {
        let clients: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    barrier.wait();
                    let mut db = Store::open(&path).unwrap();
                    db.request(&create)
                })
            })
            .collect();
        let mut written = 0;
        for client in clients {
            match client.join().unwrap() {
                Ok(reply) => {
                    assert_eq!(reply, "[1]");
                    written += 1;
                }
                Err(e) => assert!(e.contains("revision-conflict"), "{e}"),
            }
        }
        assert_eq!(written, 1);
    });
    let mut db = Store::open(&path).unwrap();
    assert_eq!(
        query(&mut db, json!({"op":"get","ref":"cwp://demo/n"}))["revision"],
        1
    );
    drop(db);
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn conditional_writes_and_failed_batches_preserve_identity() {
    let mut db = store();
    let note = json!({"ref":"cwp://demo/n","kind":"note","props":{"text":"初","exact":100000000000000000001u128,"a":[null,true]}});
    let create = json!({"op":"batch","records":[note]});
    assert_eq!(query(&mut db, create), json!([1]));
    let read = json!({"op":"get","ref":"cwp://demo/n"});
    assert_eq!(query(&mut db, read.clone())["props"], note["props"]);
    let update = json!({"ref":"cwp://demo/n","kind":"note","expected":1,"props":{"new":2}});
    assert_eq!(
        query(&mut db, json!({"op":"batch","records":[update]})),
        json!([2])
    );
    let failed = json!({"op":"batch","records":[{"ref":"cwp://demo/b","kind":"temp"},update]});
    assert!(db
        .request(&failed.to_string())
        .unwrap_err()
        .contains("revision-conflict"));
    assert_eq!(query(&mut db, read)["props"], json!({"new":2}));
    assert_eq!(
        db.0.query_row("SELECT COUNT(*) FROM ref_bindings", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert!(db.0.execute("DELETE FROM ref_bindings", []).is_err());
    assert!(db
        .0
        .execute(
            "UPDATE ref_bindings SET canonical_ref='cwp://demo/other'",
            []
        )
        .is_err());
}

#[test]
fn ordered_edges_have_stable_endpoints() {
    let mut db = store();
    let edge = |n| {
        json!({"kind":"item","ref":format!("cwp://e/{n}"),
        "source":"cwp://list","target":format!("cwp://n/{n}"),"position":n})
    };
    query(&mut db, json!({"op":"batch","records":[edge(2),edge(1)]}));
    let page = json!({"op":"edges","ref":"cwp://list","kind":"item","limit":1,"offset":1});
    assert_eq!(query(&mut db, page.clone())[0]["ref"], "cwp://e/2");
    let mut edit = edge(2);
    edit["expected"] = json!(1);
    edit["position"] = json!(0);
    assert_eq!(
        query(&mut db, json!({"op":"batch","records":[edit]})),
        json!([2])
    );
    assert_eq!(query(&mut db, page)[0]["ref"], "cwp://e/1");
    edit["expected"] = json!(2);
    edit["target"] = json!("cwp://n/3");
    for invalid in [
        edit,
        json!({"ref":"cwp://e/2","kind":"item"}),
        json!({"ref":"cwp://e/3","kind":"item","source":"cwp://list"}),
        json!({"ref":"invalid","kind":"item"}),
    ] {
        assert!(db
            .request(&json!({"op":"batch","records":[invalid]}).to_string())
            .is_err());
    }
    let incoming = query(
        &mut db,
        json!({"op":"edges","ref":"cwp://n/2","kind":"item","incoming":true}),
    );
    assert_eq!(
        incoming,
        json!([query(&mut db, json!({"op":"get","ref":"cwp://e/2"}))])
    );
}
