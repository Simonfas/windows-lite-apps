//! Best-effort native dark mode for the hosted Shell view. Ordinal APIs are
//! private, so use them only on modern Windows builds and check availability.
use crate::win::*;
use std::{mem::{size_of,zeroed},ptr::null,sync::atomic::{AtomicBool,Ordering}};
static DARK:AtomicBool=AtomicBool::new(true);
static SUPPORTED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
pub fn dark()->bool{DARK.load(Ordering::Relaxed)}
unsafe fn ordinal(n:usize)->P{
 if !*SUPPORTED.get_or_init(||{let mut v:VersionInfo=zeroed();v.size=size_of::<VersionInfo>()as u32;RtlGetVersion(&mut v)>=0&&v.major==10&&v.build>=18362}){return std::ptr::null_mut()}
 let module=GetModuleHandleW(wide("uxtheme.dll").as_ptr());if module==0{return std::ptr::null_mut()}GetProcAddress(module,n as *const u8)
}
pub unsafe fn preferred(dark:bool){
 DARK.store(dark,Ordering::Relaxed);
 let p=ordinal(135);if !p.is_null(){let f:unsafe extern "system" fn(i32)->i32=std::mem::transmute(p);f(if dark{2}else{3});}
 let p=ordinal(136);if !p.is_null(){let f:unsafe extern "system" fn()=std::mem::transmute(p);f();}
}
pub unsafe fn allow(h:H,dark:bool){let p=ordinal(133);if !p.is_null(){let f:unsafe extern "system" fn(H,bool)->bool=std::mem::transmute(p);f(h,dark);}}
pub unsafe fn apply(h:H,dark:bool,kind:&str){allow(h,dark);SetWindowTheme(h,wide(kind).as_ptr(),null());}
pub unsafe fn background()->u32{if dark(){rgb(24,24,24)}else{rgb(255,255,255)}}

// COMCTL32 has a separate sort-column colour. LVM_SETBKCOLOR alone does
// not override a colour explicitly assigned by the Shell. Query the optional
// per-control visual interface (no system-wide colour/registry changes).
const IID_VISUAL:Guid=Guid(0xe693cf68,0xd967,0x4112,[0x87,0x63,0x99,0x17,0x2a,0xee,0x5e,0x5a]);
thread_local!{static SETTING_VISUAL:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub unsafe fn list_visual(h:H,dark:bool)->bool{
 if SETTING_VISUAL.with(|v|v.replace(true)){return false}
 let mut visual:P=std::ptr::null_mut();
 let _=SendMessageW(h,0x10bd,&IID_VISUAL as *const Guid as usize,&mut visual as *mut P as isize);
 let mut sort_ok=false;
 if !visual.is_null(){
  let bg=if dark{rgb(24,24,24)}else{rgb(255,255,255)};
  let fg=if dark{rgb(245,245,245)}else{rgb(25,25,25)};
  let muted=if dark{rgb(180,180,180)}else{rgb(85,85,85)};
  // IVisualProperties::SetColor / GetColor (slots 4 and 5).
  // VPCF_SORTCOLUMN=3 is independent of the list's background.
  for (kind,color) in [(1,fg),(2,bg),(4,muted),(5,bg),(3,bg)]{
   let mut old=0u32;
   let hr=com!(visual,5,unsafe extern "system" fn(P,u32,*mut u32)->Hr,kind,&mut old);
   let ok=if hr>=0&&old==color{true}else{com!(visual,4,unsafe extern "system" fn(P,u32,u32)->Hr,kind,color)>=0};
   if kind==3{sort_ok=ok;}
  }
  release(visual);
 }
 SETTING_VISUAL.with(|v|v.set(false));sort_ok
}

// Some Shell providers set the sort colour through the visual COM interface
// after navigation has completed. Check once per actual paint, not per row
// or timer, and only update if the colour changed.
pub unsafe fn keep_dark_sort_column(h:H){
 if !dark()||SETTING_VISUAL.with(|v|v.replace(true)){return}
 let mut visual:P=std::ptr::null_mut();
 let _=SendMessageW(h,0x10bd,&IID_VISUAL as *const Guid as usize,&mut visual as *mut P as isize);
 if !visual.is_null(){
  let mut color=0u32;let bg=background();
  let hr=com!(visual,5,unsafe extern "system" fn(P,u32,*mut u32)->Hr,3,&mut color);
  if hr>=0&&color!=bg{let _=com!(visual,4,unsafe extern "system" fn(P,u32,u32)->Hr,3,bg);}
  release(visual);
 }
 SETTING_VISUAL.with(|v|v.set(false));
}
pub unsafe fn sort_color(h:H)->Option<u32>{
 let mut visual:P=std::ptr::null_mut();
 let _=SendMessageW(h,0x10bd,&IID_VISUAL as *const Guid as usize,&mut visual as *mut P as isize);
 if visual.is_null(){return None}
 let mut color=0u32;let hr=com!(visual,5,unsafe extern "system" fn(P,u32,*mut u32)->Hr,3,&mut color);release(visual);
 (hr>=0).then_some(color)
}
