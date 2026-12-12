//! On-demand wallpaper export, with no background services.
use crate::{image::{Image,path_w},settings,win::*};
use std::{io::{self,Write},path::{Path,PathBuf},ptr::null_mut,time::{SystemTime,UNIX_EPOCH}};
use windows::{core::HSTRING,Storage::StorageFile,System::UserProfile::UserProfilePersonalizationSettings};
const PNG:Guid=Guid(0x1b7cfaf4,0x713f,0x473c,[0xbb,0xcd,0x61,0x37,0x42,0x5f,0xae,0xaf]);
const BGR24:Guid=Guid(0x6fddc324,0x4e03,0x4bfe,[0xb1,0x85,0x3d,0x77,0x76,0x8d,0xc9,0x0c]);
// Premultiplied BGRA -> opaque BGR, over white for exported wallpaper.
fn row_bgr(src:&[u32],dst:&mut [u8]) { for (p,d) in src.iter().zip(dst.chunks_exact_mut(3)){let inv=255-(p>>24);d[0]=((p&255)+inv).min(255) as u8;d[1]=(((p>>8)&255)+inv).min(255) as u8;d[2]=(((p>>16)&255)+inv).min(255) as u8;} }
unsafe fn bmp(im:&Image,path:&Path)->io::Result<()> {
 let w=im.w as usize;let h=im.h as usize;let stride=(w*3+3)&!3;let bytes=(stride*h) as u32;
 let mut file=io::BufWriter::new(std::fs::File::create(path)?);file.write_all(b"BM")?;file.write_all(&(54+bytes).to_le_bytes())?;file.write_all(&[0;4])?;file.write_all(&54u32.to_le_bytes())?;file.write_all(&40u32.to_le_bytes())?;file.write_all(&im.w.to_le_bytes())?;file.write_all(&im.h.to_le_bytes())?;file.write_all(&1u16.to_le_bytes())?;file.write_all(&24u16.to_le_bytes())?;file.write_all(&0u32.to_le_bytes())?;file.write_all(&bytes.to_le_bytes())?;file.write_all(&[0;16])?;
 let pixels=std::slice::from_raw_parts(im.data,w*h);let mut row=vec![0;stride];for y in (0..h).rev(){row_bgr(&pixels[y*w..(y+1)*w],&mut row[..w*3]);file.write_all(&row)?;}file.flush()
}
unsafe fn png(factory:H,im:&Image,path:&Path)->Result<(),()> {
 if factory.is_null(){return Err(())}
 let mut stream=Com(null_mut());let mut encoder=Com(null_mut());let mut frame=Com(null_mut());let mut props=Com(null_mut());
 let check=|hr:Hr|if hr<0{Err(())}else{Ok(())};
 check(method!(factory,14,unsafe extern "system" fn(H,*mut H)->Hr)(factory,&mut stream.0))?;if stream.0.is_null(){return Err(())}
 let name=path_w(path);check(method!(stream.0,15,unsafe extern "system" fn(H,W,u32)->Hr)(stream.0,name.as_ptr(),0x40000000))?;
 check(method!(factory,8,unsafe extern "system" fn(H,*const Guid,*const Guid,*mut H)->Hr)(factory,&PNG,std::ptr::null(),&mut encoder.0))?;if encoder.0.is_null(){return Err(())}
 check(method!(encoder.0,3,unsafe extern "system" fn(H,H,u32)->Hr)(encoder.0,stream.0,2))?;
 check(method!(encoder.0,10,unsafe extern "system" fn(H,*mut H,*mut H)->Hr)(encoder.0,&mut frame.0,&mut props.0))?;if frame.0.is_null(){return Err(())}
 check(method!(frame.0,3,unsafe extern "system" fn(H,H)->Hr)(frame.0,props.0))?;
 check(method!(frame.0,4,unsafe extern "system" fn(H,u32,u32)->Hr)(frame.0,im.w as u32,im.h as u32))?;
 let mut format=BGR24;check(method!(frame.0,6,unsafe extern "system" fn(H,*mut Guid)->Hr)(frame.0,&mut format))?;
 if format.0!=BGR24.0||format.1!=BGR24.1||format.2!=BGR24.2||format.3!=BGR24.3{return Err(())}
 let w=im.w as usize;let h=im.h as usize;let src=std::slice::from_raw_parts(im.data,w*h);let mut row=vec![0u8;w*3];
 for y in 0..h{row_bgr(&src[y*w..(y+1)*w],&mut row);check(method!(frame.0,10,unsafe extern "system" fn(H,u32,u32,u32,*mut u8)->Hr)(frame.0,1,row.len() as u32,row.len() as u32,row.as_mut_ptr()))?;}
 check(method!(frame.0,12,unsafe extern "system" fn(H)->Hr)(frame.0))?;check(method!(encoder.0,11,unsafe extern "system" fn(H)->Hr)(encoder.0))?;Ok(())
}
pub unsafe fn export(factory:H,im:&Image,lock:bool)->Result<PathBuf,()> {
 let d=settings::directory().map_err(|_|())?.join("wallpapers");std::fs::create_dir_all(&d).map_err(|_|())?;
 let tick=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_|())?.as_nanos();let prefix=if lock{"lock"}else{"desktop"};let ext=if lock{"png"}else{"bmp"};let path=d.join(format!("{}-{}-{}.{}",prefix,std::process::id(),tick,ext));
 let result=if lock{png(factory,im,&path)}else{bmp(im,&path).map_err(|_|())};if result.is_err(){let _=std::fs::remove_file(&path);}result.map(|_|path)
}
pub fn apply(path:&Path,lock:bool)->Result<(),()> {
 if !lock{let p=path_w(path);return if unsafe{SystemParametersInfoW(0x14,0,p.as_ptr() as H,3)}!=0{Ok(())}else{Err(())}}
 // This is invoked on a short-lived MTA thread. WinRT waits never run on the UI STA.
 unsafe{if RoInitialize(1)<0{return Err(())}}
 let result=(||{if !UserProfilePersonalizationSettings::IsSupported().map_err(|_|())?{return Err(())}let p=HSTRING::from(path.to_str().ok_or(())?);let f=StorageFile::GetFileFromPathAsync(&p).map_err(|_|())?.get().map_err(|_|())?;let profile=UserProfilePersonalizationSettings::Current().map_err(|_|())?;if profile.TrySetLockScreenImageAsync(&f).map_err(|_|())?.get().map_err(|_|())?{Ok(())}else{Err(())}})();
 unsafe{RoUninitialize()};result
}
#[cfg(test)] mod tests {use super::*;#[test]fn alpha_export(){let mut d=[0;6];row_bgr(&[0xff123456,0],&mut d);assert_eq!(d,[0x56,0x34,0x12,255,255,255]);}}

const JPEG:Guid=Guid(0x19e4a5aa,0x5662,0x4fc5,[0xa0,0xc0,0x17,0x58,0x02,0x8e,0x10,0x57]);
const BGRA32:Guid=Guid(0x6fddc324,0x4e03,0x4bfe,[0xb1,0x85,0x3d,0x77,0x76,0x8d,0xc9,0x0f]);
fn straight_bgra(src:&[u32],dst:&mut [u8]){
 for (&p,d) in src.iter().zip(dst.chunks_exact_mut(4)){
  let a=p>>24; for (i,c) in d[..3].iter_mut().enumerate(){*c=if a==0{0}else{((((p>>(i*8))&255)*255+a/2)/a).min(255) as u8};}d[3]=a as u8;
 }
}
unsafe fn encode_view(factory:H,im:&Image,path:&Path,alpha:bool)->Result<(),()> {
 if factory.is_null(){return Err(())}
 let mut stream=Com(null_mut());let mut encoder=Com(null_mut());let mut frame=Com(null_mut());let mut props=Com(null_mut());
 let check=|hr:Hr|if hr<0{Err(())}else{Ok(())};
 check(method!(factory,14,unsafe extern "system" fn(H,*mut H)->Hr)(factory,&mut stream.0))?;if stream.0.is_null(){return Err(())}
 let name=path_w(path);check(method!(stream.0,15,unsafe extern "system" fn(H,W,u32)->Hr)(stream.0,name.as_ptr(),0x40000000))?;
 let container=if alpha{&PNG}else{&JPEG};
 check(method!(factory,8,unsafe extern "system" fn(H,*const Guid,*const Guid,*mut H)->Hr)(factory,container,std::ptr::null(),&mut encoder.0))?;if encoder.0.is_null(){return Err(())}
 check(method!(encoder.0,3,unsafe extern "system" fn(H,H,u32)->Hr)(encoder.0,stream.0,2))?;
 check(method!(encoder.0,10,unsafe extern "system" fn(H,*mut H,*mut H)->Hr)(encoder.0,&mut frame.0,&mut props.0))?;if frame.0.is_null(){return Err(())}
 check(method!(frame.0,3,unsafe extern "system" fn(H,H)->Hr)(frame.0,props.0))?;
 check(method!(frame.0,4,unsafe extern "system" fn(H,u32,u32)->Hr)(frame.0,im.w as u32,im.h as u32))?;
 let expected=if alpha{&BGRA32}else{&BGR24};let mut format=Guid(expected.0,expected.1,expected.2,expected.3);
 check(method!(frame.0,6,unsafe extern "system" fn(H,*mut Guid)->Hr)(frame.0,&mut format))?;
 if format.0!=expected.0||format.1!=expected.1||format.2!=expected.2||format.3!=expected.3{return Err(())}
 let w=im.w as usize;let h=im.h as usize;let src=std::slice::from_raw_parts(im.data,w*h);let mut row=vec![0u8;w*if alpha{4}else{3}];
 for y in 0..h{if alpha{straight_bgra(&src[y*w..(y+1)*w],&mut row)}else{row_bgr(&src[y*w..(y+1)*w],&mut row)};check(method!(frame.0,10,unsafe extern "system" fn(H,u32,u32,u32,*mut u8)->Hr)(frame.0,1,row.len() as u32,row.len() as u32,row.as_mut_ptr()))?;}
 check(method!(frame.0,12,unsafe extern "system" fn(H)->Hr)(frame.0))?;check(method!(encoder.0,11,unsafe extern "system" fn(H)->Hr)(encoder.0))?;Ok(())
}
// Stage beside destination; never truncate an existing image if encoding fails.
pub unsafe fn save_as(factory:H,im:&Image,source:&Path,target:&Path,kind:u32,replace:bool)->Result<(),()> {
 let parent=target.parent().ok_or(())?;
 let tick=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_|())?.as_nanos();
 let temp=parent.join(format!(".pvl-{}-{}.tmp",std::process::id(),tick));
 std::fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|_|())?;
 let result=match kind{1=>std::fs::copy(source,&temp).map(|_|()).map_err(|_|()),2=>encode_view(factory,im,&temp,true),3=>encode_view(factory,im,&temp,false),4=>bmp(im,&temp).map_err(|_|()),_=>Err(())};
 let result=result.and_then(|_|if MoveFileExW(path_w(&temp).as_ptr(),path_w(target).as_ptr(),if replace{1}else{0})!=0{Ok(())}else{Err(())});
 if result.is_err(){let _=std::fs::remove_file(&temp);}result
}
#[cfg(test)] mod export_tests {use super::*;#[test] fn unpremultiply(){let mut d=[0;8];straight_bgra(&[0x80804020,0],&mut d);assert_eq!(d,[64,128,255,128,0,0,0,0]);}}
