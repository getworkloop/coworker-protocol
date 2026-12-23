set -eu
mkdir -p tmp
mkdir tmp/measure
git archive HEAD | tar -xf - -C tmp/measure
if [ -n "${FIXTURE_IMAGES:-}" ]; then
    cat >tmp/measure/coworkers/rbel-host/build.rs <<'RS'
fn main() {
 println!("cargo:rustc-cfg=rbel_startup_images");
 for flag in ["rbel_startup_images","rbel_startup_builder","rbel_compile_builder"] { println!("cargo:rustc-check-cfg=cfg({flag})"); }
 println!("cargo:rustc-env=RBEL_STARTUP_IMAGES={}",std::env::var("FIXTURE_IMAGES").unwrap());
}
RS
fi
cd tmp/measure
build_host(){
    cargo build -j 4 --locked --manifest-path projects/rbel-log/Cargo.toml --config profile.dev.package.rbel-host.opt-level=3
    cp projects/rbel-log/target/debug/rbel-log ../"$1"
}
build_host standard
cp projects/rbel-memory/heap_probe.rs projects/rbel-log/src/
python3 - <<'PY'
from pathlib import Path
p=Path('projects/rbel-log/src/main.rs')
s=p.read_text()
assert s.count('wire::bind(host);')==1
p.write_text('mod heap_probe;\n'+s.replace('wire::bind(host);','''wire::bind(host);
    let gauge=std::cell::RefCell::new(None);
    host.bind_value("meter", move |input| {
        let mut active=gauge.borrow_mut();
        match input.as_text()?.as_str() {
            "begin" if active.is_none() => *active=Some(heap_probe::Interval::start()),
            "end" if active.is_some() => drop(active.take()),
            _ => return Err("unbalanced meter".into()),
        };
        Ok(Value::text("ok"))
    });'''))
PY
build_host measured
