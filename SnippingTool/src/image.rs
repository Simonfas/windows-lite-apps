use crate::{core::{Area,P,Stroke,Tool,scan_spans},win::*};
use std::{mem::zeroed,ptr::{null,null_mut},path::Path,os::windows::ffi::OsStrExt};
#[repr(C)] struct Startup {version:u32,callback:H,background:i32,codecs:i32}
#[repr(C)] struct FPoint{x:f32,y:f32}
#[link(name="gdiplus")] extern "system" {
 fn GdiplusStartup(token:*mut usize,input:*const Startup,output:H)->i32;
 fn GdiplusShutdown(token:usize);
 fn GdipCreateFromHDC(dc:H,g:*mut H)->i32;
 fn GdipDeleteGraphics(g:H)->i32;
 fn GdipSetSmoothingMode(g:H,mode:i32)->i32;
 fn GdipCreatePen1(color:u32,width:f32,unit:i32,p:*mut H)->i32;
 fn GdipSetPenStartCap(p:H,cap:i32)->i32;
 fn GdipSetPenEndCap(p:H,cap:i32)->i32;
 fn GdipSetPenLineJoin(p:H,join:i32)->i32;
 fn GdipDeletePen(p:H)->i32;
 fn GdipDrawLines(g:H,p:H,points:*const FPoint,count:i32)->i32;
 fn GdipDrawLine(g:H,p:H,x:f32,y:f32,x2:f32,y2:f32)->i32;
 fn GdipDrawRectangle(g:H,p:H,x:f32,y:f32,w:f32,h:f32)->i32;
 fn GdipDrawEllipse(g:H,p:H,x:f32,y:f32,w:f32,h:f32)->i32;
 fn GdipCreateBitmapFromScan0(w:i32,h:i32,stride:i32,format:i32,p:*mut u8,b:*mut H)->i32;
 fn GdipGetImageGraphicsContext(im:H,g:*mut H)->i32;
 fn GdipSaveImageToFile(im:H,path:W,clsid:*const Guid,params:H)->i32;
 fn GdipDisposeImage(im:H)->i32;
 fn GdipLoadImageFromFile(path:W,im:*mut H)->i32;
 fn GdipGetImageWidth(im:H,w:*mut u32)->i32;
 fn GdipGetImageHeight(im:H,h:*mut u32)->i32;
 fn GdipDrawImageRectI(g:H,im:H,x:i32,y:i32,w:i32,h:i32)->i32;
 fn GdipSetCompositingMode(g:H,m:i32)->i32;
}
pub struct GdiPlus(usize);
impl GdiPlus{pub unsafe fn init()->Result<Self,()>{let mut t=0;let s=Startup{version:1,callback:null_mut(),background:0,codecs:0};if GdiplusStartup(&mut t,&s,null_mut())==0{Ok(Self(t))}else{Err(())}}}
impl Drop for GdiPlus{fn drop(&mut self){unsafe{GdiplusShutdown(self.0)}}}
pub struct Bitmap{pub dc:H,bmp:H,old:H,pub data:*mut u32,pub w:i32,pub h:i32,pub alpha:bool}
impl Drop for Bitmap{fn drop(&mut self){unsafe{SelectObject(self.dc,self.old);DeleteObject(self.bmp);DeleteDC(self.dc);}}}
impl Bitmap{
 pub unsafe fn new(w:i32,h:i32)->Result<Self,()>{if w<=0||h<=0||w as i64*h as i64>80_000_000{return Err(())}let dc=CreateCompatibleDC(null_mut());if dc.is_null(){return Err(())}let bi=BitmapInfo{size:40,width:w,height:-h,planes:1,bits:32,compression:0,image_size:0,xp:0,yp:0,used:0,important:0,color:0};let mut bits=null_mut();let bmp=CreateDIBSection(dc,&bi,0,&mut bits,null_mut(),0);if bmp.is_null()||bits.is_null(){if !bmp.is_null(){DeleteObject(bmp);}DeleteDC(dc);return Err(())}let old=SelectObject(dc,bmp);if old.is_null()||old as isize == -1{DeleteObject(bmp);DeleteDC(dc);return Err(())}Ok(Self{dc,bmp,old,data:bits.cast(),w,h,alpha:false})}
 pub fn area(&self)->Area{Area{x:0,y:0,w:self.w,h:self.h}}
 pub unsafe fn pixels(&mut self)->&mut [u32]{GdiFlush();std::slice::from_raw_parts_mut(self.data,(self.w as usize)*(self.h as usize))}
 pub unsafe fn capture(a:Area)->Result<Self,()>{let mut b=Self::new(a.w,a.h)?;b.refresh(a)?;for p in b.pixels(){*p|=0xff000000}Ok(b)}
 pub unsafe fn refresh(&mut self,a:Area)->Result<(),()>{let dc=GetDC(null_mut());if dc.is_null(){return Err(())}let ok=BitBlt(self.dc,0,0,self.w,self.h,dc,a.x,a.y,0x40cc0020);ReleaseDC(null_mut(),dc);GdiFlush();if ok==0{Err(())}else{Ok(())}}
 pub unsafe fn cut(&self,a:Area,poly:&[P])->Result<Self,()>{let a=self.area().intersect(a);let mut b=Self::new(a.w,a.h)?;GdiFlush();b.alpha=self.alpha;if poly.is_empty(){for y in 0..a.h{std::ptr::copy_nonoverlapping(self.data.add(((a.y+y)*self.w+a.x) as usize),b.data.add((y*a.w) as usize),a.w as usize)}}else{b.alpha=true;let w=a.w as usize;let dst=b.pixels();dst.fill(0);for y in 0..a.h{for (l,r) in scan_spans(poly,y+a.y){let l=l.max(a.x);let r=r.min(a.x+a.w);if r>l{std::ptr::copy_nonoverlapping(self.data.add(((y+a.y)*self.w+l) as usize),dst.as_mut_ptr().add(y as usize*w+(l-a.x) as usize),(r-l) as usize)}}}}Ok(b)}
 pub unsafe fn draw(&self,d:H,a:Area,src:Area){if a.w<=0||a.h<=0{return}if self.alpha{AlphaBlend(d,a.x,a.y,a.w,a.h,self.dc,src.x,src.y,src.w,src.h,Blend{op:0,flags:0,alpha:255,format:1});}else{SetStretchBltMode(d,if a.w<src.w||a.h<src.h{4}else{3});SetBrushOrgEx(d,0,0,null_mut());StretchBlt(d,a.x,a.y,a.w,a.h,self.dc,src.x,src.y,src.w,src.h,0xcc0020);}}
 pub unsafe fn load(path:&Path)->Result<Self,()>{let mut im=null_mut();let wpath=path_w(path);if GdipLoadImageFromFile(wpath.as_ptr(),&mut im)!=0{return Err(())}let result=(||{let (mut w,mut h)=(0,0);if GdipGetImageWidth(im,&mut w)!=0||GdipGetImageHeight(im,&mut h)!=0{return Err(())}let mut b=Self::new(w as i32,h as i32)?;let mut target=null_mut();if GdipCreateBitmapFromScan0(b.w,b.h,b.w*4,0x000e200b,b.data.cast(),&mut target)!=0{return Err(())}let mut g=null_mut();let ok=GdipGetImageGraphicsContext(target,&mut g)==0;if ok{GdipSetCompositingMode(g,1);GdipDrawImageRectI(g,im,0,0,b.w,b.h);GdipDeleteGraphics(g);}GdipDisposeImage(target);if !ok{return Err(())}b.alpha=b.pixels().iter().any(|p|p>>24!=255);Ok(b)})();GdipDisposeImage(im);result}
 pub unsafe fn render(&self,view:Area,strokes:impl Iterator<Item=Stroke>)->Result<Self,()>{let b=self.cut(view,&[])?;let mut strokes=strokes.peekable();if strokes.peek().is_none(){return Ok(b)}let mut im=null_mut();if GdipCreateBitmapFromScan0(b.w,b.h,b.w*4,0x000e200b,b.data.cast(),&mut im)!=0{return Err(())}let mut g=null_mut();if GdipGetImageGraphicsContext(im,&mut g)!=0{GdipDisposeImage(im);return Err(())}GdipSetSmoothingMode(g,4);for s in strokes{draw_stroke(g,&s,view,Area{x:0,y:0,w:b.w,h:b.h});}GdipDeleteGraphics(g);GdipDisposeImage(im);let mut b=b;b.alpha=self.alpha||b.pixels().iter().any(|p|p>>24!=255);Ok(b)}
 pub unsafe fn save(&self,path:&Path)->Result<(),()>{let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("png").to_ascii_lowercase();let first=match ext.as_str(){"png"=>0x557cf406,"jpg"|"jpeg"=>0x557cf401,"bmp"=>0x557cf400,_=>return Err(())};let guid=Guid(first,0x1a04,0x11d3,[0x9a,0x73,0,0,0xf8,0x1e,0xf3,0x2e]);let mut im=null_mut();GdiFlush();if GdipCreateBitmapFromScan0(self.w,self.h,self.w*4,0x000e200b,self.data.cast(),&mut im)!=0{return Err(())}let result=GdipSaveImageToFile(im,path_w(path).as_ptr(),&guid,null_mut());GdipDisposeImage(im);if result==0{Ok(())}else{Err(())}}
 pub unsafe fn clipboard(&self,hwnd:H)->Result<(),()>{let bytes=self.w as usize*self.h as usize*4;let mem=GlobalAlloc(0x42,40+bytes);if mem.is_null(){return Err(())}let p=GlobalLock(mem) as *mut u8;if p.is_null(){GlobalFree(mem);return Err(())}let bi=BitmapInfo{size:40,width:self.w,height:self.h,planes:1,bits:32,compression:0,image_size:bytes as u32,xp:0,yp:0,used:0,important:0,color:0};std::ptr::copy_nonoverlapping((&bi as *const BitmapInfo).cast::<u8>(),p,40);GdiFlush();for y in 0..self.h as usize{std::ptr::copy_nonoverlapping(self.data.add(y*self.w as usize).cast::<u8>(),p.add(40+(self.h as usize-1-y)*self.w as usize*4),self.w as usize*4)}GlobalUnlock(mem);if OpenClipboard(hwnd)==0{GlobalFree(mem);return Err(())}let ok=EmptyClipboard()!=0&&!SetClipboardData(8,mem).is_null();CloseClipboard();if !ok{GlobalFree(mem);Err(())}else{Ok(())}}
}
pub fn path_w(p:&Path)->Vec<u16>{p.as_os_str().encode_wide().chain(Some(0)).collect()}
pub unsafe fn preview_strokes(d:H,view:Area,target:Area,strokes:impl Iterator<Item=Stroke>){let mut g=null_mut();if GdipCreateFromHDC(d,&mut g)!=0{return}GdipSetSmoothingMode(g,4);for s in strokes{draw_stroke(g,&s,view,target)}GdipDeleteGraphics(g);}
unsafe fn draw_stroke(g:H,s:&Stroke,view:Area,target:Area){if s.points.is_empty()||view.w==0||view.h==0{return}let z=target.w as f32/view.w as f32;let zy=target.h as f32/view.h as f32;let f=|p:P|FPoint{x:target.x as f32+(p.x-view.x) as f32*z,y:target.y as f32+(p.y-view.y) as f32*zy};let a=f(s.points[0]);let b=f(*s.points.last().unwrap());let mut pen=null_mut();let alpha=if s.tool==Tool::Highlighter{0x65}else{0xff};let c=(alpha<<24)|(s.color&0xffffff);if GdipCreatePen1(c,(s.width*z).max(1.0),2,&mut pen)!=0{return}GdipSetPenStartCap(pen,2);GdipSetPenEndCap(pen,2);GdipSetPenLineJoin(pen,2);match s.tool{Tool::Pen|Tool::Highlighter=>{if s.points.len()==1{GdipDrawLine(g,pen,a.x,a.y,a.x+0.1,a.y+0.1);}else{let p:Vec<_>=s.points.iter().map(|&p|f(p)).collect();GdipDrawLines(g,pen,p.as_ptr(),p.len() as i32);}},Tool::Rectangle=>{GdipDrawRectangle(g,pen,a.x.min(b.x),a.y.min(b.y),(a.x-b.x).abs(),(a.y-b.y).abs());},Tool::Ellipse=>{GdipDrawEllipse(g,pen,a.x.min(b.x),a.y.min(b.y),(a.x-b.x).abs(),(a.y-b.y).abs());},Tool::Line|Tool::Arrow=>{GdipDrawLine(g,pen,a.x,a.y,b.x,b.y);if s.tool==Tool::Arrow{let t=(b.y-a.y).atan2(b.x-a.x);let l=(12.0*z).max(s.width*z*3.0);for o in [-0.55f32,0.55]{GdipDrawLine(g,pen,b.x,b.y,b.x-l*(t+o).cos(),b.y-l*(t+o).sin());}}},_=>{}}GdipDeletePen(pen);}
pub unsafe fn choose_file(h:H,save:bool,video:bool,da:bool)->Option<std::path::PathBuf>{let mut buf=[0u16;32768];let filter=if video{ "MP4 video\0*.mp4\0\0" }else if save{"PNG image\0*.png\0JPEG image\0*.jpg;*.jpeg\0Bitmap image\0*.bmp\0\0"}else{"Images\0*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.tif;*.tiff\0All files\0*.*\0\0"};let filter=wide(filter);let title=wide(if save{if da{"Gem som"}else{"Save as"}}else{if da{"Åbn billede"}else{"Open image"}});let ext=wide(if video{"mp4"}else{"png"});if save{let name=wide(if video{"Recording"}else{"Screenshot"});buf[..name.len()].copy_from_slice(&name);}let mut ofn:Ofn=zeroed();ofn.size=std::mem::size_of::<Ofn>() as u32;ofn.owner=h;ofn.filter=filter.as_ptr();ofn.filter_index=1;ofn.file=buf.as_mut_ptr();ofn.max_file=buf.len() as u32;ofn.title=title.as_ptr();ofn.flags=0x80000|0x800|0x4|0x8|if save{2}else{0x1000};ofn.def_ext=if save{ext.as_ptr()}else{null()};let ok=if save{GetSaveFileNameW(&mut ofn)}else{GetOpenFileNameW(&mut ofn)};if ok==0{return None}let len=buf.iter().position(|&x|x==0).unwrap_or(0);use std::os::windows::ffi::OsStringExt;let mut p=std::path::PathBuf::from(std::ffi::OsString::from_wide(&buf[..len]));if save&&p.extension().is_none(){p.set_extension(if video{"mp4"}else{match ofn.filter_index{2=>"jpg",3=>"bmp",_=>"png"}});}Some(p)}
