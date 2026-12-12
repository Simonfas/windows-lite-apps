use std::{env,path::PathBuf,process::Command};
fn main(){
 for f in ["assets/app.rc","assets/paintlite.ico","assets/app.manifest"]{println!("cargo:rerun-if-changed={f}");}
 if env::var("CARGO_CFG_TARGET_OS").as_deref()!=Ok("windows")||env::var("CARGO_CFG_TARGET_ENV").as_deref()!=Ok("msvc"){return;}
 let out=PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("paintlite.res");
 let status=Command::new("rc.exe").arg("/nologo").arg("/fo").arg(&out).arg("assets/app.rc").status().expect("Windows SDK rc.exe not found. Run build.bat or a Visual Studio Developer Command Prompt.");
 assert!(status.success(),"Resource compilation failed");
 println!("cargo:rustc-link-arg-bin=paint_lite={}",out.display());
}
