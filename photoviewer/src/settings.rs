use std::path::PathBuf;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings { pub danish: bool, pub light: bool }
pub fn directory() -> std::io::Result<PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA").ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound,"LOCALAPPDATA"))?;
    Ok(PathBuf::from(root).join("PhotoViewerLite"))
}
impl Settings {
    fn parse(s: &str) -> Self {
        let mut v = Self::default();
        for line in s.lines() { match line.trim() { "language=da" => v.danish=true, "language=en" => v.danish=false, "theme=light" => v.light=true, "theme=dark" => v.light=false, _=>{} } }
        v
    }
    pub fn load() -> Self { directory().ok().and_then(|d| std::fs::read_to_string(d.join("settings.ini")).ok()).map(|s|Self::parse(&s)).unwrap_or_default() }
    pub fn save(self) -> std::io::Result<()> {
        let d=directory()?; std::fs::create_dir_all(&d)?;
        std::fs::write(d.join("settings.ini"),format!("language={}\ntheme={}\n",if self.danish{"da"}else{"en"},if self.light{"light"}else{"dark"}))
    }
    pub fn tr<'a>(self, en:&'a str, da:&'a str)->&'a str { if self.danish{da}else{en} }
}
#[cfg(test)] mod tests { use super::*; #[test] fn default_english_dark(){assert_eq!(Settings::parse(""),Settings{danish:false,light:false});} #[test] fn settings_roundtrip(){assert_eq!(Settings::parse("language=da\ntheme=light\n"),Settings{danish:true,light:true});} }
