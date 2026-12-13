use crate::win::*;
use std::{ptr::{null,null_mut},sync::atomic::{AtomicU32,AtomicUsize,Ordering},mem::size_of};
const CLSID:Guid=Guid(0x71f96385,0xddd6,0x48d3,[0xa0,0xc1,0xae,0x06,0xe8,0xb0,0x55,0xfb]);
const IID_BROWSER:Guid=Guid(0xdfd3b6b5,0xc10c,0x4be9,[0x85,0xf6,0xa6,0x69,0x69,0xf4,0x02,0xf6]);
const IID_EVENTS:Guid=Guid(0x361bbdc7,0xe6ee,0x4e13,[0xbe,0x58,0x58,0xe2,0x24,0x0c,0x81,0x0f]);
const IID_UNKNOWN:Guid=Guid(0,0,0,[0xc0,0,0,0,0,0,0,0x46]);
const IID_VIEW:Guid=Guid(0x000214e3,0,0,[0xc0,0,0,0,0,0,0,0x46]);
const IID_FOLDER:Guid=Guid(0xcde725b0,0xccc9,0x4519,[0x91,0x7e,0x32,0x5d,0x72,0xfa,0xb4,0xce]);
const IID_MENU:Guid=Guid(0x000214e4,0,0,[0xc0,0,0,0,0,0,0,0x46]);
pub const COMPLETE:u32=0x8001;pub const FAILED:u32=0x8002;
pub const THIS_PC:&str="::{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
pub const NETWORK:&str="::{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}";
pub const GALLERY:&str="::{E88865EA-0E1C-4E20-9AA6-EDCD0212C87C}";
pub const RECYCLE:&str="::{645FF040-5081-101B-9F08-00AA002F954E}";
#[repr(C)] struct Sink{vt:*const SinkVt,refs:AtomicU32,epoch:AtomicUsize,hwnd:H,host:H}
#[repr(C)] struct SinkVt{qi:unsafe extern "system" fn(*mut Sink,*const Guid,*mut P)->Hr,add:unsafe extern "system" fn(*mut Sink)->u32,release:unsafe extern "system" fn(*mut Sink)->u32,pending:unsafe extern "system" fn(*mut Sink,P)->Hr,created:unsafe extern "system" fn(*mut Sink,P)->Hr,complete:unsafe extern "system" fn(*mut Sink,P)->Hr,failed:unsafe extern "system" fn(*mut Sink,P)->Hr}
unsafe extern "system" fn qi(s:*mut Sink,i:*const Guid,o:*mut P)->Hr{if o.is_null(){return 0x80004003u32 as i32}*o=null_mut();if !i.is_null()&&(*i==IID_EVENTS||*i==IID_UNKNOWN){*o=s.cast();add(s);0}else{0x80004002u32 as i32}}
unsafe extern "system" fn add(s:*mut Sink)->u32{(*s).refs.fetch_add(1,Ordering::Relaxed)+1}
unsafe extern "system" fn rel(s:*mut Sink)->u32{let n=(*s).refs.fetch_sub(1,Ordering::AcqRel)-1;if n==0{drop(Box::from_raw(s));}n}
unsafe extern "system" fn noop(_: *mut Sink,_:P)->Hr{0}
unsafe extern "system" fn navigation_pending(s:*mut Sink,_:P)->Hr{crate::app::begin_view_transition((*s).host);0}
unsafe extern "system" fn complete(s:*mut Sink,p:P)->Hr{
 let mut out=null_mut();let hr=SHGetNameFromIDList(p,0x80028000,&mut out);
 let name=if hr>=0&&!out.is_null(){from_w(out)}else{String::new()};if !out.is_null(){CoTaskMemFree(out.cast());}
 // The Shell already reported successful navigation. Failure to obtain a
 // parsing name is not a navigation failure (notably virtual search folders).
 let raw=Box::into_raw(Box::new(name));if PostMessageW((*s).hwnd,COMPLETE,(*s).epoch.load(Ordering::Relaxed),raw as isize)==0{drop(Box::from_raw(raw));}0
}
unsafe extern "system" fn failed(s:*mut Sink,_:P)->Hr{PostMessageW((*s).hwnd,FAILED,(*s).epoch.load(Ordering::Relaxed),0);0}
static VT:SinkVt=SinkVt{qi,add,release:rel,pending:navigation_pending,created:noop,complete,failed};
pub struct Browser{p:P,cookie:u32,sink:*mut Sink}
impl Browser{
 pub unsafe fn new(host:H,owner:H,classic:bool)->Result<Self,Hr>{let mut p=null_mut();let hr=CoCreateInstance(&CLSID,null_mut(),1,&IID_BROWSER,&mut p);if hr<0{return Err(hr)}let r=Rect::new(0,0,1,1);let fs=FolderSettings{mode:4,flags:0x200|0x1|0x2000|0x200000};let hr=com!(p,3,unsafe extern "system" fn(P,H,*const Rect,*const FolderSettings)->Hr,host,&r,&fs);if hr<0{release(p);return Err(hr)}let mut b=Self{p,cookie:0,sink:null_mut()};b.configure_file_view(classic);com!(p,11,unsafe extern "system" fn(P,u32)->Hr,0x40|0x80|0x08|0x04);let sink=Box::into_raw(Box::new(Sink{vt:&VT,refs:AtomicU32::new(1),epoch:AtomicUsize::new(0),hwnd:owner,host}));b.sink=sink;let hr=com!(p,9,unsafe extern "system" fn(P,P,*mut u32)->Hr,sink.cast(),&mut b.cookie);if hr<0{return Err(hr)}Ok(b)}
 pub unsafe fn resize(&self,w:i32,h:i32){com!(self.p,5,unsafe extern "system" fn(P,*mut H,Rect)->Hr,null_mut(),Rect::new(0,0,w.max(1),h.max(1)));}
 pub unsafe fn epoch(&self)->usize{if self.sink.is_null(){0}else{(*self.sink).epoch.load(Ordering::Relaxed)}}
 unsafe fn next_epoch(&self){if !self.sink.is_null(){(*self.sink).epoch.fetch_add(1,Ordering::Relaxed);}}
 pub unsafe fn browse(&self,path:&str)->Hr{self.next_epoch();let mut pidl=null_mut();let hr=SHParseDisplayName(wide(path).as_ptr(),null_mut(),&mut pidl,0,null_mut());if hr<0||pidl.is_null(){if !pidl.is_null(){CoTaskMemFree(pidl);}return if hr<0{hr}else{0x80004005u32 as i32}}let hr=com!(self.p,13,unsafe extern "system" fn(P,P,u32)->Hr,pidl,0);CoTaskMemFree(pidl);hr}
 pub unsafe fn parent(&self)->Hr{self.next_epoch();com!(self.p,13,unsafe extern "system" fn(P,P,u32)->Hr,null_mut(),0x2000)}
 unsafe fn view(&self,iid:&Guid)->P{let mut p=null_mut();if com!(self.p,17,unsafe extern "system" fn(P,*const Guid,*mut P)->Hr,iid,&mut p)<0{return null_mut()}p}
 pub unsafe fn refresh(&self){let p=self.view(&IID_VIEW);if !p.is_null(){com!(p,8,unsafe extern "system" fn(P)->Hr);release(p);}}
 pub unsafe fn mode(&self,mode:u32){let p=self.view(&IID_FOLDER);if !p.is_null(){com!(p,4,unsafe extern "system" fn(P,u32)->Hr,mode);release(p);}}
 pub unsafe fn verb(&self,owner:H,verb:&str,background:bool)->Hr{let p=self.view(&IID_VIEW);if p.is_null(){return -1}let mut menu=null_mut();let hr=com!(p,15,unsafe extern "system" fn(P,u32,*const Guid,*mut P)->Hr,if background{0}else{1},&IID_MENU,&mut menu);release(p);if hr<0||menu.is_null(){return -1}let hm=CreatePopupMenu();com!(menu,3,unsafe extern "system" fn(P,H,u32,u32,u32,u32)->Hr,hm,0,1,0x7fff,0);let v=std::ffi::CString::new(verb).unwrap();let info=InvokeInfo{size:size_of::<InvokeInfo>() as u32,mask:0,hwnd:owner,verb:v.as_ptr().cast(),params:null(),dir:null(),show:1,hotkey:0,icon:0};let hr=com!(menu,4,unsafe extern "system" fn(P,*const InvokeInfo)->Hr,&info);DestroyMenu(hm);release(menu);hr}
}
impl Drop for Browser{fn drop(&mut self){unsafe{if self.cookie!=0{com!(self.p,10,unsafe extern "system" fn(P,u32)->Hr,self.cookie);}com!(self.p,4,unsafe extern "system" fn(P)->Hr);release(self.p);if !self.sink.is_null(){rel(self.sink);}}}}
pub unsafe fn known(id:Guid,fallback:&str)->String{let mut p=null_mut();if SHGetKnownFolderPath(&id,0,0,&mut p)>=0&&!p.is_null(){let s=from_w(p);CoTaskMemFree(p.cast());s}else{let mut s=std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default());s.push(fallback);s.to_string_lossy().into_owned()}}
pub const DESKTOP:Guid=Guid(0xb4bfcc3a,0xdb2c,0x424c,[0xb0,0x29,0x7f,0xe9,0x9a,0x87,0xc6,0x41]);
pub const DOWNLOADS:Guid=Guid(0x374de290,0x123f,0x4565,[0x91,0x64,0x39,0xc4,0x92,0x5e,0x46,0x7b]);
pub const DOCUMENTS:Guid=Guid(0xfdd39ad0,0x238f,0x46af,[0xad,0xb4,0x6c,0x85,0x48,0x03,0x69,0xc7]);
pub const PICTURES:Guid=Guid(0x33e28130,0x4e1e,0x4676,[0x83,0x5a,0x98,0x39,0x5c,0x3b,0xc3,0xbb]);
pub const SCREENSHOTS:Guid=Guid(0xb7bede81,0xdf94,0x4682,[0xa7,0xd8,0x57,0xa5,0x26,0x20,0xb8,0x6f]);
pub const MUSIC:Guid=Guid(0x4bd8d571,0x6d19,0x48d3,[0xbe,0x97,0x42,0x22,0x20,0x08,0x0e,0x43]);
pub const VIDEOS:Guid=Guid(0x18989b1d,0x99b5,0x455b,[0x84,0x1c,0xab,0x7c,0x74,0xe4,0xdd,0xfc]);
pub const RECENT:Guid=Guid(0xae50c081,0xebd2,0x438a,[0x86,0x55,0x8a,0x09,0x2e,0x34,0x98,0x7a]);
pub unsafe fn icon(path:&str)->H{let mut pidl=null_mut();if SHParseDisplayName(wide(path).as_ptr(),null_mut(),&mut pidl,0,null_mut())<0{return 0}let mut fi:FileInfo=std::mem::zeroed();let r=SHGetFileInfoW(pidl.cast(),0,&mut fi,size_of::<FileInfo>() as u32,0x100|0x8|1);CoTaskMemFree(pidl);if r!=0{fi.icon}else{0}}
pub unsafe fn title(path:&str)->String{if path==THIS_PC{return "This PC".into()}if path==NETWORK{return "Network".into()}if path==RECYCLE{return "Recycle Bin".into()}if path.starts_with("search-ms:"){return "Search results".into()}std::path::Path::new(path).file_name().map(|s|s.to_string_lossy().into_owned()).filter(|s|!s.is_empty()).unwrap_or_else(||path.into())}
#[repr(C)] struct SortColumn{fmt:Guid,pid:u32,dir:i32}
const IID_FOLDER2:Guid=Guid(0x1af3a467,0x214f,0x4298,[0x90,0x8e,0x06,0xb0,0x3e,0x0b,0x39,0xf9]);
impl Browser{pub unsafe fn sort(&self,pid:u32,asc:bool)->Hr{let p=self.view(&IID_FOLDER2);if p.is_null(){return -1}let c=SortColumn{fmt:Guid(0xb725f130,0x47ef,0x101a,[0xa5,0xf1,0x02,0x60,0x8c,0x9e,0xeb,0xac]),pid,dir:if asc{1}else{-1}};let hr=com!(p,27,unsafe extern "system" fn(P,*const SortColumn,i32)->Hr,&c,1);release(p);hr}
}

impl Browser {
 // IShellView::TranslateAccelerator: the host must offer keyboard messages
 // to the active Shell view before calling TranslateMessage/DispatchMessage.
 pub unsafe fn accelerator(&self,msg:&Msg)->bool{
  let p=self.view(&IID_VIEW); if p.is_null(){return false}
  let mut copy=*msg;
  let hr=com!(p,5,unsafe extern "system" fn(P,*mut Msg)->Hr,&mut copy);
  release(p);hr==0
 }
 pub unsafe fn focus(&self)->bool{
  let p=self.view(&IID_VIEW);if p.is_null(){return false}
  let hr=com!(p,7,unsafe extern "system" fn(P,u32)->Hr,2);
  let mut h=0;let got=com!(p,3,unsafe extern "system" fn(P,*mut H)->Hr,&mut h);
  if got>=0&&h!=0{let f=GetFocus();if f!=h&&IsChild(h,f)==0{SetFocus(h);}}
  release(p);hr>=0||got>=0&&h!=0
 }
 // The folder settings are supplied at initialization; do not change flags
 // on a live modern ItemsView. Changing those can reset its native selection.
 pub unsafe fn selection_options(&self){}
 pub unsafe fn mode_size(&self,mode:u32,size:i32){
  let p=self.view(&IID_FOLDER2);if p.is_null(){self.mode(mode);return}
  let hr=com!(p,35,unsafe extern "system" fn(P,u32,i32)->Hr,mode,size);
  release(p);if hr<0{self.mode(mode);}
 }
 pub unsafe fn counts(&self)->(Option<i32>,i32){
  let p=self.view(&IID_FOLDER);if p.is_null(){return (None,0)}
  let mut all=0;let mut selected=0;
  let hr=com!(p,7,unsafe extern "system" fn(P,u32,*mut i32)->Hr,2,&mut all);
  com!(p,7,unsafe extern "system" fn(P,u32,*mut i32)->Hr,1,&mut selected);
  release(p);(if hr>=0{Some(all)}else{None},selected)
 }
 pub unsafe fn select_all(&self)->bool{
  let p=self.view(&IID_FOLDER);if p.is_null(){return false}
  let hr=com!(p,15,unsafe extern "system" fn(P,i32,u32)->Hr,-1,1);
  release(p);hr>=0
 }
 pub unsafe fn rename(&self)->bool{
  let p=self.view(&IID_FOLDER2);if p.is_null(){return false}
  let hr=com!(p,41,unsafe extern "system" fn(P)->Hr);release(p);hr>=0
 }
 pub unsafe fn select_path(&self,path:&str)->bool{
  let mut pidl=null_mut();if SHParseDisplayName(wide(path).as_ptr(),null_mut(),&mut pidl,0,null_mut())<0||pidl.is_null(){return false}
  let p=self.view(&IID_VIEW);if p.is_null(){CoTaskMemFree(pidl);return false}
  let child=ILFindLastID(pidl);
  // Select, deselect other items, focus, ensure visible, edit name.
  let hr=com!(p,14,unsafe extern "system" fn(P,P,u32)->Hr,child,0x1|0x2|0x4|0x8|0x10);
  release(p);CoTaskMemFree(pidl);hr>=0
 }
}
#[link(name="shell32")] extern "system"{fn ILFindLastID(pidl:P)->P;}

// Optional per-browser compatibility mode. It is not a registry tweak and
// does not change Windows Explorer or other applications.
const IID_VIEW_OPTIONS:Guid=Guid(0x3cc974d2,0xb302,0x4d36,[0xad,0x3e,0x06,0xd9,0x3f,0x69,0x5d,0x3f]);
const IID_SERVICE_PROVIDER:Guid=Guid(0x6d5140c1,0x7436,0x11ce,[0x80,0x34,0x00,0xaa,0x00,0x60,0x09,0xfa]);
const IID_SHELL_BROWSER:Guid=Guid(0x000214e2,0,0,[0xc0,0,0,0,0,0,0,0x46]);
const SID_TOP_BROWSER:Guid=Guid(0x4c96be40,0x915c,0x11cf,[0x99,0xd3,0x00,0xaa,0x00,0x4a,0xe8,0x37]);
unsafe fn query(p:P,iid:&Guid)->P{
 if p.is_null(){return null_mut()}
 let mut out=null_mut();if com!(p,0,unsafe extern "system" fn(P,*const Guid,*mut P)->Hr,iid,&mut out)>=0{out}else{null_mut()}
}
impl Browser{
 pub unsafe fn configure_file_view(&self,classic:bool)->bool{
  let mut opt=query(self.p,&IID_VIEW_OPTIONS);
  if opt.is_null(){
   let sp=query(self.p,&IID_SERVICE_PROVIDER);
   if !sp.is_null(){
    let mut sb=null_mut();
    for sid in [&SID_TOP_BROWSER,&IID_SHELL_BROWSER]{
     let hr=com!(sp,3,unsafe extern "system" fn(P,*const Guid,*const Guid,*mut P)->Hr,sid,&IID_SHELL_BROWSER,&mut sb);
     if hr>=0&&!sb.is_null(){opt=query(sb,&IID_VIEW_OPTIONS);release(sb);sb=null_mut();if !opt.is_null(){break}}
    }
    release(sp);
   }
  }
  if opt.is_null(){return false}
  // FVO_VISTALAYOUT selects a native SysListView32 rather than the private
  // modern ItemsView when the current Windows implementation supports it.
  let hr=com!(opt,3,unsafe extern "system" fn(P,u32,u32)->Hr,1,if classic{1}else{0});
  release(opt);hr>=0
 }
}

impl Browser{
 pub unsafe fn has_grouping(&self)->bool{let p=self.view(&IID_FOLDER2);if p.is_null(){return false}let mut key:PropertyKey=std::mem::zeroed();let mut asc=0;let hr=com!(p,18,unsafe extern "system" fn(P,*mut PropertyKey,*mut i32)->Hr,&mut key,&mut asc);release(p);hr>=0&&key.fmt!=Guid(0,0,0,[0;8])}
 pub unsafe fn group_by(&self,name:&str)->bool{
  let p=self.view(&IID_FOLDER2);if p.is_null(){return false}
  let mut key:PropertyKey=std::mem::zeroed();let result=PSGetPropertyKeyFromName(wide(name).as_ptr(),&mut key)>=0&&com!(p,17,unsafe extern "system" fn(P,*const PropertyKey,i32)->Hr,&key,1)>=0;
  release(p);result
 }
}
/// Only the user's Windows Pictures, Downloads and Screenshots folders.
/// Known-folder resolution follows Windows/OneDrive redirection.
pub unsafe fn gallery_roots(pictures:&str)->Vec<String>{
 let downloads=known(DOWNLOADS,"Downloads");
 let screenshot_fallback=std::path::Path::new(pictures).join("Screenshots");
 let screenshots=known(SCREENSHOTS,&screenshot_fallback.to_string_lossy());
 let candidates=[pictures.to_owned(),downloads,screenshots];
 let existing=candidates.into_iter().filter(|p|{
  let path=std::path::Path::new(p);path.is_absolute()&&path.is_dir()
 }).collect::<Vec<_>>();
 crate::model::unique_gallery_scopes(&existing)
}

// Create a real search folder in-process instead of navigating to the
// Windows 11 Gallery namespace (which can launch a separate Explorer).
const CLSID_SEARCH_FACTORY:Guid=Guid(0x14010e02,0xbbbd,0x41f0,[0x88,0xe3,0xed,0xa3,0x71,0x21,0x65,0x84]);
const IID_SEARCH_FACTORY:Guid=Guid(0xa0ffbc28,0x5482,0x4366,[0xbe,0x27,0x3e,0x81,0xe7,0x8e,0x06,0xc2]);
const CLSID_CONDITION_FACTORY:Guid=Guid(0xe03e85b0,0x7be3,0x4000,[0xba,0x98,0x6c,0x13,0xde,0x9f,0xa4,0x86]);
const IID_CONDITION_FACTORY:Guid=Guid(0xa5efe073,0xb16f,0x474f,[0x9f,0x3e,0x9f,0x8b,0x49,0x7a,0x3e,0x08]);
const IID_CONDITION_FACTORY2:Guid=Guid(0x71d222e1,0x432f,0x429e,[0x8c,0x13,0xb6,0xda,0xfd,0xe5,0x07,0x7a]);
const IID_CONDITION:Guid=Guid(0x0fc988d4,0xc935,0x4b97,[0xa9,0x73,0x46,0x28,0x2e,0xa1,0x75,0xc8]);
const E_FAIL:Hr=0x80004005u32 as i32;
#[link(name="shell32")] extern "system"{
 fn SHCreateShellItemArrayFromIDLists(count:u32,pidls:*const P,out:*mut P)->Hr;
}
// All acquired COM objects and PIDLs are released on every error path.
struct ComOwned(P);
impl Drop for ComOwned{fn drop(&mut self){unsafe{release(self.0);}}}
struct PidlOwned(P);
impl Drop for PidlOwned{fn drop(&mut self){if !self.0.is_null(){unsafe{CoTaskMemFree(self.0);}}}}
unsafe fn make_com(clsid:&Guid,iid:&Guid)->Result<ComOwned,Hr>{
 let mut p=ComOwned(null_mut());let hr=CoCreateInstance(clsid,null_mut(),1,iid,&mut p.0);
 if hr<0||p.0.is_null(){Err(if hr<0{hr}else{E_FAIL})}else{Ok(p)}
}
fn ok_hr(hr:Hr)->Result<(),Hr>{if hr<0{Err(hr)}else{Ok(())}}
// PROPVARIANT's scalar union starts at offset 8. VT_LPWSTR points to a
// borrowed, nul-terminated string for this synchronous MakeLeaf call.
#[repr(C)] struct SearchVariant{vt:u16,reserved:[u16;3],data:[usize;2]}
#[cfg(all(test,target_pointer_width="64"))]
#[test] fn search_variant_abi(){assert_eq!(size_of::<SearchVariant>(),24);assert_eq!(std::mem::offset_of!(SearchVariant,data),8);}
unsafe fn picture_search_pidl(roots:&[String],extra:Option<&str>)->Result<PidlOwned,Hr>{
 let mut owned=Vec::new();
 for root in roots{
  let mut pidl=PidlOwned(null_mut());let hr=SHParseDisplayName(wide(root).as_ptr(),null_mut(),&mut pidl.0,0,null_mut());
  if hr>=0&&!pidl.0.is_null(){owned.push(pidl);}
 }
 if owned.is_empty(){return Err(E_FAIL)}
 let ids:Vec<P>=owned.iter().map(|p|p.0).collect();
 let mut scope=ComOwned(null_mut());ok_hr(SHCreateShellItemArrayFromIDLists(ids.len() as u32,ids.as_ptr(),&mut scope.0))?;
 if scope.0.is_null(){return Err(E_FAIL)}
 let factory=make_com(&CLSID_SEARCH_FACTORY,&IID_SEARCH_FACTORY)?;
 let conditions=make_com(&CLSID_CONDITION_FACTORY,&IID_CONDITION_FACTORY)?;
 let leaf=|name:&str,op:i32,text:&str|->Result<ComOwned,Hr>{
  let property=wide(name);let text=wide(text);
  let value=SearchVariant{vt:31,reserved:[0;3],data:[text.as_ptr() as usize,0]}; // VT_LPWSTR
  let mut condition=ComOwned(null_mut());
  ok_hr(com!(conditions.0,5,unsafe extern "system" fn(P,*const u16,i32,*const u16,*const SearchVariant,P,P,P,i32,*mut P)->Hr,property.as_ptr(),op,null(),&value,null_mut(),null_mut(),null_mut(),0,&mut condition.0))?;
  if condition.0.is_null(){Err(E_FAIL)}else{Ok(condition)}
 };
 let mut condition=leaf("System.Kind",1,"picture")?; // COP_EQUAL
 if let Some(q)=extra.filter(|q|!q.trim().is_empty()){
  let name=leaf("System.FileName",9,q.trim())?; // COP_VALUE_CONTAINS
  let factory2=ComOwned(query(conditions.0,&IID_CONDITION_FACTORY2));
  if factory2.0.is_null(){return Err(E_FAIL)}
  let terms=[condition.0,name.0];let mut combined=ComOwned(null_mut());
  // CT_AND_CONDITION, CreateCompoundFromArray (slot 10), IID_ICondition.
  ok_hr(com!(factory2.0,10,unsafe extern "system" fn(P,i32,*const P,u32,u32,*const Guid,*mut P)->Hr,0,terms.as_ptr(),2,0,&IID_CONDITION,&mut combined.0))?;
  if combined.0.is_null(){return Err(E_FAIL)}
  condition=combined;
 }
 ok_hr(com!(factory.0,3,unsafe extern "system" fn(P,*const u16)->Hr,wide("Gallery").as_ptr()))?;
 ok_hr(com!(factory.0,11,unsafe extern "system" fn(P,P)->Hr,scope.0))?;
 ok_hr(com!(factory.0,12,unsafe extern "system" fn(P,P)->Hr,condition.0))?;
 let mut out=PidlOwned(null_mut());ok_hr(com!(factory.0,14,unsafe extern "system" fn(P,*mut P)->Hr,&mut out.0))?;
 if out.0.is_null(){Err(E_FAIL)}else{Ok(out)}
}
impl Browser{
 pub unsafe fn browse_gallery(&self,roots:&[String],extra:Option<&str>)->Hr{
  self.next_epoch();let pidl=match picture_search_pidl(roots,extra){Ok(p)=>p,Err(hr)=>return hr};
  // Browse the search folder PIDL in the existing browser, not ShellExecute.
  com!(self.p,13,unsafe extern "system" fn(P,P,u32)->Hr,pidl.0,0)
 }
}
