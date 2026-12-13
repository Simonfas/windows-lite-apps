//! Custom client-area title bar, with native system move/resize and commands.
use crate::win::*;
use std::{mem::{size_of,zeroed},ptr::null_mut};
pub const HEIGHT:i32=36;
pub const BUTTON:i32=46;
pub const RESERVED:i32=BUTTON*3;
pub fn point(l:isize)->Point{Point{x:(l as u16 as i16)as i32,y:((l>>16)as u16 as i16)as i32}}
pub fn scale(n:i32,dpi:u32)->i32{(n*dpi as i32+48)/96}
pub unsafe fn calc(h:H,l:isize,w:usize)->isize{
 if l==0{return 0}
 let r=&mut *(l as *mut Rect);
 if IsZoomed(h)!=0{let monitor=MonitorFromRect(r,2);let mut m:MonitorInfo=zeroed();m.size=size_of::<MonitorInfo>()as u32;if GetMonitorInfoW(monitor,&mut m)!=0{*r=m.work;}}
 if w!=0{0x300}else{0}
}
pub unsafe fn hit(h:H,l:isize,dpi:u32,drag_from:i32)->isize{
 let mut pt=point(l);ScreenToClient(h,&mut pt);let mut r=Rect::default();GetClientRect(h,&mut r);
 if IsZoomed(h)==0{
 let x=(GetSystemMetricsForDpi(32,dpi)+GetSystemMetricsForDpi(92,dpi)).max(scale(5,dpi));
 let y=(GetSystemMetricsForDpi(33,dpi)+GetSystemMetricsForDpi(92,dpi)).max(scale(5,dpi));
 let left=pt.x<x;let right=pt.x>=r.r-x;let top=pt.y<y;let bottom=pt.y>=r.b-y;
 if top&&left{return 13}if top&&right{return 14}if bottom&&left{return 16}if bottom&&right{return 17}if left{return 10}if right{return 11}if top{return 12}if bottom{return 15}
 }
 if pt.y>=0&&pt.y<scale(HEIGHT,dpi)&&pt.x>=drag_from&&pt.x<r.r-scale(RESERVED,dpi){return 2} // HTCAPTION
 1 // HTCLIENT, including our three custom buttons
}
pub unsafe fn glyph(dc:H,r:Rect,index:i32,maximized:bool,color:u32,dpi:u32){
 let cx=(r.l+r.r)/2;let cy=(r.t+r.b)/2;let s=scale(5,dpi).max(4);let off=scale(3,dpi);
 let pen=CreatePen(0,scale(1,dpi).max(1),color);let old=SelectObject(dc,pen);
 let line=|x:i32,y:i32,xx:i32,yy:i32|{MoveToEx(dc,x,y,null_mut());LineTo(dc,xx,yy);};
 let square=|x:i32,y:i32|{line(x,y,x+2*s,y);line(x+2*s,y,x+2*s,y+2*s);line(x+2*s,y+2*s,x,y+2*s);line(x,y+2*s,x,y);};
 match index{0=>line(cx-s,cy,cx+s+1,cy),1=>{if maximized{line(cx-s+off,cy-s-off,cx+s+off,cy-s-off);line(cx+s+off,cy-s-off,cx+s+off,cy+s-off);line(cx+s,cy+s-off,cx+s+off,cy+s-off);line(cx-s+off,cy-s-off,cx-s+off,cy-s);}square(cx-s,cy-s);},_=>{line(cx-s,cy-s,cx+s+1,cy+s+1);line(cx+s,cy-s,cx-s-1,cy+s+1);}}
 SelectObject(dc,old);DeleteObject(pen);
}
