//! Drive capacity is fetched outside the GUI thread, once per opening or
//! explicit refresh of This PC. No periodic scanning or network I/O.
use crate::{model,win::*};
use std::{sync::{Mutex,atomic::{AtomicBool,Ordering}},ptr::null_mut,mem::{size_of,zeroed}};
#[derive(Clone,Copy)]pub struct Capacity{pub free:u64,pub total:u64}
static CAPACITY:Mutex<[Option<Capacity>;26]>=Mutex::new([None;26]);
static RUNNING:AtomicBool=AtomicBool::new(false);
pub const READY:u32=0x8007;
pub fn refresh(owner:H){if RUNNING.swap(true,Ordering::AcqRel){return}let started=std::thread::Builder::new().name("drive-capacity".into()).spawn(move||unsafe{
 let mut old=0;SetThreadErrorMode(1,&mut old);let mask=GetLogicalDrives();let mut values=[None;26];
 for (i,slot) in values.iter_mut().enumerate(){if mask&(1<<i)==0{continue}let root=wide(&format!("{}:\\",(b'A'+i as u8)as char));if !matches!(GetDriveTypeW(root.as_ptr()),2|3){continue}let(mut free,mut total)=(0,0);if GetDiskFreeSpaceExW(root.as_ptr(),&mut free,&mut total,null_mut())!=0&&total>0{*slot=Some(Capacity{free,total});}}
 if let Ok(mut cache)=CAPACITY.lock(){*cache=values;}RUNNING.store(false,Ordering::Release);if IsWindow(owner)!=0{PostMessageW(owner,READY,0,0);}
 });if started.is_err(){RUNNING.store(false,Ordering::Release);}}
pub fn capacity(label:&str)->Option<Capacity>{let index=model::drive_letter(label)?;CAPACITY.lock().ok()?.get(index).copied().flatten()}
pub fn format_bytes(n:u64,da:bool)->String{let mut f=n as f64;let mut unit="B";for u in ["KB","MB","GB","TB","PB"]{if f<1024.0{break}f/=1024.0;unit=u;}let mut s=if f>=100.0||unit=="B"{format!("{f:.0}")}else{format!("{f:.1}")};if da{s=s.replace('.',",");}format!("{s} {unit}")}
pub unsafe fn configure_tiles(list:H){if SendMessageW(list,0x108f,0,0)!=4{return}let dpi=GetDpiForWindow(list).max(96) as i32;let scale=|v:i32|v*dpi/96;let info=TileViewInfo{size:size_of::<TileViewInfo>()as u32,mask:1|2,flags:3,tile:Point{x:scale(290),y:scale(68)},lines:2,margin:Rect::default()};SendMessageW(list,0x10a2,0,&info as *const TileViewInfo as isize);}
pub unsafe fn item_label(list:H,index:i32)->Option<(String,i32)>{let mut buf=[0u16;512];let mut item:LvItem=zeroed();item.mask=1|2;item.item=index;item.text=buf.as_mut_ptr();item.text_max=buf.len()as i32;item.image=-1;if SendMessageW(list,0x104b,0,&mut item as *mut LvItem as isize)==0||item.text.is_null()||item.text as isize==-1{return None}let mut n=0;while n<buf.len()-1&&*item.text.add(n)!=0{n+=1;}Some((String::from_utf16_lossy(std::slice::from_raw_parts(item.text,n)),item.image))}
#[test]fn human_size(){assert_eq!(format_bytes(1024*1024*1024,false),"1.0 GB");assert_eq!(format_bytes(1536,true),"1,5 KB");}
