use std::path::PathBuf;
use std::process::Command;

fn checked(mut command: Command) {
    let status = command.status().expect("start RBel image builder");
    assert!(status.success(), "RBel image build failed");
}

fn main() {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let bootstrap = manifest.join("../rbel-bootstrap");
    let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let mut compile = Command::new("python3");
    compile.arg("-I").arg(bootstrap.join("compile_bel.py")).arg(output.join("compiled.rs"));
    checked(compile);
    let builder_path = output.join("rbel-image-builder");
    let mut rustc = Command::new(std::env::var_os("RUSTC").unwrap());
    rustc.args(["--edition=2021", "-O", "--cfg", "rbel_startup_builder", "--cfg", "rbel_compile_builder", "-A", "dead_code", "-A", "unused_imports"])
        .env("RBEL_STARTUP_IMAGES", &output).arg(bootstrap.join("bootstrap.rs")).arg("-o").arg(&builder_path);
    checked(rustc);
    let mut builder = Command::new(&builder_path);
    builder.arg(&output);
    checked(builder);
    println!("cargo:rustc-cfg=rbel_startup_images");
    println!("cargo:rustc-check-cfg=cfg(rbel_startup_images)");
    println!("cargo:rustc-check-cfg=cfg(rbel_startup_builder)");
    println!("cargo:rustc-check-cfg=cfg(rbel_compile_builder)");
    println!("cargo:rustc-env=RBEL_STARTUP_IMAGES={}", output.display());
    println!("cargo:rerun-if-changed={}", bootstrap.display());
    println!("cargo:rerun-if-changed={}", manifest.join("../../areas/rbel").display());
    println!("cargo:rerun-if-changed={}", manifest.join("../../areas/cwp").display());
    println!("cargo:rerun-if-changed={}", manifest.join("../../areas/cwr/discovery.rbel.md").display());
    println!("cargo:rerun-if-changed={}", manifest.join("../../areas/cwr/legacy-conversations.rbel.md").display());
}
