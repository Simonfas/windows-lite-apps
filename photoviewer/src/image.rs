use crate::win::*;
use std::{mem::zeroed,ptr::null_mut, path::Path, os::windows::ffi::OsStrExt};
const FACTORY:Guid=Guid(0xcacaf262,0x9370,0x4615,[0xa1,0x3b,0x9f,0x55,0x39,0xda,0x4c,0x0a]);
const FACTORY_IID:Guid=Guid(0xec5ec8a9,0xc395,0x4314,[0x9c,0x77,0x54,0xd7,0xa9,0x35,0xff,0x70]);
const PBGRA:Guid=Guid(0x6fddc324,0x4e03,0x4bfe,[0xb1,0x85,0x3d,0x77,0x76,0x8d,0xc9,0x10]);
pub fn path_w(p:&Path)->Vec<u16>{p.as_os_str().encode_wide().chain(Some(0)).collect()}
pub unsafe fn factory()->Com{let mut p=null_mut();CoCreateInstance(&FACTORY,null_mut(),1,&FACTORY_IID,&mut p);Com(p)}
pub struct Image{pub dc:H,pub bitmap:H,old:H,pub data:*mut u32,pub w:i32,pub h:i32,pub alpha:bool}
impl Drop for Image{fn drop(&mut self){unsafe{SelectObject(self.dc,self.old);DeleteObject(self.bitmap);DeleteDC(self.dc);}}}
impl Image{
 pub(crate) unsafe fn new(w:i32,h:i32)->Result<Self,()> {let mut bi:BitmapInfo=zeroed();bi.size=40;bi.width=w;bi.height=-h;bi.planes=1;bi.bits=32;let mut data=null_mut();let dc=CreateCompatibleDC(null_mut());if dc.is_null(){return Err(())}let bitmap=CreateDIBSection(dc,&bi,0,&mut data,null_mut(),0);if bitmap.is_null(){DeleteDC(dc);return Err(())}let old=SelectObject(dc,bitmap);if old.is_null()||old as isize == -1{DeleteObject(bitmap);DeleteDC(dc);return Err(())}Ok(Self{dc,bitmap,old,data:data.cast(),w,h,alpha:false})}
 pub unsafe fn load(factory:H,path:&Path)->Result<Self,()> {if factory.is_null(){return Err(())}let p=path_w(path);let mut dec=Com(null_mut());let mut frame=Com(null_mut());let mut conv=Com(null_mut());
 let hr=method!(factory,3,unsafe extern "system" fn(H,W,*const Guid,u32,u32,*mut H)->Hr)(factory,p.as_ptr(),std::ptr::null(),0x80000000,0,&mut dec.0);if hr<0||dec.0.is_null(){return Err(())}
 if method!(dec.0,13,unsafe extern "system" fn(H,u32,*mut H)->Hr)(dec.0,0,&mut frame.0)<0||frame.0.is_null(){return Err(())}
 let(mut w,mut h)=(0u32,0u32);if method!(frame.0,3,unsafe extern "system" fn(H,*mut u32,*mut u32)->Hr)(frame.0,&mut w,&mut h)<0||w==0||h==0||w>30000||h>30000||w as u64*h as u64>80_000_000{return Err(())}
 if method!(factory,10,unsafe extern "system" fn(H,*mut H)->Hr)(factory,&mut conv.0)<0||conv.0.is_null(){return Err(())}
 if method!(conv.0,8,unsafe extern "system" fn(H,H,*const Guid,u32,H,f64,u32)->Hr)(conv.0,frame.0,&PBGRA,0,null_mut(),0.,0)<0{return Err(())}
 let mut im=Self::new(w as i32,h as i32)?;if method!(conv.0,7,unsafe extern "system" fn(H,H,u32,u32,*mut u8)->Hr)(conv.0,null_mut(),w*4,w*h*4,im.data.cast())<0{return Err(())}
 im.alpha=std::slice::from_raw_parts(im.data,w as usize*h as usize).iter().any(|px|px>>24!=255);
 Ok(im)}
 pub unsafe fn rotate(&self)->Result<Self,()> {let mut im=Self::new(self.h,self.w)?;im.alpha=self.alpha;let w=self.w as usize;let h=self.h as usize;let src=std::slice::from_raw_parts(self.data,w*h);let dst=std::slice::from_raw_parts_mut(im.data,w*h);for y in 0..h{for x in 0..w{dst[x*h+h-1-y]=src[y*w+x];}}Ok(im)}
}
const FILE_OP:Guid=Guid(0x3ad05575,0x8857,0x4850,[0x92,0x77,0x11,0xb8,0x5b,0xdb,0x8e,0x09]);
const FILE_OP_IID:Guid=Guid(0x947aab5f,0x0a5c,0x4c13,[0xb4,0xd6,0x4b,0xf7,0x83,0x6f,0xc9,0xf8]);
const SHELL_ITEM:Guid=Guid(0x43826d1e,0xe718,0x42ee,[0xbc,0x55,0xa1,0xe2,0x61,0xc3,0x7b,0xfe]);
pub unsafe fn recycle(hwnd:H,path:&Path)->Result<(),()> {if !std::fs::symlink_metadata(path).map(|m|m.file_type().is_file()).unwrap_or(false){return Err(())}let p=path_w(path);if p.len()<4||p[1]!=58||p[2]!=92||GetDriveTypeW([p[0],58,92,0].as_ptr())!=3{return Err(())}let mut item=Com(null_mut());let mut op=Com(null_mut());if SHCreateItemFromParsingName(p.as_ptr(),null_mut(),&SHELL_ITEM,&mut item.0)<0||item.0.is_null(){return Err(())}if CoCreateInstance(&FILE_OP,null_mut(),1,&FILE_OP_IID,&mut op.0)<0||op.0.is_null(){return Err(())}
 // Request recycling, never call DeleteFile or std::fs::remove_file. Keep Shell confirmation for exceptional permanent-delete cases.
 if method!(op.0,5,unsafe extern "system" fn(H,u32)->Hr)(op.0,0x00080000|0x20000000|0x40|0x4000|0x10|0x4|0x400|0x00100000|0x2000)<0{return Err(())}
 if method!(op.0,9,unsafe extern "system" fn(H,H)->Hr)(op.0,hwnd)<0{return Err(())}
 if method!(op.0,18,unsafe extern "system" fn(H,H,H)->Hr)(op.0,item.0,null_mut())<0{return Err(())}
 let result=method!(op.0,21,unsafe extern "system" fn(H)->Hr)(op.0);let mut aborted=0;let check=method!(op.0,22,unsafe extern "system" fn(H,*mut i32)->Hr)(op.0,&mut aborted);if result<0||check<0||aborted!=0||path.exists(){Err(())}else{Ok(())}}
#[cfg(test)] mod tests{use super::*;use std::mem::size_of;#[test] fn abi(){assert_eq!(size_of::<BitmapInfo>(),44);assert_eq!(size_of::<Ofn>(),152);assert_eq!(size_of::<WndClass>(),72);assert_eq!(size_of::<Paint>(),72);assert_eq!(size_of::<Placement>(),44);}}
