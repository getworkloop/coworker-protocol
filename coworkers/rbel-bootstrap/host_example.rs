extern crate rbel_host;
fn main() {
    let mut host = rbel_host::RbelHost::new().unwrap();
    host.bind("example.echo", |request| Ok(request.to_string()));
    let result = host.eval_json(r#"(rbel/capability "example.echo" (deprecated/json/decode "{\"message\":\"hello\"}"))"#).unwrap();
    assert_eq!(result, r#"{"message":"hello"}"#);
    let missing = host.eval_json(r#"(rbel/capability "example.missing" (deprecated/json/decode "null"))"#).unwrap_err();
    assert!(missing.contains("missing host capability: example.missing"));
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let counter = calls.clone();
    host.bind("example.fail", move |_| {
        counter.set(counter.get() + 1);
        Err("offline".into())
    });
    let failed = host.eval_json(r#"(rbel/capability "example.fail" (deprecated/json/decode "null"))"#).unwrap_err();
    assert!(failed.contains("host capability example.fail: offline"));
    assert_eq!(calls.get(), 1, "a failed capability must not be replayed");
    println!("RUST_HOST_CALLBACK_OK");
}
