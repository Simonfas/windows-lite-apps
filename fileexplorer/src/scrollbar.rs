//! A dark scrollbar surface above the native non-client scrollbar. The
//! surface is hit-test transparent: the real scrollbar still owns mouse
//! capture, wheel, arrows, thumb tracking, accessibility and scroll range.
//! No WindowDC overpainting, timers, or synchronous redraws in scroll loops.
use crate::{theme,win::*};
use std::{cell::RefCell,mem::{size_of,zeroed},ptr::{null,null_mut}};
const SYNC:u32=0x8006;
const CLASS:&str="FileExplorerLite.ScrollSurface";
#[derive(Clone,Copy,PartialEq,Eq)] struct Visual{rect:[i32;4],vertical:bool,button:i32,top:i32,bottom:i32,state:[u32;6]}
struct Bar{window:H,visual:Option<Visual>}
struct Entry{list:H,v:Bar,h:Bar,corner:Bar,queued:bool}
thread_local!{static ENTRIES:RefCell<Vec<Entry>>=const{RefCell::new(Vec::new())};}
unsafe fn info(list:H,vertical:bool)->Option<Visual>{
 let mut s:ScrollBarInfo=zeroed();s.size=size_of::<ScrollBarInfo>() as u32;
 if GetScrollBarInfo(list,if vertical{-5}else{-6},&mut s)==0||s.state[0]&(0x8000|0x10000)!=0||s.rect.r<=s.rect.l||s.rect.b<=s.rect.t{return None}
 let mut r=s.rect;MapWindowPoints(0,GetParent(list),(&mut r as *mut Rect).cast::<Point>(),2);
 Some(Visual{rect:[r.l,r.t,r.r,r.b],vertical,button:s.line_button,top:s.thumb_top,bottom:s.thumb_bottom,state:s.state})
}
unsafe fn fill(dc:H,r:Rect,c:u32){if r.r<=r.l||r.b<=r.t{return}let b=CreateSolidBrush(c);if b!=0{FillRect(dc,&r,b);DeleteObject(b);}}
fn part(r:Rect,vertical:bool,start:i32,end:i32)->Rect{let len=if vertical{r.b}else{r.r};let a=start.clamp(0,len.max(0));let b=end.clamp(a,len.max(0));if vertical{Rect::new(0,a,r.r,b)}else{Rect::new(a,0,b,r.b)}}
unsafe fn arrow(dc:H,r:Rect,vertical:bool,forward:bool,color:u32){
 let x=(r.l+r.r)/2;let y=(r.t+r.b)/2;let d=((r.r-r.l).min(r.b-r.t)/4).clamp(1,5);
 let (a,b,c)=match(vertical,forward){(true,false)=>((x-d,y+d/2),(x,y-d/2-1),(x+d,y+d/2)),(true,true)=>((x-d,y-d/2),(x,y+d/2+1),(x+d,y-d/2)),(false,false)=>((x+d/2,y-d),(x-d/2-1,y),(x+d/2,y+d)),(false,true)=>((x-d/2,y-d),(x+d/2+1,y),(x-d/2,y+d))};
 let pen=CreatePen(0,1,color);if pen==0{return}let old=SelectObject(dc,pen);MoveToEx(dc,a.0,a.1,null_mut());LineTo(dc,b.0,b.1);LineTo(dc,c.0,c.1);SelectObject(dc,old);DeleteObject(pen);
}
unsafe extern "system" fn proc(h:H,m:u32,w:usize,l:isize)->isize{match m{
 0x84=>-1, // HTTRANSPARENT, underlying native list in the same GUI thread
 0x21=>3, // MA_NOACTIVATE
 0x14=>1,
 0xf=>{let mut p:Paint=zeroed();let dc=BeginPaint(h,&mut p);if dc!=0{
  let visual=ENTRIES.with(|e|e.try_borrow().ok().and_then(|e|e.iter().find_map(|e|if e.v.window==h{e.v.visual}else if e.h.window==h{e.h.visual}else if e.corner.window==h{e.corner.visual}else{None})));
  let mut r=Rect::default();GetClientRect(h,&mut r);fill(dc,r,rgb(31,31,31));
  if let Some(s)=visual{let len=if s.vertical{r.b}else{r.r};let button=s.button.clamp(0,len.max(0)/2);
   for (index,a,b,forward) in [(1,0,button,false),(5,len-button,len,true)]{let rect=part(r,s.vertical,a,b);if s.state[index]&8!=0{fill(dc,rect,rgb(57,57,57));}arrow(dc,rect,s.vertical,forward,if s.state[index]&1!=0{rgb(87,87,87)}else{rgb(170,170,170)});}
   if s.state[3]&(1|0x8000|0x10000)==0{let mut thumb=part(r,s.vertical,s.top.clamp(button,len-button),s.bottom.clamp(button,len-button));let inset=if s.vertical{(r.r/5).max(1)}else{(r.b/5).max(1)};if s.vertical{thumb.l+=inset;thumb.r-=inset;}else{thumb.t+=inset;thumb.b-=inset;}fill(dc,thumb,if s.state[3]&8!=0{rgb(150,150,150)}else{rgb(108,108,108)});}
  }
 }EndPaint(h,&p);0},_=>DefWindowProcW(h,m,w,l)}}
pub unsafe fn register()->bool{let name=wide(CLASS);let wc=WClass{size:size_of::<WClass>()as u32,style:0,proc:Some(proc),cls_extra:0,wnd_extra:0,instance:GetModuleHandleW(null()),icon:0,cursor:LoadCursorW(0,32512usize as *const u16),background:0,menu:null(),class:name.as_ptr(),small:0};RegisterClassExW(&wc)!=0}
unsafe fn create(list:H)->H{CreateWindowExW(0x08000000,wide(CLASS).as_ptr(),wide("").as_ptr(),0x40000000|0x04000000,0,0,1,1,GetParent(list),0,GetModuleHandleW(null()),null_mut())}
pub unsafe fn attach(list:H){
 let present=ENTRIES.with(|e|e.borrow().iter().any(|e|e.list==list));if !present{
  let v=create(list);let h=create(list);let corner=create(list);if v==0||h==0||corner==0{for x in [v,h,corner]{if x!=0{DestroyWindow(x);}}return}
  // Clip siblings so native non-client painting cannot cover the overlay.
  let style=GetWindowLongPtrW(list,-16);if style&0x04000000==0{SetWindowLongPtrW(list,-16,style|0x04000000);}
  ENTRIES.with(|e|e.borrow_mut().push(Entry{list,v:Bar{window:v,visual:None},h:Bar{window:h,visual:None},corner:Bar{window:corner,visual:None},queued:false}));
 }sync(list);
}
pub unsafe fn detach(list:H){let old=ENTRIES.with(|e|{let mut e=e.borrow_mut();e.iter().position(|v|v.list==list).map(|i|e.remove(i))});if let Some(e)=old{for h in [e.v.window,e.h.window,e.corner.window]{if IsWindow(h)!=0{DestroyWindow(h);}}}}
pub unsafe fn queue(list:H){let post=ENTRIES.with(|e|{let mut e=e.borrow_mut();if let Some(e)=e.iter_mut().find(|e|e.list==list){if !e.queued{e.queued=true;return true}}false});if post&&PostMessageW(list,SYNC,0,0)==0{ENTRIES.with(|e|{if let Some(e)=e.borrow_mut().iter_mut().find(|e|e.list==list){e.queued=false;}});}}
pub fn is_sync(m:u32)->bool{m==SYNC}
pub unsafe fn sync(list:H){
 let style=GetWindowLongPtrW(list,-16) as u32;
 let v=if theme::dark()&&style&0x10000000!=0&&style&0x00200000!=0{info(list,true)}else{None};let h=if theme::dark()&&style&0x10000000!=0&&style&0x00100000!=0{info(list,false)}else{None};
 let corner=match(v,h){(Some(v),Some(h))=>Some(Visual{rect:[v.rect[0],h.rect[1],v.rect[2],h.rect[3]],vertical:true,button:0,top:0,bottom:0,state:[0x8000;6]}),_=>None};
 // Release the RefCell borrow before changing HWND geometry (which can
 // synchronously invoke WM_PAINT or other subclass callbacks).
 let changes=ENTRIES.with(|e|{let mut e=e.borrow_mut();let e=e.iter_mut().find(|e|e.list==list)?;e.queued=false;let mut result=Vec::new();for (b,vis) in [(&mut e.v,v),(&mut e.h,h),(&mut e.corner,corner)]{let old=b.visual;let changed=old!=vis;let geometry=old.map(|v|v.rect)!=vis.map(|v|v.rect);b.visual=vis;result.push((b.window,vis,changed,geometry));}Some(result)});
 if let Some(changes)=changes{for (window,vis,changed,geometry) in changes{if IsWindow(window)==0{continue}if let Some(v)=vis{let [x,y,r,b]=v.rect;if geometry||GetWindowLongPtrW(window,-16)&0x10000000==0{SetWindowPos(window,0,x,y,r-x,b-y,0x0010|0x0040);}if changed{InvalidateRect(window,null(),0);}}else if GetWindowLongPtrW(window,-16)&0x10000000!=0{ShowWindow(window,0);}}}
}
pub fn repaint_after(m:u32)->bool{matches!(m,0x85|0x5|0x47|0x7d|0x31a|0x115|0x114|0x20a|0x20e|0xa1|0xa2|0x215|0x100|0x101|0x1013|0x1014|0x102b|0x1008|0x1009|0x102f|0x18|0x1030|0x108e)}
#[test]fn parts_clip(){let v=part(Rect::new(0,0,16,200),true,-5,300);assert_eq!((v.l,v.t,v.r,v.b),(0,0,16,200));let h=part(Rect::new(0,0,200,16),false,80,40);assert_eq!(h.l,h.r);}
