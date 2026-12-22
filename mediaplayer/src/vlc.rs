use crate::win::{self, H, NULL};
use std::{ffi::{c_char,CStr,CString},path::{Path,PathBuf},os::windows::ffi::OsStrExt};
#[repr(C)] pub struct Track { id:i32, name:*const c_char, next:*mut Track }
macro_rules! api {
 ($($field:ident : ($ty:ty) => $name:literal),+ $(,)?) => {
 struct Api { $($field:$ty,)+ }
 impl Api { unsafe fn load(lib:H)->Result<Self,String>{Ok(Self{$($field:{let p=win::GetProcAddress(lib,concat!($name,"\0").as_ptr());if p.is_null(){return Err(format!("Missing LibVLC symbol: {}",$name));}std::mem::transmute::<H,$ty>(p)},)+})} }
 }
}
api!{
 errmsg:(unsafe extern "C" fn()->*const c_char) =>"libvlc_errmsg",
 new:(unsafe extern "C" fn(i32,*const *const c_char)->H) =>"libvlc_new",
 release:(unsafe extern "C" fn(H)->()) =>"libvlc_release",
 player_new:(unsafe extern "C" fn(H)->H) =>"libvlc_media_player_new",
 player_release:(unsafe extern "C" fn(H)->()) =>"libvlc_media_player_release",
 media_new:(unsafe extern "C" fn(H,*const c_char)->H) =>"libvlc_media_new_path",
 media_release:(unsafe extern "C" fn(H)->()) =>"libvlc_media_release",
 media_get:(unsafe extern "C" fn(H)->H) =>"libvlc_media_player_get_media",
 media_meta:(unsafe extern "C" fn(H,u32)->*mut c_char) =>"libvlc_media_get_meta",
 free:(unsafe extern "C" fn(H)->()) =>"libvlc_free",
 set_media:(unsafe extern "C" fn(H,H)->()) =>"libvlc_media_player_set_media",
 hwnd:(unsafe extern "C" fn(H,H)->()) =>"libvlc_media_player_set_hwnd",
 mouse:(unsafe extern "C" fn(H,u32)->()) =>"libvlc_video_set_mouse_input",
 keys:(unsafe extern "C" fn(H,u32)->()) =>"libvlc_video_set_key_input",
 play:(unsafe extern "C" fn(H)->i32) =>"libvlc_media_player_play",
 pause:(unsafe extern "C" fn(H,i32)->()) =>"libvlc_media_player_set_pause",
 stop:(unsafe extern "C" fn(H)->()) =>"libvlc_media_player_stop",
 state:(unsafe extern "C" fn(H)->i32) =>"libvlc_media_player_get_state",
 time:(unsafe extern "C" fn(H)->i64) =>"libvlc_media_player_get_time",
 length:(unsafe extern "C" fn(H)->i64) =>"libvlc_media_player_get_length",
 set_time:(unsafe extern "C" fn(H,i64)->()) =>"libvlc_media_player_set_time",
 seekable:(unsafe extern "C" fn(H)->i32) =>"libvlc_media_player_is_seekable",
 has_vout:(unsafe extern "C" fn(H)->u32) =>"libvlc_media_player_has_vout",
 volume:(unsafe extern "C" fn(H,i32)->i32) =>"libvlc_audio_set_volume",
 rate:(unsafe extern "C" fn(H,f32)->i32) =>"libvlc_media_player_set_rate",
 audio_tracks:(unsafe extern "C" fn(H)->*mut Track) =>"libvlc_audio_get_track_description",
 sub_tracks:(unsafe extern "C" fn(H)->*mut Track) =>"libvlc_video_get_spu_description",
 track_release:(unsafe extern "C" fn(*mut Track)->()) =>"libvlc_track_description_list_release",
 set_audio:(unsafe extern "C" fn(H,i32)->i32) =>"libvlc_audio_set_track",
 set_sub:(unsafe extern "C" fn(H,i32)->i32) =>"libvlc_video_set_spu",
 slave:(unsafe extern "C" fn(H,u32,*const c_char,bool)->i32) =>"libvlc_media_player_add_slave",
 video_size:(unsafe extern "C" fn(H,u32,*mut u32,*mut u32)->i32) =>"libvlc_video_get_size",
 scale:(unsafe extern "C" fn(H,f32)->()) =>"libvlc_video_set_scale",
 aspect:(unsafe extern "C" fn(H,*const c_char)->()) =>"libvlc_video_set_aspect_ratio",
 eq_new:(unsafe extern "C" fn(u32)->H) =>"libvlc_audio_equalizer_new_from_preset",
 eq_release:(unsafe extern "C" fn(H)->()) =>"libvlc_audio_equalizer_release",
 eq_set:(unsafe extern "C" fn(H,H)->i32) =>"libvlc_media_player_set_equalizer",
 eq_count:(unsafe extern "C" fn()->u32) =>"libvlc_audio_equalizer_get_preset_count",
 eq_name:(unsafe extern "C" fn(u32)->*const c_char) =>"libvlc_audio_equalizer_get_preset_name",
}
pub struct Player{lib:H,api:Api,instance:H,p:H}
fn runtime()->Option<PathBuf>{let exe=std::env::current_exe().ok()?;let here=exe.parent()?;let dirs=[here.join("vlc"),here.to_path_buf()];dirs.into_iter().find(|p|p.join("libvlc.dll").is_file()&&p.join("plugins").is_dir())}
impl Api{
 fn error(&self,context:&str)->String{unsafe{let p=(self.errmsg)();if p.is_null(){context.to_owned()}else{format!("{context}: {}",CStr::from_ptr(p).to_string_lossy())}}}
}
impl Player{
 pub unsafe fn new(hwnd:H,compat:bool)->Result<Self,String>{
  let dir=runtime().ok_or("LibVLC runtime missing. Run build.bat and keep the vlc folder beside MediaPlayerLite.exe.")?;
  std::env::set_var("VLC_PLUGIN_PATH",dir.join("plugins"));
  let path:Vec<u16>=dir.join("libvlc.dll").as_os_str().encode_wide().chain(Some(0)).collect();
  let lib=win::LoadLibraryExW(path.as_ptr(),NULL,0x1100);if lib.is_null(){return Err(format!("Could not load LibVLC x64 DLLs from {}: {}",dir.display(),std::io::Error::last_os_error()))}
  let api=match Api::load(lib){Ok(a)=>a,Err(e)=>{win::FreeLibrary(lib);return Err(e)}};
  let mut args=vec!["--ignore-config","--no-video-title-show","--no-osd","--no-metadata-network-access","--avcodec-hw=any","--file-caching=300","--autoscale"];
  if compat {args.push("--vout=direct3d9");}
  let args:Vec<_>=args.iter().map(|s|CString::new(*s).unwrap()).collect();let ptrs:Vec<_>=args.iter().map(|s|s.as_ptr()).collect();
  let instance=(api.new)(ptrs.len() as i32,ptrs.as_ptr());if instance.is_null(){let e=api.error("LibVLC initialization failed");win::FreeLibrary(lib);return Err(e)}
  let p=(api.player_new)(instance);if p.is_null(){(api.release)(instance);win::FreeLibrary(lib);return Err("Could not create media player.".into())}
  (api.hwnd)(p,hwnd);(api.mouse)(p,0);(api.keys)(p,0);(api.scale)(p,0.0);Ok(Self{lib,api,instance,p})
 }
 pub fn open(&self,path:&Path)->Result<(),String>{let s=CString::new(path.to_string_lossy().as_bytes()).map_err(|_|"Invalid filename")?;unsafe{(self.api.stop)(self.p);let m=(self.api.media_new)(self.instance,s.as_ptr());if m.is_null(){return Err(self.api.error("Unable to open media"))}(self.api.set_media)(self.p,m);(self.api.media_release)(m);self.fit();if (self.api.play)(self.p)!=0{return Err(self.api.error("Playback failed"))}}Ok(())}
 pub fn fit(&self){unsafe{(self.api.aspect)(self.p,std::ptr::null());(self.api.scale)(self.p,0.0);}}
 pub fn state(&self)->i32{unsafe{(self.api.state)(self.p)}}
 pub fn time(&self)->i64{unsafe{(self.api.time)(self.p)}}
 pub fn length(&self)->i64{unsafe{(self.api.length)(self.p)}}
 pub fn has_video(&self)->bool{unsafe{(self.api.has_vout)(self.p)>0}}
 pub fn toggle(&self){unsafe{match self.state(){3|2|1=>(self.api.pause)(self.p,1),4=>(self.api.pause)(self.p,0),_=>{(self.api.play)(self.p);}}}}
 pub fn stop(&self){unsafe{(self.api.stop)(self.p)}}
 pub fn seek(&self,ms:i64){unsafe{if (self.api.seekable)(self.p)!=0{(self.api.set_time)(self.p,ms.clamp(0,self.length().max(0)));}}}
 pub fn volume(&self,v:i32){unsafe{(self.api.volume)(self.p,v);}}
 pub fn rate(&self,v:f32)->bool{unsafe{(self.api.rate)(self.p,v)==0}}
 pub fn meta(&self,id:u32)->String{unsafe{let m=(self.api.media_get)(self.p);if m.is_null(){return String::new()}let s=(self.api.media_meta)(m,id);(self.api.media_release)(m);if s.is_null(){return String::new()}let val=CStr::from_ptr(s).to_string_lossy().into_owned();(self.api.free)(s.cast());val}}
 pub fn tracks(&self,sub:bool)->Vec<(i32,String)>{unsafe{let head=if sub{(self.api.sub_tracks)(self.p)}else{(self.api.audio_tracks)(self.p)};let mut p=head;let mut v=vec![];while !p.is_null()&&v.len()<256{let t=&*p;let name=if t.name.is_null(){format!("Track {}",t.id)}else{CStr::from_ptr(t.name).to_string_lossy().into_owned()};v.push((t.id,name));p=t.next;}if !head.is_null(){(self.api.track_release)(head)}v}}
 pub fn select_track(&self,sub:bool,id:i32){unsafe{if sub{(self.api.set_sub)(self.p,id);}else{(self.api.set_audio)(self.p,id);}}}
 pub fn add_sub(&self,path:&Path)->bool{let raw=path.to_string_lossy().replace('\\',"/");let mut uri=if raw.starts_with("//"){"file:".to_owned()}else{"file:///".to_owned()};for b in raw.bytes(){if b.is_ascii_alphanumeric()||b"-._~/:".contains(&b){uri.push(b as char)}else{uri.push_str(&format!("%{b:02X}"))}}let Ok(s)=CString::new(uri)else{return false};unsafe{(self.api.slave)(self.p,0,s.as_ptr(),true)==0}}
 pub fn size(&self)->(u32,u32){let(mut w,mut h)=(0,0);unsafe{(self.api.video_size)(self.p,0,&mut w,&mut h);} (w,h)}
 pub fn presets(&self)->Vec<String>{unsafe{(0..(self.api.eq_count)()).map(|i|{let p=(self.api.eq_name)(i);if p.is_null(){format!("Preset {i}")}else{CStr::from_ptr(p).to_string_lossy().into_owned()}}).collect()}}
 pub fn equalizer(&self,preset:Option<u32>){unsafe{let eq=preset.map(|p|(self.api.eq_new)(p)).unwrap_or(NULL);(self.api.eq_set)(self.p,eq);if !eq.is_null(){(self.api.eq_release)(eq)}}}
}
impl Drop for Player{fn drop(&mut self){unsafe{(self.api.stop)(self.p);(self.api.player_release)(self.p);(self.api.release)(self.instance);win::FreeLibrary(self.lib);}}}
