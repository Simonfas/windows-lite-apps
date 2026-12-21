fn main() {
    println!("cargo:rerun-if-changed=assets/notepad.ico");
    #[cfg(windows)] {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/notepad.ico");
        res.set("ProductName", "Windows Lite Apps - Notepad Lite 10");
        res.set("InternalName", "NotepadLite10");
        res.set("OriginalFilename", "NotepadLite10.exe");
        res.set("FileDescription", "Notepad Lite 10");
        res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        res.set("FileVersion", env!("CARGO_PKG_VERSION"));
        res.compile().expect("Windows resource compiler failed. Install the Windows SDK.");
    }
}
