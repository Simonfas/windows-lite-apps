fn main() {
    println!("cargo:rerun-if-changed=assets/notepad.ico");
    #[cfg(windows)] {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/notepad.ico");
        res.set("ProductName", "Windows Lite Apps - Notepad");
        res.set("InternalName", "NotepadLite");
        res.set("OriginalFilename", "NotepadLite.exe");
        res.set("FileDescription", "Notepad Lite");
        res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        res.set("FileVersion", env!("CARGO_PKG_VERSION"));
        res.compile().expect("Windows resource compiler failed. Install the Windows SDK.");
    }
}
