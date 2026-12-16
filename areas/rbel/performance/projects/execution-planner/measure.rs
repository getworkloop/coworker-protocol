// Execute the tab-separated process requests emitted by four-way.rbel.md.
use std::{collections::BTreeMap, env, fs, process::Command, time::Instant};
type Stats = BTreeMap<String, u64>;
type Samples = BTreeMap<String, Vec<f64>>;

fn run(cmd: &mut Command) -> (String, String, f64) {
    let start = Instant::now();
    let out = cmd.output().expect("launch child");
    let seconds = start.elapsed().as_secs_f64();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "{cmd:?}: {stderr}\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
    (
        String::from_utf8(out.stdout).unwrap(),
        stderr.into_owned(),
        seconds,
    )
}

fn launcher(mode: &str) -> Command {
    let mut c = Command::new("coworkers/bin/rbel");
    c.env("RBEL_BUILD_MODE", mode)
        .env_remove("RBEL_PLANNER_STATS");
    c
}

fn counters(line: &str) -> Stats {
    line.split_whitespace()
        .map(|field| {
            let (key, val) = field.split_once('=').unwrap();
            (key.to_owned(), val.parse().unwrap())
        })
        .collect()
}

fn quote(text: &str) -> String {
    let mut s = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                s.push('\\');
                s.push(c)
            }
            c if c.is_control() => s.push_str(&format!("\\u{:04x}", c as u32)),
            _ => s.push(c),
        }
    }
    s.push('"');
    s
}

fn object(rows: impl Iterator<Item = (String, String)>) -> String {
    format!(
        "{{{}}}",
        rows.map(|(k, v)| format!("{}:{v}", quote(&k)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let [_, rounds, output] = args.as_slice() else {
        panic!("usage: measure ROUNDS OUTPUT.json")
    };
    let rounds: usize = rounds.parse().unwrap();
    assert!(rounds > 0);
    let (plan, _, _) = run(launcher("baseline").args([
        "--eval-with",
        "areas/rbel/performance/projects/execution-planner/four-way.rbel.md",
        &format!("(experiment {rounds})"),
    ]));
    let mut report = BTreeMap::<String, BTreeMap<String, (Stats, Samples)>>::new();
    for row in plan
        .trim_end()
        .strip_suffix("\nnil")
        .expect("incomplete experiment")
        .lines()
    {
        let fields: Vec<_> = row.split('\t').collect();
        let [phase, mode, expected, name, suffix, argv @ ..] = fields.as_slice() else {
            panic!("bad request {row}")
        };
        let mut cmd = launcher(mode);
        if *phase == "diagnose" {
            cmd.env("RBEL_PLANNER_STATS", "1");
        }
        let (out, err, wall) = run(cmd.args(argv));
        if *phase != "warm" {
            assert!(
                !err.contains("Building interpreter"),
                "rebuild during {row}"
            );
        }
        let diagnostics: Vec<_> = err
            .lines()
            .filter_map(|l| l.strip_prefix("rbel-planner "))
            .collect();
        assert_eq!(
            diagnostics.len(),
            usize::from(*phase == "diagnose"),
            "{row}: {err}"
        );
        let mut values = BTreeMap::new();
        if !suffix.is_empty() {
            assert_eq!(out.trim_end().lines().last(), Some(*suffix), "{row}");
            values.insert("wall".to_string(), wall);
        } else {
            for line in out.lines() {
                let (id, time) = line.split_once(' ').unwrap();
                let seconds: f64 = time.trim().parse().unwrap();
                assert!(
                    seconds.is_finite()
                        && seconds >= 0.
                        && values.insert(id.into(), seconds).is_none(),
                    "{line}"
                );
            }
            assert!(!values.is_empty(), "{row}");
        }
        if *phase == "warm" {
            continue;
        }
        let modes = report.entry(name.to_string()).or_default();
        if let Some((_, samples)) = modes.values().next() {
            assert!(samples.keys().eq(values.keys()), "changed IDs: {row}");
        }
        match *phase {
            "diagnose" => {
                let stats = counters(diagnostics[0]);
                for (key, value) in counters(expected) {
                    assert_eq!(stats.get(&key), Some(&value), "{row}: {stats:?}");
                }
                let samples = values.into_keys().map(|k| (k, vec![])).collect();
                assert!(modes.insert(mode.to_string(), (stats, samples)).is_none());
            }
            "measure" => {
                let (_, samples) = modes.get_mut(*mode).expect("missing diagnostic");
                for (key, value) in values {
                    samples.get_mut(&key).unwrap().push(value);
                }
            }
            _ => panic!("unknown request {row}"),
        }
    }
    assert!(!report.is_empty());
    let workloads = object(report.into_iter().map(|(name, modes)| {
        let entries = object(modes.into_iter().map(|(mode, (stats, samples))| {
            let stats = object(stats.into_iter().map(|(k, v)| (k, v.to_string())));
            let times = object(samples.into_iter().map(|(id, values)| {
                assert_eq!(values.len(), rounds);
                let mut sorted = values.clone();
                sorted.sort_by(f64::total_cmp);
                let ms = 500. * (sorted[(rounds - 1) / 2] + sorted[rounds / 2]);
                println!("{name}/{id} {mode} {ms:.5} ms");
                (id, format!("{values:?}"))
            }));
            (mode, format!("{{\"stats\":{stats},\"seconds\":{times}}}"))
        }));
        (name, entries)
    }));
    let version = |cmd: &str, args: &[&str]| quote(run(Command::new(cmd).args(args)).0.trim());
    let result = object(
        [
            ("revision", version("git", &["rev-parse", "HEAD"])),
            ("changes", version("git", &["status", "--short"])),
            ("rustc", version("rustc", &["--version"])),
            ("platform", version("uname", &["-srm"])),
            ("rounds", rounds.to_string()),
            ("workloads", workloads),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v)),
    );
    fs::write(output, result + "\n").unwrap();
}
