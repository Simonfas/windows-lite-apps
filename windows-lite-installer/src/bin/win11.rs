#![windows_subsystem = "windows"]

#[cfg(target_arch = "aarch64")]
mod payload {
    include!(concat!(env!("OUT_DIR"), "/payload_win11_arm64.rs"));
}

#[cfg(target_arch = "x86_64")]
mod payload {
    include!(concat!(env!("OUT_DIR"), "/payload_win11.rs"));
}

fn main() {
    std::process::exit(windows_lite_installer::run(
        windows_lite_installer::Edition::Win11,
        payload::PAYLOAD,
    ));
}
