#![cfg(feature = "scheduling")]

use rbel_host::{
    processes::{Policy, Processes},
    Event,
};
use std::{num::NonZeroUsize, process::Command};

// Evaluate the same trusted expression on a native host, in-process WASM
// and a disposable worker. Compare effect order and return data, not costs.
const FORM: &str = r#"(let text (rbel/capability 'query "clé")
  (rbel/capability 'propose (append text "!")))"#;

fn native(quantum: usize) -> Vec<String> {
    let mut p = Processes::new(
        NonZeroUsize::MIN,
        NonZeroUsize::new(quantum).unwrap(),
        2,
        64,
    );
    let policy = Policy {
        grants: ["query".into(), "propose".into()].into(),
        fuel: 2_000_000,
        ..Default::default()
    };
    let pid = p.launch(FORM, policy, None).unwrap();
    let mut transcript = Vec::new();
    while let Some((id, event)) = p.tick() {
        assert_eq!(id, pid);
        match event {
            Event::Suspended => (),
            Event::Waiting {
                capability,
                input,
                token,
            } => {
                assert!(p.authorized(pid, &token));
                assert!(p.tick().is_none());
                transcript.push(format!("{capability} {input}"));
                assert!(p.reply(token.clone(), Ok(input)));
                assert!(!p.reply(token, Ok("stale".into())));
            }
            Event::ExpressionComplete(_, value) => {
                transcript.push(format!("ok {}", value.as_text().unwrap()))
            }
            Event::Failed(e) => panic!("{e}"),
            _ => panic!("unexpected event"),
        }
    }
    assert_eq!(p.outstanding(), 0);
    transcript
}

#[test]
#[ignore = "requires Deno JSPI and RBEL_WASM from build-wasm.sh"]
fn identical_effects_and_return_across_placements() {
    let wasm = std::fs::canonicalize(std::env::var_os("RBEL_WASM").unwrap()).unwrap();
    for quantum in [1024, 65_536] {
        let expected = native(quantum);
        assert_eq!(expected, ["query clé", "propose clé!", "ok clé!"]);
        let output = Command::new("deno")
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
            .arg("run")
            .arg(format!(
                "--allow-read={},areas/rbel/integrations/typescript",
                wasm.display()
            ))
            .arg("coworkers/rbel-host/tests/process_parity.ts")
            .arg(&wasm)
            .arg(FORM)
            .arg(quantum.to_string())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let transcript = String::from_utf8(output.stdout).unwrap();
        assert_eq!(
            transcript.lines().collect::<Vec<_>>(),
            [expected.clone(), expected].concat()
        );
    }
}
