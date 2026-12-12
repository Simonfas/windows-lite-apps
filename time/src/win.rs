#![allow(non_snake_case, non_camel_case_types, dead_code)]
use std::ffi::c_void;
pub type H = *mut c_void; pub type L = isize; pub type W = usize;
pub const NULL:H=std::ptr::null_mut();
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Point {pub x:i32,pub y:i32}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Rect {pub left:i32,pub top:i32,pub right:i32,pub bottom:i32}
impl Rect {pub fn new(x:i32,y:i32,w:i32,h:i32)->Self{Self{left:x,top:y,right:x+w,bottom:y+h}} pub fn w(self)->i32{self.right-self.left} pub fn h(self)->i32{self.bottom-self.top} pub fn contains(self,x:i32,y:i32)->bool{x>=self.left&&x<self.right&&y>=self.top&&y<self.bottom}}
#[repr(C)] pub struct WndClass {pub style:u32,pub proc:Option<unsafe extern "system" fn(H,u32,W,L)->L>,pub cls:i32,pub wnd:i32,pub instance:H,pub icon:H,pub cursor:H,pub background:H,pub menu:*const u16,pub name:*const u16}
#[repr(C)] pub struct Msg {pub hwnd:H,pub message:u32,pub w:W,pub l:L,pub time:u32,pub pt:Point,pub private:u32}
#[repr(C)] pub struct Paint {pub dc:H,pub erase:i32,pub rect:Rect,pub restore:i32,pub inc:i32,pub reserved:[u8;32]}
#[repr(C)] pub struct MinMax {pub reserved:Point,pub max_size:Point,pub max_pos:Point,pub min_track:Point,pub max_track:Point}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct SystemTime {pub year:u16,pub month:u16,pub weekday:u16,pub day:u16,pub hour:u16,pub minute:u16,pub second:u16,pub millis:u16}
#[repr(C)] #[derive(Clone,Copy)] pub struct Zone {pub bias:i32,pub standard_name:[u16;32],pub standard_date:SystemTime,pub standard_bias:i32,pub daylight_name:[u16;32],pub daylight_date:SystemTime,pub daylight_bias:i32,pub key:[u16;128],pub disabled:u8}
#[repr(C)] #[derive(Default)] pub struct FileTime {pub low:u32,pub high:u32}
#[repr(C)] pub struct Notify {pub size:u32,pub hwnd:H,pub id:u32,pub flags:u32,pub callback:u32,pub icon:H,pub tip:[u16;128],pub state:u32,pub state_mask:u32,pub info:[u16;256],pub version:u32,pub title:[u16;64],pub info_flags:u32,pub guid:[u8;16],pub balloon_icon:H}
#[link(name="user32")] extern "system" {
 pub fn RegisterClassW(c:*const WndClass)->u16; pub fn CreateWindowExW(ex:u32,class:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,param:H)->H;
 pub fn DefWindowProcW(h:H,m:u32,w:W,l:L)->L; pub fn ShowWindow(h:H,cmd:i32)->i32; pub fn UpdateWindow(h:H)->i32; pub fn DestroyWindow(h:H)->i32; pub fn GetMessageW(m:*mut Msg,h:H,a:u32,b:u32)->i32; pub fn TranslateMessage(m:*const Msg)->i32; pub fn DispatchMessageW(m:*const Msg)->L; pub fn PostQuitMessage(n:i32); pub fn PostMessageW(h:H,m:u32,w:W,l:L)->i32;
 pub fn BeginPaint(h:H,p:*mut Paint)->H; pub fn EndPaint(h:H,p:*const Paint)->i32; pub fn GetClientRect(h:H,r:*mut Rect)->i32; pub fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32; pub fn SetTimer(h:H,id:W,ms:u32,cb:H)->W; pub fn KillTimer(h:H,id:W)->i32;
 pub fn LoadCursorW(i:H,n:*const u16)->H; pub fn LoadIconW(i:H,n:*const u16)->H; pub fn LoadImageW(i:H,n:*const u16,kind:u32,w:i32,h:i32,flags:u32)->H; pub fn GetSystemMetrics(i:i32)->i32; pub fn DestroyIcon(h:H)->i32; pub fn SendMessageW(h:H,m:u32,w:W,l:L)->L; pub fn FillRect(dc:H,r:*const Rect,brush:H)->i32; pub fn DrawTextW(dc:H,s:*const u16,n:i32,r:*mut Rect,flags:u32)->i32; pub fn MessageBeep(kind:u32)->i32; pub fn MessageBoxW(h:H,s:*const u16,title:*const u16,flags:u32)->i32; pub fn SetForegroundWindow(h:H)->i32; pub fn IsIconic(h:H)->i32; pub fn IsWindowVisible(h:H)->i32; pub fn GetDpiForWindow(h:H)->u32; pub fn SetProcessDpiAwarenessContext(v:H)->i32; pub fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,height:i32,flags:u32)->i32; pub fn SetWindowTextW(h:H,s:*const u16)->i32; pub fn SetFocus(h:H)->H; pub fn GetKeyState(k:i32)->i16;
 pub fn CreatePopupMenu()->H; pub fn AppendMenuW(menu:H,flags:u32,id:W,s:*const u16)->i32; pub fn TrackPopupMenu(menu:H,flags:u32,x:i32,y:i32,res:i32,h:H,r:*const Rect)->u32; pub fn DestroyMenu(menu:H)->i32; pub fn GetCursorPos(p:*mut Point)->i32;
}
#[link(name="gdi32")] extern "system" {
 pub fn CreateCompatibleDC(dc:H)->H; pub fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H; pub fn SelectObject(dc:H,obj:H)->H; pub fn DeleteObject(o:H)->i32; pub fn DeleteDC(dc:H)->i32; pub fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,op:u32)->i32; pub fn CreateSolidBrush(c:u32)->H; pub fn CreatePen(style:i32,width:i32,c:u32)->H; pub fn GetStockObject(i:i32)->H; pub fn SetBkMode(dc:H,m:i32)->i32; pub fn SetTextColor(dc:H,c:u32)->u32; pub fn CreateFontW(h:i32,w:i32,e:i32,o:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->H; pub fn RoundRect(dc:H,x:i32,y:i32,r:i32,b:i32,ew:i32,eh:i32)->i32; pub fn Ellipse(dc:H,x:i32,y:i32,r:i32,b:i32)->i32; pub fn Arc(dc:H,x:i32,y:i32,r:i32,b:i32,sx:i32,sy:i32,ex:i32,ey:i32)->i32; pub fn SetArcDirection(dc:H,d:i32)->i32; pub fn Polygon(dc:H,p:*const Point,n:i32)->i32; pub fn Polyline(dc:H,p:*const Point,n:i32)->i32;
}
#[link(name="kernel32")] extern "system" { pub fn GetModuleHandleW(s:*const u16)->H; pub fn GetLocalTime(t:*mut SystemTime); pub fn GetSystemTime(t:*mut SystemTime); pub fn SystemTimeToFileTime(t:*const SystemTime,f:*mut FileTime)->i32; pub fn SystemTimeToTzSpecificLocalTimeEx(z:*const Zone,u:*const SystemTime,l:*mut SystemTime)->i32; pub fn CreateMutexW(a:H,owner:i32,name:*const u16)->H; pub fn GetLastError()->u32; pub fn CloseHandle(h:H)->i32; }
// Time-zone enumeration is exported by Advapi32, not Kernel32.
#[link(name="advapi32")] extern "system" { pub fn EnumDynamicTimeZoneInformation(i:u32,z:*mut Zone)->u32; }
#[link(name="shell32")] extern "system" {pub fn Shell_NotifyIconW(m:u32,n:*mut Notify)->i32;}
#[link(name="dwmapi")] extern "system" {pub fn DwmSetWindowAttribute(h:H,a:u32,v:*const i32,n:u32)->i32;}
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub fn from_wide(s:&[u16])->String{String::from_utf16_lossy(&s[..s.iter().position(|&x|x==0).unwrap_or(s.len())])}
pub fn copy_wide(dst:&mut[u16],s:&str){let n=dst.len().saturating_sub(1);for (a,b) in dst.iter_mut().take(n).zip(s.encode_utf16()){*a=b;}}
pub const fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|((g as u32)<<8)|((b as u32)<<16)}
pub fn local()->SystemTime{let mut t=SystemTime::default();unsafe{GetLocalTime(&mut t)};t}
pub fn utc()->SystemTime{let mut t=SystemTime::default();unsafe{GetSystemTime(&mut t)};t}
pub fn serial(t:SystemTime)->u64{let mut f=FileTime::default();unsafe{SystemTimeToFileTime(&t,&mut f)};((f.high as u64)<<32|f.low as u64)/10_000_000}
pub fn day(t:SystemTime)->u64{serial(t)/86400}
pub fn invalidate(h:H){unsafe{InvalidateRect(h,std::ptr::null(),0);}}
#[link(name="gdi32")] extern "system" {pub fn SaveDC(dc:H)->i32;pub fn RestoreDC(dc:H,n:i32)->i32;pub fn IntersectClipRect(dc:H,l:i32,t:i32,r:i32,b:i32)->i32;}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_timezone_enumeration_and_dst() {
        let mut index = 0;
        let zone = loop {
            let mut zone: Zone = unsafe { std::mem::zeroed() };
            let status = unsafe { EnumDynamicTimeZoneInformation(index, &mut zone) };
            assert_eq!(status, 0, "Could not find Romance Standard Time (status {status})");
            if from_wide(&zone.key) == "Romance Standard Time" { break zone; }
            index += 1;
            assert!(index < 512, "Time-zone database enumeration exceeded expected size");
        };
        for (month, expected_hour) in [(1, 13), (7, 14)] {
            let utc = SystemTime { year: 2026, month, day: 15, hour: 12, ..SystemTime::default() };
            let mut local = SystemTime::default();
            let ok = unsafe { SystemTimeToTzSpecificLocalTimeEx(&zone, &utc, &mut local) };
            assert_ne!(ok, 0, "Time-zone conversion failed");
            assert_eq!(local.hour, expected_hour);
        }
    }
}
