fn main() {
    println!("cargo:rerun-if-changed=assets/time.rc");
    println!("cargo:rerun-if-changed=assets/time.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return; }
    let res = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("time.res");
    let status = std::process::Command::new("rc.exe").arg("/nologo").arg(format!("/fo{}",res.display())).arg("assets/time.rc").status();
    if status.is_ok_and(|s|s.success()) { println!("cargo:rustc-link-arg-bin=Time={}",res.display()); }
    else { panic!("Windows resource compiler (rc.exe) failed. Install the Windows SDK and use build.bat to build Time with its icon."); }
}
