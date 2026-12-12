//! Offline city search. The database is opened read-only only during a search.
use std::{ffi::{c_char,c_int,c_void,CStr,CString},path::PathBuf,ptr};
#[derive(Clone,Debug)]
pub struct Place { pub id:u32,pub name:String,pub country:String,pub region:String,pub key:String,pub lon:f64,pub lat:f64 }
impl Place {
    pub fn label(&self)->String { if self.region.is_empty(){format!("{}, {}",self.name,self.country)}else{format!("{}, {}, {}",self.name,self.region,self.country)} }
}
#[link(name="winsqlite3")]
extern "C" {
    fn sqlite3_open_v2(name:*const c_char,db:*mut *mut c_void,flags:c_int,vfs:*const c_char)->c_int;
    fn sqlite3_close(db:*mut c_void)->c_int;
    fn sqlite3_prepare_v2(db:*mut c_void,sql:*const c_char,n:c_int,stmt:*mut *mut c_void,tail:*mut *const c_char)->c_int;
    fn sqlite3_finalize(stmt:*mut c_void)->c_int;
    fn sqlite3_bind_text(stmt:*mut c_void,i:c_int,s:*const c_char,n:c_int,drop:Option<unsafe extern "C" fn(*mut c_void)>)->c_int;
    fn sqlite3_step(stmt:*mut c_void)->c_int;
    fn sqlite3_column_text(stmt:*mut c_void,i:c_int)->*const c_char;
    fn sqlite3_column_int64(stmt:*mut c_void,i:c_int)->i64;
    fn sqlite3_column_double(stmt:*mut c_void,i:c_int)->f64;
}
struct Db(*mut c_void);
impl Drop for Db{fn drop(&mut self){unsafe{if !self.0.is_null(){sqlite3_close(self.0);}}}}
struct Statement(*mut c_void);
impl Drop for Statement{fn drop(&mut self){unsafe{if !self.0.is_null(){sqlite3_finalize(self.0);}}}}
fn path()->Option<PathBuf>{Some(std::env::current_exe().ok()?.parent()?.join("cities.db"))}
pub fn available()->bool{path().is_some_and(|p|p.is_file())}
// All name searches use indexed prefix ranges. A comma can qualify a city by country or region.
const SQL:&str="SELECT id,name,country,region,zone,lon,lat FROM places WHERE (namekey>=?1 AND namekey<?2 OR asciikey>=?1 AND asciikey<?2) AND (?3='' OR instr(countrykey,?3)>0 OR instr(regionkey,?3)>0 OR lower(cc)=?3) ORDER BY CASE WHEN namekey=?1 OR asciikey=?1 THEN 0 ELSE 1 END,pop DESC,namekey,id LIMIT 251";
fn prefix_end(s:&str)->Option<String>{let mut chars:Vec<char>=s.chars().collect();while let Some(c)=chars.pop(){let n=c as u32+1; if let Some(next)=char::from_u32(if n==0xd800{0xe000}else{n}){chars.push(next);return Some(chars.into_iter().collect())}}None}
pub fn search(query:&str)->Result<Vec<Place>,()> {
    let (name,area)=query.split_once(',').unwrap_or((query,""));let name=name.trim().to_lowercase();let area=area.trim().to_lowercase();
    if name.is_empty(){return Ok(vec![])}
    // One-letter settlements (e.g. Å or Y) are valid; avoid broad one-letter scans.
    let single=name.chars().count()==1;
    let end=prefix_end(&name).ok_or(())?;
    let p=path().ok_or(())?;let file=CString::new(p.to_str().ok_or(())?).map_err(|_|())?;
    let sql_text=if single{SQL.replace("(namekey>=?1 AND namekey<?2 OR asciikey>=?1 AND asciikey<?2)","(namekey=?1 OR asciikey=?1)")}else{SQL.to_owned()};
    let sql=CString::new(sql_text).map_err(|_|())?;
    let args=[CString::new(name),CString::new(end),CString::new(area)].into_iter().collect::<Result<Vec<_>,_>>().map_err(|_|())?;
    unsafe {
        let mut db=Db(ptr::null_mut());if sqlite3_open_v2(file.as_ptr(),&mut db.0,1,ptr::null())!=0{return Err(())}
        let mut st=Statement(ptr::null_mut());if sqlite3_prepare_v2(db.0,sql.as_ptr(),-1,&mut st.0,ptr::null_mut())!=0{return Err(())}
        // SQLITE_STATIC: the bound CStrings outlive the prepared statement.
        for (i,s) in args.iter().enumerate(){if sqlite3_bind_text(st.0,i as i32+1,s.as_ptr(),-1,None)!=0{return Err(())}}
        let mut results=Vec::new();loop{match sqlite3_step(st.0){100=>{let text=|i|{let p=sqlite3_column_text(st.0,i);if p.is_null(){String::new()}else{CStr::from_ptr(p).to_string_lossy().into_owned()}};let id=sqlite3_column_int64(st.0,0);let lon=sqlite3_column_double(st.0,5);let lat=sqlite3_column_double(st.0,6);if id>0&&id<=u32::MAX as i64&&(-180.0..=180.0).contains(&lon)&&(-90.0..=90.0).contains(&lat){results.push(Place{id:id as u32,name:text(1),country:text(2),region:text(3),key:text(4),lon,lat});}},101=>break,_=>return Err(())}}
        Ok(results)
    }
}
#[cfg(test)]mod tests{use super::*;#[test]fn ranges(){assert_eq!(prefix_end("fre"),Some("frf".into()));assert_eq!(prefix_end("kø"),Some("kù".into()));assert_eq!(prefix_end(""),None);}}
