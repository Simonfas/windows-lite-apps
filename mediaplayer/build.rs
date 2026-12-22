use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-env-changed=MPL_SKIP_RESOURCES");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    if env::var("MPL_SKIP_RESOURCES").as_deref() == Ok("1") {
        println!("cargo:warning=Custom Windows resources disabled by MPL_SKIP_RESOURCES.");
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR missing"));
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo project path missing"));
    let rc = out.join("app.rc");
    let res = out.join("app.res");
    // Use relative ASCII filenames to avoid RC issues with non-ASCII user folders.
    fs::copy(root.join("assets/app.ico"), out.join("app.ico")).expect("Cannot stage app.ico");
    fs::copy(root.join("assets/app.manifest"), out.join("app.manifest")).expect("Cannot stage app.manifest");
    fs::write(&rc, "1 ICON \"app.ico\"\r\n1 24 \"app.manifest\"\r\n").expect("Cannot write app.rc");
    let _ = fs::remove_file(&res);
    match Command::new("rc.exe").current_dir(&out).args(["/nologo", "/foapp.res", "app.rc"]).output() {
        Ok(result) if result.status.success() && res.is_file() => {
            println!("cargo:rustc-link-arg-bin=MediaPlayerLite={}", res.display());
            println!("cargo:rustc-link-arg-bin=MediaPlayerLite=/MANIFEST:NO");
        }
        Ok(result) => {
            println!("cargo:warning=RC failed; building without custom Windows resources. Status: {}", result.status);
            eprintln!("{}{}", String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
        }
        Err(err) => println!("cargo:warning=RC unavailable ({err}); building without custom Windows resources."),
    }
}
