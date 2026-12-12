use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets/PhotoViewerLite.res");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        assert_eq!(env::var("CARGO_CFG_TARGET_ENV").as_deref(), Ok("msvc"), "The bundled Windows resource requires the MSVC target used by build.bat");
        let resource = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
            .join("assets").join("PhotoViewerLite.res");
        println!("cargo:rustc-link-arg={}", resource.display());
    }
}
