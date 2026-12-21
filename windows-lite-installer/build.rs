use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String, PathBuf)>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            walk(root, &path, out);
        } else if file_type.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            let mut components = relative.components();
            let Some(first) = components.next() else {
                continue;
            };
            let folder = first.as_os_str().to_string_lossy().into_owned();
            let inner: PathBuf = components.collect();
            if inner.as_os_str().is_empty() {
                continue;
            }
            out.push((
                folder,
                inner.to_string_lossy().replace('\\', "/"),
                path.clone(),
            ));
        }
    }
}

/// Emits a payload index for one edition and architecture, so each installer
/// embeds only its own edition's applications and only its own architecture.
fn emit(payload_root: &Path, folder: &str, output: &str) {
    let dir = payload_root.join(folder);
    println!("cargo:rerun-if-changed={}", dir.display());
    if !dir.is_dir() {
        panic!(
            "payload folder {} is missing; run refresh-payload.ps1 first",
            dir.display()
        );
    }

    let mut files = Vec::new();
    walk(&dir, &dir, &mut files);
    files.sort_by(|a, b| (a.0.as_str(), a.1.as_str()).cmp(&(b.0.as_str(), b.1.as_str())));

    let mut code = String::new();
    code.push_str("pub static PAYLOAD: &[(&str, &str, &[u8])] = &[\n");
    for (folder, rel, path) in &files {
        let absolute = path.to_string_lossy().replace('\\', "/");
        code.push_str(&format!(
            "    ({folder:?}, {rel:?}, include_bytes!({absolute:?})),\n"
        ));
    }
    code.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join(output);
    fs::write(out, code).expect("write payload index");
}

fn pe_machine(bytes: &[u8]) -> Option<u16> {
    if bytes.len() < 0x40 || &bytes[..2] != b"MZ" {
        return None;
    }
    let pe = u32::from_le_bytes(bytes[0x3C..0x40].try_into().ok()?) as usize;
    if pe + 6 > bytes.len() || &bytes[pe..pe + 4] != b"PE\0\0" {
        return None;
    }
    Some(u16::from_le_bytes([bytes[pe + 4], bytes[pe + 5]]))
}

/// Compiles the tiny standalone redirector with rustc and emits an index that
/// embeds its bytes into the installer. The redirector is a separate, minimal
/// executable so that shell-launched programs do not load the full installer.
fn build_redirect(manifest_dir: &Path) {
    let source = manifest_dir.join("src").join("redirect.rs");
    let map = manifest_dir.join("src").join("replace_map.rs");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed={}", map.display());

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let relay = out_dir.join("WindowsLiteRedirect.exe");
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let target = env::var("TARGET").expect("TARGET");
    let mut command = Command::new(rustc);
    command
        .arg("--edition=2021")
        .arg("--crate-name")
        .arg("WindowsLiteRedirect")
        .arg("--crate-type")
        .arg("bin")
        .arg("--target")
        .arg(&target)
        .arg("-C")
        .arg("opt-level=s")
        .arg("-C")
        .arg("panic=abort")
        .arg("-C")
        .arg("strip=symbols")
        .arg("-o")
        .arg(&relay)
        .arg(&source);
    let status = command
        .status()
        .expect("failed to run rustc for WindowsLiteRedirect.exe");
    if !status.success() {
        panic!("failed to compile {}", source.display());
    }

    let expected = if target.starts_with("aarch64") {
        Some(0xAA64)
    } else if target.starts_with("x86_64") {
        Some(0x8664)
    } else {
        None
    };
    let bytes = fs::read(&relay).expect("read compiled redirector");
    if let Some(expected) = expected {
        let actual = pe_machine(&bytes);
        if actual != Some(expected) {
            panic!(
                "WindowsLiteRedirect.exe has unexpected PE machine {:?} for target {target} (expected 0x{expected:04X})",
                actual
            );
        }
    }

    let index = out_dir.join("redirect_payload.rs");
    let absolute = relay.to_string_lossy().replace('\\', "/");
    fs::write(
        index,
        format!("pub static RELAY_EXE: &[u8] = include_bytes!({absolute:?});\n"),
    )
    .expect("write redirect index");
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let payload = manifest_dir.join("payload");
    let _ = fs::create_dir_all(&payload);
    println!("cargo:rerun-if-changed={}", payload.display());

    build_redirect(&manifest_dir);
    emit(&payload, "win10", "payload_win10.rs");
    emit(&payload, "win11", "payload_win11.rs");
    emit(&payload, "win10-arm64", "payload_win10_arm64.rs");
    emit(&payload, "win11-arm64", "payload_win11_arm64.rs");
}
