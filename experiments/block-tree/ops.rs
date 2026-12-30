use super::*;
use std::sync::Barrier;
fn page(rows: V) -> Res<Vec<(String, String)>> {
    rows.items()?
        .into_iter()
        .map(|x| {
            let a = x.items()?;
            Ok((a[0].as_text()?, a[1].as_text()?))
        })
        .collect()
}
fn random(seed: &mut u64, n: usize) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as usize % n
}
pub fn run(n: usize, w: &mut Worker, s: &Arc<Store>, r: &str) -> Res<()> {
    w.h.eval_value("(def page16 (root low) (bt/bt-range root low nil 16))")?;
    let mut seed = 17;
    let pin = Arc::new((s.clone(), r.to_owned()));
    let mut retained = Vec::new();
    for _ in 0..24 {
        let j = random(&mut seed, n - 16);
        let k = key(j * 2);
        let new = key(j * 2 + 1);
        let mut timed = |phase, f, args: &[&str]| -> Res<V> {
            w.stats.reset();
            let t = Instant::now();
            let result = w.call(f, args)?;
            let ns = t.elapsed().as_nanos();
            report(n, phase, 1, ns, w, s);
            Ok(result)
        };
        assert_eq!(timed("get", "bt/bt-get", &[r, &k])?.as_text()?, val(j));
        assert_eq!(
            page(timed("page16", "page16", &[r, &k])?)?,
            (j..j + 16)
                .map(|i| (key(i * 2), val(i)))
                .collect::<Vec<_>>()
        );
        let a = timed("insert", "bt/bt-put", &[r, &new, "fresh"])?.as_text()?;
        let b = timed("replace", "bt/bt-put", &[&a, &k, "updated"])?.as_text()?;
        let c = timed("delete", "bt/bt-delete", &[&b, &k])?.as_text()?;
        for (root, q, v) in [
            (r, &new, ""),
            (&a, &new, "fresh"),
            (&b, &k, "updated"),
            (&c, &k, ""),
            (&c, &new, "fresh"),
            (r, &k, &val(j)),
        ] {
            assert_eq!(w.call("bt/bt-get", &[root, q])?.as_text()?, v)
        }
        retained.push((b, k));
        w.stats.reset();
        let mut pins = Vec::with_capacity(4096);
        let t = Instant::now();
        for _ in 0..4096 {
            pins.push(pin.clone())
        }
        let ns = t.elapsed().as_nanos();
        std::hint::black_box(&pins);
        report(n, "pin", 4096, ns, w, s);
    }
    for (root, k) in retained {
        assert_eq!(w.call("bt/bt-get", &[&root, &k])?.as_text()?, "updated")
    }
    // Each reader restores once. Reuse its own heap before and after publication.
    let gate = Arc::new(Barrier::new(3));
    let (tx, rx) = std::sync::mpsc::channel();
    let mut threads = vec![];
    for _ in 0..2 {
        let p = pin.clone();
        let gate = gate.clone();
        let tx = tx.clone();
        let queries = (0..12)
            .map(|_| {
                let i = random(&mut seed, n);
                (key(2 * i), val(i))
            })
            .collect::<Vec<_>>();
        threads.push(
            std::thread::Builder::new()
                .stack_size(32 << 20)
                .spawn(move || -> Res<_> {
                    let mut reader = Worker::new(&p.0)?;
                    let mut results = vec![];
                    let (publish, receive) = std::sync::mpsc::channel::<String>();
                    tx.send(publish).unwrap();
                    drop(tx);
                    gate.wait();
                    for (k, _) in &queries {
                        reader.stats.reset();
                        let t = Instant::now();
                        let result = reader.call("bt/bt-get", &[&p.1, k])?;
                        results.push((t.elapsed().as_nanos(), reader.stats.csv(), result));
                    }
                    let later = receive.recv().unwrap();
                    let k = key(0);
                    assert_eq!(reader.call("bt/bt-get", &[&p.1, &k])?.as_text()?, val(0));
                    assert_eq!(
                        reader.call("bt/bt-get", &[&later, &k])?.as_text()?,
                        "published"
                    );
                    results
                        .into_iter()
                        .zip(queries)
                        .map(|((ns, c, v), (_, expected))| {
                            assert_eq!(v.as_text()?, expected);
                            Ok((ns, c))
                        })
                        .collect::<Res<Vec<_>>>()
                })
                .unwrap(),
        )
    }
    drop(tx);
    let senders = rx.into_iter().collect::<Vec<_>>();
    assert_eq!(senders.len(), 2);
    let before = s.count();
    let t = Instant::now();
    gate.wait();
    let later = w.call("bt/bt-put", &[r, &key(0), "published"])?.as_text()?;
    let blocks = s.count() - before;
    assert!(blocks < 16);
    for tx in senders {
        tx.send(later.clone()).unwrap()
    }
    let data = threads
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect::<Res<Vec<_>>>()?;
    eprintln!(
        "2x12 reads plus publication ({blocks} new blocks), old/new checks and teardown {} ns",
        t.elapsed().as_nanos()
    );
    for rows in data {
        for (ns, c) in rows {
            println!("{n},reader,1,{ns},{c},{}", s.count())
        }
    }
    Ok(())
}

pub fn test() -> Res<()> {
    use std::collections::BTreeMap;
    let s = Store::new();
    let weak = Arc::downgrade(&s);
    let token = s.append_bytes(vec![1, 2, 3]);
    let bytes = s.get_bytes(&token)?;
    assert!(Arc::ptr_eq(&bytes, &s.get_bytes(&token)?));
    assert!(Store::new().get_bytes(&token).is_err());
    let mut w = Worker::new(&s)?;
    assert!(w.call("bt/bt-get", &[&token, "k"]).is_err());
    w.h.eval_value("(set src (list \"a\" \"b\"))")?;
    let text =
        w.h.eval_value("(set handle (rbel/capability \"append\" src))")?
            .as_text()?;
    assert!(s.get_bytes(&text).is_err());
    w.h.eval_value("(set (first src) \"bad\")")?;
    w.h.eval_value("(set copy1 (rbel/capability \"read\" handle))")?;
    w.h.eval_value("(set (first copy1) \"bad\")")?;
    assert_eq!(
        w.h.eval_value("(first (rbel/capability \"read\" handle))")?
            .as_text()?,
        "a"
    );
    w.h.eval_value("(def query12 (root low high) (bt/bt-range root low high 12))")?;
    w.h.eval_value("(def queryprefix (root low) (bt/bt-prefix root low 12))")?;
    // A strict prefix sorts before its extensions. Force duplicate replacement,
    // a missing delete, half-open boundaries, and two branches of one root.
    let mut base = String::new();
    for k in ["ab", "b", "aa", "a"] {
        base = w.call("bt/bt-put", &[&base, k, k])?.as_text()?;
    }
    let replaced = w.call("bt/bt-put", &[&base, "aa", "other"])?.as_text()?;
    let removed = w.call("bt/bt-delete", &[&base, "aa"])?.as_text()?;
    let same = w.call("bt/bt-delete", &[&removed, "missing"])?.as_text()?;
    assert_eq!(w.call("bt/bt-get", &[&base, "aa"])?.as_text()?, "aa");
    assert_eq!(w.call("bt/bt-get", &[&replaced, "aa"])?.as_text()?, "other");
    assert_eq!(w.call("bt/bt-get", &[&same, "aa"])?.as_text()?, "");
    let expected = vec![
        ("a".to_owned(), "a".to_owned()),
        ("ab".to_owned(), "ab".to_owned()),
    ];
    assert_eq!(page(w.call("query12", &[&same, "a", "b"])?)?, expected);
    assert_eq!(page(w.call("queryprefix", &[&same, "a"])?)?, expected);
    assert!(page(w.call("query12", &[&same, "a", "a"])?)?.is_empty());
    assert!(page(w.call("queryprefix", &[&same, "z"])?)?.is_empty());
    w.h.eval_value("(def zeroresults (root) (bt/bt-range root nil nil 0))")?;
    assert!(page(w.call("zeroresults", &[&same])?)?.is_empty());
    let mut rng = 42;
    let mut map = BTreeMap::new();
    let mut root = String::new();
    let mut history = vec![];
    for i in 0..400 {
        let k = format!("{:03}", random(&mut rng, 120));
        if i % 11 == 0 {
            history.push((root.clone(), map.clone()))
        }
        if i % 3 == 0 {
            root = w.call("bt/bt-delete", &[&root, &k])?.as_text()?;
            map.remove(&k);
        } else {
            let v = val(i);
            root = w.call("bt/bt-put", &[&root, &k, &v])?.as_text()?;
            map.insert(k.clone(), v);
        }
        assert_eq!(
            w.call("bt/bt-get", &[&root, &k])?.as_text()?,
            map.get(&k).cloned().unwrap_or_default()
        );
        if i % 5 == 0 {
            let high = format!("{:03}", random(&mut rng, 121));
            let rows = page(w.call("query12", &[&root, &k, &high])?)?;
            assert_eq!(
                rows,
                map.iter()
                    .filter(|(x, _)| **x >= k && **x < high)
                    .take(12)
                    .map(|(a, b)| (a.clone(), b.clone()))
                    .collect::<Vec<_>>()
            );
            let p = &k[..2];
            assert_eq!(
                page(w.call("queryprefix", &[&root, p])?)?,
                map.iter()
                    .filter(|(x, _)| x.starts_with(p))
                    .take(12)
                    .map(|(a, b)| (a.clone(), b.clone()))
                    .collect::<Vec<_>>()
            );
        }
    }
    for (r, m) in history {
        let b = w.call("bt/bt-put", &[&r, "000", "branch"])?.as_text()?;
        assert_eq!(w.call("bt/bt-get", &[&b, "000"])?.as_text()?, "branch");
        assert_eq!(
            w.call("bt/bt-get", &[&r, "000"])?.as_text()?,
            m.get("000").cloned().unwrap_or_default()
        );
    }
    for k in map.keys() {
        root = w.call("bt/bt-delete", &[&root, k])?.as_text()?
    }
    assert_eq!(root, "");
    drop(w);
    drop(s);
    assert!(weak.upgrade().is_none());
    assert_eq!(&*bytes, &[1, 2, 3]);
    println!(
        "passed immutable boundary, release, 400 map operations, ranges, prefixes, forks and drain"
    );
    Ok(())
}
