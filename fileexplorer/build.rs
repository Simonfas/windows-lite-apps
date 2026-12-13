use std::{env,path::PathBuf,process::Command};
fn main(){
 for name in ["app.rc","app.ico","app.manifest"]{println!("cargo:rerun-if-changed=assets/{name}");}
 if env::var("CARGO_CFG_TARGET_OS").as_deref()!=Ok("windows"){return;}
 if env::var("CARGO_CFG_TARGET_ENV").as_deref()!=Ok("msvc"){panic!("Build with the Windows MSVC Rust target using build.bat");}
 let out=PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("app.res");
 let status=Command::new("rc.exe").current_dir("assets").arg("/nologo").arg("/fo").arg(&out).arg("app.rc").status().expect("rc.exe missing. Run build.bat with Visual Studio C++ Build Tools and Windows SDK installed.");
 assert!(status.success(),"Windows resource compilation failed");
 println!("cargo:rustc-link-arg-bin=FileExplorerLite=/MANIFEST:NO");
 println!("cargo:rustc-link-arg-bin=FileExplorerLite={}",out.display());
}
