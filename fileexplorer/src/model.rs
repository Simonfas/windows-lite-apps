#[derive(Clone,Debug,PartialEq,Eq)] pub enum Place{Home,Gallery,Path(String)}
#[derive(Clone,Debug)] pub struct Tab{pub history:Vec<Place>,pub cursor:usize}
impl Tab{pub fn new(p:Place)->Self{Self{history:vec![p],cursor:0}} pub fn current(&self)->&Place{&self.history[self.cursor]} pub fn push(&mut self,p:Place){if self.current()==&p{return}self.history.truncate(self.cursor+1);self.history.push(p);if self.history.len()>128{self.history.remove(0);}self.cursor=self.history.len()-1;} pub fn offset(&self,n:i32)->Option<(usize,Place)>{let i=self.cursor as i32+n;if i<0{return None}self.history.get(i as usize).map(|p|(i as usize,p.clone()))}}
pub fn encode(s:&str)->String{let mut out=String::new();for b in s.bytes(){if b.is_ascii_alphanumeric()||b"-._~".contains(&b){out.push(b as char)}else{out.push_str(&format!("%{b:02X}"))}}out}
pub fn search_uri(q:&str,folder:Option<&str>)->String{let mut u=format!("search-ms:query={}",encode(q));if let Some(f)=folder{u.push_str("&crumb=location:");u.push_str(&encode(f));}u}
#[cfg(test)] mod tests{use super::*;fn p(s:&str)->Place{Place::Path(s.into())}#[test]fn history(){let mut t=Tab::new(Place::Home);t.push(p("A"));t.push(p("B"));t.cursor=t.offset(-1).unwrap().0;t.push(p("C"));assert_eq!(t.current(),&p("C"));assert!(t.offset(1).is_none());}#[test]fn duplicate(){let mut t=Tab::new(Place::Home);t.push(Place::Home);assert_eq!(t.history.len(),1);}#[test]fn bounded(){let mut t=Tab::new(Place::Home);for i in 0..200{t.push(p(&i.to_string()));}assert_eq!(t.history.len(),128);assert_eq!(t.cursor,127);}#[test]fn search(){assert_eq!(search_uri("a & b",Some("C:\\Test")),"search-ms:query=a%20%26%20b&crumb=location:C%3A%5CTest");}}

/// Explorer-style view shortcuts (Ctrl+Shift+1..8).
pub fn view_shortcut(index:i32)->Option<(u32,i32)>{Some(match index{1=>(1,256),2=>(1,96),3=>(1,48),4=>(2,16),5=>(3,-1),6=>(4,-1),7=>(6,-1),8=>(8,-1),_=>return None})}
/// Ctrl+9 selects the final tab, other digits select their numbered tab.
pub fn tab_shortcut(index:i32,len:usize)->Option<usize>{if len==0||!(1..=9).contains(&index){return None}let i=if index==9{len-1}else{(index-1)as usize};(i<len).then_some(i)}
#[cfg(test)] mod key_tests{use super::*;
 #[test]fn numbered_tabs(){assert_eq!(tab_shortcut(1,3),Some(0));assert_eq!(tab_shortcut(3,3),Some(2));assert_eq!(tab_shortcut(9,12),Some(11));assert_eq!(tab_shortcut(5,3),None);assert_eq!(tab_shortcut(0,3),None);assert_eq!(tab_shortcut(9,0),None);}
 #[test]fn views(){assert_eq!(view_shortcut(1),Some((1,256)));assert_eq!(view_shortcut(6),Some((4,-1)));assert_eq!(view_shortcut(8),Some((8,-1)));assert_eq!(view_shortcut(9),None);assert_eq!(view_shortcut(0),None);}
}

/// The Shell performs the scoped search, not a blocking Rust directory walk.
pub fn gallery_uri(roots:&[String],extra:Option<&str>)->String{
 let mut uri=String::from("search-ms:displayname=Gallery&crumb=kind:pics");
 if let Some(q)=extra.filter(|s|!s.trim().is_empty()){uri.push_str("&query=");uri.push_str(&encode(q.trim()));}
 for root in roots{uri.push_str("&crumb=location:");uri.push_str(&encode(root));uri.push_str(",include,recursive");}uri
}
/// Use the actual drive letter, not a device label guessed from free space.
pub fn drive_letter(label:&str)->Option<usize>{
 let s=label.trim();let bytes=s.as_bytes();
 if bytes.len()>=4&&bytes[bytes.len()-4]==b'('&&bytes[bytes.len()-2]==b':'&&bytes[bytes.len()-1]==b')'{let c=bytes[bytes.len()-3].to_ascii_uppercase();if c.is_ascii_uppercase(){return Some((c-b'A')as usize)}}
 if bytes.len()>=2&&bytes[1]==b':'&&bytes[0].is_ascii_alphabetic(){return Some((bytes[0].to_ascii_uppercase()-b'A')as usize)}None
}
pub fn capacity_ratio(free:u64,total:u64)->f64{if total==0{0.0}else{(total.saturating_sub(free)as f64/total as f64).clamp(0.0,1.0)}}
#[cfg(test)]mod gallery_tests{use super::*;
 #[test]fn scopes_and_filter(){let s=gallery_uri(&["C:\\".into(),"D:\\".into()],Some("holiday & family"));assert!(s.contains("crumb=kind:pics"));assert!(s.contains("location:C%3A%5C,include,recursive"));assert!(s.contains("location:D%3A%5C,include,recursive"));assert!(s.contains("holiday%20%26%20family"));}
 #[test]fn drive_names(){assert_eq!(drive_letter("Local Disk (C:)"),Some(2));assert_eq!(drive_letter("d:\\"),Some(3));assert_eq!(drive_letter("Router"),None);assert_eq!(drive_letter("file.txt"),None);}
 #[test]fn drive_ratio(){assert_eq!(capacity_ratio(0,0),0.0);assert_eq!(capacity_ratio(150,100),0.0);assert_eq!(capacity_ratio(25,100),0.75);assert_eq!(capacity_ratio(0,100),1.0);}
}

/// Return the tab to navigate to before removing the active tab.
pub fn close_neighbor(index:usize,len:usize)->Option<usize>{
 if len<2||index>=len{return None}Some(if index+1<len{index+1}else{index-1})
}
/// Keep the active tab index correct after a successful close.
pub fn after_tab_removal(active:usize,removed:usize)->usize{if removed<active{active-1}else{active}}
#[cfg(test)]mod regression_109{
 use super::*;
 #[test]fn close_neighbor_cases(){assert_eq!(close_neighbor(0,1),None);assert_eq!(close_neighbor(0,2),Some(1));assert_eq!(close_neighbor(2,3),Some(1));assert_eq!(close_neighbor(3,3),None);assert_eq!(after_tab_removal(1,0),0);assert_eq!(after_tab_removal(1,2),1);}
 #[test]fn gallery_empty_query(){let q=gallery_uri(&["C:\\".into()],Some("  "));assert!(q.starts_with("search-ms:displayname=Gallery&crumb=kind:pics"));assert!(!q.contains("&query="));assert!(q.contains("location:C%3A%5C,include,recursive"));}
}

// Recognise only the internal Gallery query shape created by gallery_uri.
// This keeps its filename search in the hosted browser as well.
pub fn gallery_filter(uri:&str)->Option<String>{
 let value=uri.strip_prefix("search-ms:displayname=Gallery&crumb=kind:pics&query=")?.split('&').next()?;
 let mut bytes=Vec::with_capacity(value.len());let mut i=0;let src=value.as_bytes();
 while i<src.len(){
  if src[i]==b'%' {let pair=std::str::from_utf8(src.get(i+1..i+3)?).ok()?;bytes.push(u8::from_str_radix(pair,16).ok()?);i+=3;}
  else{bytes.push(src[i]);i+=1;}
 }
 let q=String::from_utf8(bytes).ok()?;(!q.trim().is_empty()&&!q.contains('\0')).then_some(q)
}
#[test] fn gallery_filter_round_trip(){
 let q="billede æøå & 100%";
 assert_eq!(gallery_filter(&gallery_uri(&["C:\\".into()],Some(q))).as_deref(),Some(q));
 assert!(gallery_filter("search-ms:query=abc").is_none());
 assert!(gallery_filter("search-ms:displayname=Gallery&crumb=kind:pics&query=%ZZ").is_none());
 assert!(gallery_filter("search-ms:displayname=Gallery&crumb=kind:pics&query=%00").is_none());
}

/// Deduplicate overlapping Windows folder scopes without walking the disk.
/// Preserve original path spelling, including OneDrive and UNC paths.
pub fn unique_gallery_scopes(candidates:&[String])->Vec<String>{
 let normalize=|s:&str|s.replace('/',"\\").trim_end_matches('\\').to_lowercase();
 let mut roots:Vec<(String,String)>=Vec::new();
 for candidate in candidates{
  if candidate.trim().is_empty(){continue}
  let key=normalize(candidate);
  if key.is_empty(){continue}
  let inside=|child:&str,parent:&str|child==parent||child.strip_prefix(parent).is_some_and(|tail|tail.starts_with('\\'));
  if roots.iter().any(|(_,parent)|inside(&key,parent)){continue}
  roots.retain(|(_,child)|!inside(child,&key));
  roots.push((candidate.clone(),key));
 }
 roots.into_iter().map(|(path,_)|path).collect()
}
#[test] fn gallery_known_folder_scopes(){
 let pics=r"C:\Users\Simon\OneDrive\Pictures".to_owned();
 let downloads=r"C:\Users\Simon\Downloads".to_owned();
 let nested=r"c:\users\simon\onedrive\pictures\Screenshots".to_owned();
 assert_eq!(unique_gallery_scopes(&[pics.clone(),downloads.clone(),nested]),vec![pics.clone(),downloads.clone()]);
 let external=r"D:\Screenshots".to_owned();
 assert_eq!(unique_gallery_scopes(&[pics.clone(),downloads.clone(),external.clone()]),vec![pics.clone(),downloads.clone(),external]);
 let similar=r"C:\Users\Simon\OneDrive\Pictures-old".to_owned();
 assert_eq!(unique_gallery_scopes(&[pics.clone(),similar.clone()]),vec![pics,similar]);
}
#[test] fn gallery_scope_parent_after_child(){
 let parent=r"D:\Pictures".to_owned();
 let child=r"D:\Pictures\Screenshots".to_owned();
 assert_eq!(unique_gallery_scopes(&[child,parent.clone(),"d:/pictures/".into(),String::new()]),vec![parent]);
}
