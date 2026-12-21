use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Encoding { Utf8, Utf8Bom, Utf16Le, Utf16Be, Windows1252 }
impl Encoding { pub fn label(self) -> &'static str { match self { Self::Utf8=>"UTF-8", Self::Utf8Bom=>"UTF-8 BOM", Self::Utf16Le=>"UTF-16 LE", Self::Utf16Be=>"UTF-16 BE", Self::Windows1252=>"Windows-1252" } } }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Eol { CrLf, Lf, Cr }
impl Eol { pub fn label(self) -> &'static str { match self { Self::CrLf=>"Windows (CRLF)", Self::Lf=>"Unix (LF)", Self::Cr=>"Mac (CR)" } } }

#[derive(Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: u64, pub path: Option<PathBuf>, pub text: String, pub saved: String,
    pub markdown: bool, #[serde(default)] pub binary_preview: bool, pub encoding: Encoding, pub eol: Eol,
    pub saved_encoding: Encoding, pub saved_eol: Eol,
    #[serde(skip)] pub selection: (usize,usize),
    #[serde(skip)] pub undo: Vec<String>, #[serde(skip)] pub redo: Vec<String>,
}
impl Document {
    pub fn new(id:u64, markdown:bool)->Self { Self { id, path:None, text:String::new(), saved:String::new(), markdown, binary_preview:false, encoding:Encoding::Utf8, eol:Eol::CrLf, saved_encoding:Encoding::Utf8, saved_eol:Eol::CrLf, selection:(0,0), undo:vec![], redo:vec![] } }
    pub fn dirty(&self)->bool { !self.binary_preview && (self.text!=self.saved || self.encoding!=self.saved_encoding || self.eol!=self.saved_eol) }
    pub fn name(&self, danish:bool)->String { self.path.as_ref().and_then(|p|p.file_name()).map(|n|n.to_string_lossy().into_owned()).unwrap_or_else(|| if danish {"Uden titel".into()} else {"Untitled".into()}) }
    pub fn checkpoint(&mut self, before:String) { if before!=self.text { self.undo.push(before); let mut bytes=self.undo.iter().map(String::capacity).sum::<usize>();while self.undo.len()>1 && (self.undo.len()>64 || bytes>4*1024*1024){bytes=bytes.saturating_sub(self.undo.remove(0).capacity());}self.redo.clear(); } }
    pub fn edit(&mut self, replacement:&str) { if self.binary_preview {return;} let before=self.text.clone(); let (a,b)=ordered(self.selection); let a=a.min(self.text.chars().count()); let b=b.min(self.text.chars().count()); let ba=byte_at(&self.text,a); let bb=byte_at(&self.text,b); self.text.replace_range(ba..bb,replacement); let end=a+replacement.chars().count(); self.selection=(end,end); self.checkpoint(before); }
    pub fn selected(&self)->&str { let (a,b)=ordered(self.selection); &self.text[byte_at(&self.text,a)..byte_at(&self.text,b)] }
    pub fn wrap(&mut self, left:&str,right:&str,placeholder:&str) { if self.binary_preview {return;} let (a,_)=ordered(self.selection); let empty=self.selected().is_empty(); let middle=if empty {placeholder.to_owned()}else{self.selected().to_owned()}; self.edit(&format!("{left}{middle}{right}")); let start=a+left.chars().count(); self.selection=(start,start+middle.chars().count()); }
    pub fn lines(&mut self,prefix:&str, numbered:bool) { if self.binary_preview {return;} let (a,b)=ordered(self.selection); let ba=byte_at(&self.text,a); let bb=byte_at(&self.text,b); let start=self.text[..ba].rfind('\n').map_or(0,|p|p+1); let end=if bb>start && self.text[..bb].ends_with('\n') {bb-1} else {self.text[bb..].find('\n').map_or(self.text.len(),|p|bb+p)}; let data=self.text[start..end].split('\n').enumerate().map(|(i,l)| {let clean=strip_prefix(l); if numbered {format!("{}. {}",i+1,clean)} else {format!("{prefix}{clean}")} }).collect::<Vec<_>>().join("\n"); self.selection=(self.text[..start].chars().count(),self.text[..end].chars().count()); self.edit(&data); }
    pub fn indent(&mut self, add:bool) { if self.binary_preview {return;} let (a,b)=ordered(self.selection); let ba=byte_at(&self.text,a); let bb=byte_at(&self.text,b); let start=self.text[..ba].rfind('\n').map_or(0,|p|p+1); let end=if bb>start && self.text[..bb].ends_with('\n'){bb-1}else{self.text[bb..].find('\n').map_or(self.text.len(),|p|bb+p)}; let data=self.text[start..end].split('\n').map(|l|if add{format!("    {l}")}else{l.strip_prefix("    ").or_else(||l.strip_prefix('\t')).unwrap_or(l).to_owned()}).collect::<Vec<_>>().join("\n");self.selection=(self.text[..start].chars().count(),self.text[..end].chars().count());self.edit(&data); }
    pub fn undo(&mut self) { if self.binary_preview {return;} if let Some(t)=self.undo.pop(){self.redo.push(std::mem::replace(&mut self.text,t)); let n=self.selection.1.min(self.text.chars().count());self.selection=(n,n);} }
    pub fn redo(&mut self) { if self.binary_preview {return;} if let Some(t)=self.redo.pop(){self.undo.push(std::mem::replace(&mut self.text,t)); let n=self.selection.1.min(self.text.chars().count());self.selection=(n,n);} }
    pub fn mark_saved(&mut self){ self.saved=self.text.clone();self.saved_encoding=self.encoding;self.saved_eol=self.eol; }
}
fn strip_prefix(s:&str)->&str { let t=s.trim_start_matches('#'); if t.len()!=s.len() && t.starts_with(' ') {return &t[1..];} for p in ["- ","* ","+ ","> "] { if let Some(t)=s.strip_prefix(p){return t;} } if let Some((n,t))=s.split_once(". "){ if !n.is_empty()&&n.bytes().all(|b|b.is_ascii_digit()){return t;} } s }
pub fn ordered((a,b):(usize,usize))->(usize,usize){(a.min(b),a.max(b))}
pub fn byte_at(s:&str,n:usize)->usize{s.char_indices().nth(n).map_or(s.len(),|(i,_)|i)}
pub fn cursor_pos(s:&str,n:usize)->(usize,usize){let p=&s[..byte_at(s,n)];(p.bytes().filter(|&b|b==b'\n').count()+1,p.rsplit('\n').next().unwrap_or("").chars().count()+1)}
pub fn decode(bytes:&[u8])->Result<(String,Encoding,Eol),String>{
    let (s,enc)=if let Some(b)=bytes.strip_prefix(&[0xEF,0xBB,0xBF]) {(String::from_utf8(b.to_vec()).map_err(|e|e.to_string())?,Encoding::Utf8Bom)} else if bytes.starts_with(&[0xFF,0xFE])||bytes.starts_with(&[0xFE,0xFF]) {let le=bytes[0]==0xFF; let b=&bytes[2..]; if b.len()%2!=0{return Err("Invalid UTF-16 length".into());} let v=b.chunks_exact(2).map(|p|if le{u16::from_le_bytes([p[0],p[1]])}else{u16::from_be_bytes([p[0],p[1]])}).collect::<Vec<_>>();(String::from_utf16(&v).map_err(|e|e.to_string())?,if le{Encoding::Utf16Le}else{Encoding::Utf16Be})} else if let Ok(s)=std::str::from_utf8(bytes){(s.to_owned(),Encoding::Utf8)}else{(encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),Encoding::Windows1252)};
    if s.contains('\0'){return Err("This file contains binary data (NUL characters).".into());} let eol=if s.contains("\r\n"){Eol::CrLf}else if s.contains('\n'){Eol::Lf}else if s.contains('\r'){Eol::Cr}else{Eol::CrLf}; Ok((s.replace("\r\n","\n").replace('\r',"\n"),enc,eol))
}
// Extension-independent loading. A binary preview never writes back to its source.
pub fn open_document(path:PathBuf,id:u64)->Result<Document,String>{
    let bytes=std::fs::read(&path).map_err(|e|format!("{}: {e}",path.display()))?;
    let md=path.extension().and_then(|v|v.to_str()).is_some_and(|v|v.eq_ignore_ascii_case("md")||v.eq_ignore_ascii_case("markdown"));
    let mut d=Document::new(id,md);
    d.path=Some(path);
    match decode(&bytes){
        Ok((text,encoding,eol))=>{d.text=text;d.encoding=encoding;d.eol=eol;},
        Err(_)=>{d.binary_preview=true;d.markdown=false;d.text=binary_text_preview(&bytes);}
    }
    d.mark_saved();Ok(d)
}
fn binary_text_preview(bytes:&[u8])->String{
    const LIMIT:usize=256*1024;
    let mut text=String::from("[Read-only binary preview / Skrivebeskyttet binær visning]\n\n");
    for &b in bytes.iter().take(LIMIT){match b{b'\n'=>text.push('\n'),b'\r'=>text.push_str("\\r"),b'\t'=>text.push('\t'),32..=126=>text.push(b as char),_=>{use std::fmt::Write;let _=write!(text,"\\x{b:02X}");}}}
    if bytes.len()>LIMIT{use std::fmt::Write;let _=write!(text,"\n\n[Preview limited to {LIMIT} of {} bytes]",bytes.len());}text
}
pub fn encode(s:&str,enc:Encoding,eol:Eol)->Result<Vec<u8>,String>{let s=match eol{Eol::CrLf=>s.replace('\n',"\r\n"),Eol::Lf=>s.to_owned(),Eol::Cr=>s.replace('\n',"\r")}; Ok(match enc{Encoding::Utf8=>s.into_bytes(),Encoding::Utf8Bom=>[&[0xEF,0xBB,0xBF][..],s.as_bytes()].concat(),Encoding::Utf16Le|Encoding::Utf16Be=>{let mut b=if enc==Encoding::Utf16Le{vec![0xFF,0xFE]}else{vec![0xFE,0xFF]};for u in s.encode_utf16(){b.extend(if enc==Encoding::Utf16Le{u.to_le_bytes()}else{u.to_be_bytes()});}b},Encoding::Windows1252=>{let (b,_,err)=encoding_rs::WINDOWS_1252.encode(&s);if err{return Err("Some characters cannot be saved as Windows-1252. Choose UTF-8.".into());}b.into_owned()}})}
pub fn table(cols:usize,rows:usize)->String {let c=cols.clamp(1,20);let r=rows.clamp(1,100);let line=|cells:Vec<String>|format!("| {} |",cells.join(" | "));let mut v=vec![line((1..=c).map(|i|format!("Column {i}")).collect()),line(vec!["---".into();c])];for _ in 1..r {v.push(line(vec![" ".into();c]));}format!("\n{}\n",v.join("\n"))}
// A folded view with a byte-to-original-character boundary map only for Unicode case folding.
// ASCII search can use byte offsets directly; case-sensitive search uses original UTF-8 boundaries.
fn folded(s:&str)->(String,Vec<(usize,usize)>){let mut text=String::with_capacity(s.len());let mut boundaries=Vec::with_capacity(s.chars().count()+1);for (i,c) in s.char_indices(){boundaries.push((text.len(),i));text.extend(c.to_lowercase());}boundaries.push((text.len(),s.len()));(text,boundaries)}
fn map_boundary(map:&[(usize,usize)],offset:usize)->Option<usize>{if map.is_empty(){Some(offset)}else{map.binary_search_by_key(&offset,|v|v.0).ok().map(|i|map[i].1)}}
fn scan_matches(s:&str,q:&str,case:bool,mut visit:impl FnMut(usize,usize)->bool){if q.is_empty(){return;}let (hay,needle,map);let (h,n)=if case{(s,q)}else if s.is_ascii()&&q.is_ascii(){hay=s.to_ascii_lowercase();needle=q.to_ascii_lowercase();(&hay[..],&needle[..])}else{let (t,m)=folded(s);hay=t;needle=q.chars().flat_map(char::to_lowercase).collect::<String>();map=m;return scan_folded(&hay,&needle,&map,&mut visit);};scan_folded(h,n,&[],&mut visit);}
fn scan_folded(h:&str,n:&str,map:&[(usize,usize)],visit:&mut impl FnMut(usize,usize)->bool){if n.is_empty(){return;}let mut at=0;while let Some(i)=h[at..].find(n){let a=at+i;let b=a+n.len();if let (Some(a0),Some(b0))=(map_boundary(map,a),map_boundary(map,b)){if !visit(a0,b0){return;}}at=a+h[a..].chars().next().unwrap().len_utf8();}}
pub fn find(s:&str,q:&str,from:usize,back:bool,case:bool)->Option<(usize,usize)>{let from=byte_at(s,from);let mut first=None;let mut last=None;let mut chosen=None;scan_matches(s,q,case,|a,b|{first.get_or_insert((a,b));last=Some((a,b));if back{if a<from{chosen=Some((a,b));}}else if a>=from{chosen=Some((a,b));return false;}true});let (a,b)=chosen.or(if back{last}else{first})?;let start=s[..a].chars().count();Some((start,start+s[a..b].chars().count()))}
pub fn replace_insensitive(s:&str,q:&str,r:&str)->String{if q.is_empty(){return s.to_owned();}let mut out=String::with_capacity(s.len());let mut end=0;scan_matches(s,q,false,|a,b|{if a>=end{out.push_str(&s[end..a]);out.push_str(r);end=b;}true});out.push_str(&s[end..]);out}
pub fn clear_formatting(s:&str)->String{ s.split('\n').map(|l|strip_prefix(l).replace("**","").replace("~~","").replace('*',"").replace('`',"")).collect::<Vec<_>>().join("\n") }
#[cfg(test)] mod tests {use super::*;
#[test]fn encodings(){for enc in [Encoding::Utf8,Encoding::Utf8Bom,Encoding::Utf16Le,Encoding::Utf16Be,Encoding::Windows1252]{for e in [Eol::CrLf,Eol::Lf,Eol::Cr]{let b=encode("æøå\nHello",enc,e).unwrap();let (s,_,e2)=decode(&b).unwrap();assert_eq!(s,"æøå\nHello");assert_eq!(e,e2);}}}
#[test]fn arbitrary_extensions(){
 let dir=std::env::temp_dir().join(format!("lite-notepad-files-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
 for name in ["config.ini","script.lua","data.json","README",".gitignore","unknown.xyz","file.log","settings.env","code.rs","test.txt"]{let p=dir.join(name);std::fs::write(&p,b"hello\nworld").unwrap();let d=open_document(p.clone(),1).unwrap();assert_eq!(d.text,"hello\nworld");assert!(!d.binary_preview);assert_eq!(d.path,Some(p));}
 let p=dir.join("sample.bin");std::fs::write(&p,[0,65,255]).unwrap();let mut d=open_document(p.clone(),1).unwrap();assert!(d.binary_preview);assert!(d.text.contains("\\x00A\\xFF"));let old=d.text.clone();d.edit("no");assert_eq!(d.text,old);assert!(!d.dirty());assert_eq!(std::fs::read(p).unwrap(),vec![0,65,255]);std::fs::remove_dir_all(dir).unwrap();
}
#[test]fn unicode_edit(){let mut d=Document::new(1,false);d.text="a😀ø".into();d.selection=(1,2);d.wrap("**","**","");assert_eq!(d.text,"a**😀**ø");d.undo();assert_eq!(d.text,"a😀ø");d.redo();assert_eq!(d.text,"a**😀**ø");}
#[test]fn replacement(){assert_eq!(replace_insensitive("Æble æBLE", "æble", "x"), "x x");assert_eq!(replace_insensitive("aaaa","aa","b"),"bb");assert_eq!(find("aaa","aa",1,false,true),Some((1,3)));assert_eq!(find("aİb","i",0,false,false),None);}
#[test]fn search_wrap(){assert_eq!(find("Æble æble","æble",1,false,false),Some((5,9)));assert_eq!(find("a b a","a",0,true,true),Some((4,5)));}
#[test]fn table_size(){let s=table(3,3);assert_eq!(s.trim().lines().count(),4);assert_eq!(s.lines().nth(1).unwrap().matches('|').count(),4);}
#[test]fn lines_and_pos(){let mut d=Document::new(1,true);d.text="one\ntwo".into();d.selection=(0,7);d.lines("- ",false);assert_eq!(d.text,"- one\n- two");assert_eq!(cursor_pos("a\nø",3),(2,2));}
}
