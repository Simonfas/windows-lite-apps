use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets/taskmanager.rc");
    println!("cargo:rerun-if-changed=assets/taskmanager.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("taskmanager.res");
    let status = Command::new("rc.exe").current_dir("assets")
        .arg("/nologo").arg("/fo").arg(&out).arg("taskmanager.rc")
        .status().expect("Windows SDK resource compiler rc.exe is required");
    assert!(status.success(), "Icon resource compilation failed");
    println!("cargo:rustc-link-arg-bin=TaskManagerLite10={}", out.display());
}
