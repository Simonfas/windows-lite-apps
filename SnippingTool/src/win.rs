#![allow(non_snake_case, dead_code)]
use std::ffi::c_void;
pub type H = *mut c_void;
pub type W = *const u16;
pub type PW = *mut u16;
pub type Hr = i32;
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Point {pub x:i32,pub y:i32}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Rect {pub left:i32,pub top:i32,pub right:i32,pub bottom:i32}
impl Rect {pub fn new(x:i32,y:i32,w:i32,h:i32)->Self{Self{left:x,top:y,right:x+w,bottom:y+h}} pub fn w(self)->i32{self.right-self.left} pub fn h(self)->i32{self.bottom-self.top} pub fn has(self,x:i32,y:i32)->bool{x>=self.left&&x<self.right&&y>=self.top&&y<self.bottom} pub fn covers(self,r:Self)->bool{r.w()>0&&r.h()>0&&self.left<=r.left&&self.top<=r.top&&self.right>=r.right&&self.bottom>=r.bottom} pub fn intersection(self,r:Self)->Self{Self{left:self.left.max(r.left),top:self.top.max(r.top),right:self.right.min(r.right),bottom:self.bottom.min(r.bottom)}}}
#[repr(C)] pub struct Guid(pub u32,pub u16,pub u16,pub [u8;8]);
#[repr(C)] pub struct WndClass {pub style:u32,pub proc:unsafe extern "system" fn(H,u32,usize,isize)->isize,pub cls_extra:i32,pub wnd_extra:i32,pub instance:H,pub icon:H,pub cursor:H,pub bg:H,pub menu:W,pub name:W}
#[repr(C)] pub struct Msg {pub hwnd:H,pub message:u32,pub w:usize,pub l:isize,pub time:u32,pub pt:Point,pub private:u32}
#[repr(C)] pub struct Paint {pub dc:H,pub erase:i32,pub rect:Rect,pub restore:i32,pub update:i32,pub reserved:[u8;32]}
#[repr(C)] pub struct BitmapInfo {pub size:u32,pub width:i32,pub height:i32,pub planes:u16,pub bits:u16,pub compression:u32,pub image_size:u32,pub xp:i32,pub yp:i32,pub used:u32,pub important:u32,pub color:u32}
#[repr(C)] pub struct Ofn {pub size:u32,pub owner:H,pub instance:H,pub filter:W,pub custom:PW,pub max_custom:u32,pub filter_index:u32,pub file:PW,pub max_file:u32,pub file_title:PW,pub max_title:u32,pub initial:W,pub title:W,pub flags:u32,pub offset:u16,pub ext:u16,pub def_ext:W,pub data:isize,pub hook:H,pub template:W,pub reserved:H,pub reserved2:u32,pub flags_ex:u32}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Placement {pub length:u32,pub flags:u32,pub show:u32,pub min:Point,pub max:Point,pub normal:Rect}
#[repr(C)] pub struct Monitor {pub size:u32,pub monitor:Rect,pub work:Rect,pub flags:u32}
#[repr(C)] pub struct Track {pub size:u32,pub flags:u32,pub hwnd:H,pub hover:u32}
#[repr(C)] pub struct MinMax {pub reserved:Point,pub max_size:Point,pub max_pos:Point,pub min_track:Point,pub max_track:Point}
#[link(name="kernel32")] extern "system" {pub fn GetModuleHandleW(s:W)->H; pub fn GetDriveTypeW(s:W)->u32;}
#[link(name="user32")] extern "system" {
pub fn RegisterClassW(c:*const WndClass)->u16; pub fn CreateWindowExW(e:u32,c:W,t:W,s:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,inst:H,param:H)->H; pub fn DefWindowProcW(h:H,m:u32,w:usize,l:isize)->isize; pub fn ShowWindow(h:H,s:i32)->i32; pub fn UpdateWindow(h:H)->i32; pub fn GetMessageW(m:*mut Msg,h:H,a:u32,b:u32)->i32; pub fn TranslateMessage(m:*const Msg)->i32; pub fn DispatchMessageW(m:*const Msg)->isize; pub fn PostQuitMessage(n:i32); pub fn LoadCursorW(h:H,n:W)->H; pub fn LoadIconW(h:H,n:W)->H; pub fn LoadImageW(h:H,n:W,kind:u32,w:i32,height:i32,flags:u32)->H; pub fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,w:i32,h:i32,step:u32,brush:H,flags:u32)->i32; pub fn SendMessageW(h:H,m:u32,w:usize,l:isize)->isize; pub fn BeginPaint(h:H,p:*mut Paint)->H; pub fn EndPaint(h:H,p:*const Paint)->i32; pub fn GetClientRect(h:H,r:*mut Rect)->i32; pub fn FillRect(d:H,r:*const Rect,b:H)->i32; pub fn DrawTextW(d:H,s:W,n:i32,r:*mut Rect,f:u32)->i32; pub fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32; pub fn SetWindowTextW(h:H,s:W)->i32; pub fn SetCapture(h:H)->H; pub fn ReleaseCapture()->i32; pub fn GetKeyState(k:i32)->i16; pub fn ScreenToClient(h:H,p:*mut Point)->i32; pub fn ClientToScreen(h:H,p:*mut Point)->i32; pub fn SetProcessDPIAware()->i32; pub fn GetDpiForWindow(h:H)->u32; pub fn MonitorFromWindow(h:H,f:u32)->H; pub fn GetMonitorInfoW(h:H,m:*mut Monitor)->i32; pub fn SetWindowLongW(h:H,n:i32,v:i32)->i32; pub fn SetWindowPos(h:H,a:H,x:i32,y:i32,w:i32,b:i32,f:u32)->i32; pub fn DestroyWindow(h:H)->i32; pub fn IsZoomed(h:H)->i32; pub fn GetWindowPlacement(h:H,p:*mut Placement)->i32; pub fn SetWindowPlacement(h:H,p:*const Placement)->i32; pub fn TrackMouseEvent(t:*mut Track)->i32; pub fn CreatePopupMenu()->H; pub fn AppendMenuW(m:H,f:u32,id:usize,s:W)->i32; pub fn DestroyMenu(m:H)->i32; pub fn TrackPopupMenu(m:H,f:u32,x:i32,y:i32,r:i32,h:H,p:*const Rect)->u32;
}
#[link(name="gdi32")] extern "system" {
pub fn CreateSolidBrush(c:u32)->H;pub fn DeleteObject(h:H)->i32;pub fn SelectObject(d:H,o:H)->H;pub fn CreateCompatibleDC(d:H)->H;pub fn DeleteDC(d:H)->i32;pub fn CreateDIBSection(d:H,b:*const BitmapInfo,u:u32,p:*mut H,s:H,o:u32)->H;pub fn SetStretchBltMode(d:H,m:i32)->i32;pub fn StretchBlt(d:H,x:i32,y:i32,w:i32,h:i32,s:H,sx:i32,sy:i32,sw:i32,sh:i32,r:u32)->i32;pub fn SetTextColor(d:H,c:u32)->u32;pub fn SetBkMode(d:H,m:i32)->i32;pub fn GetStockObject(i:i32)->H;pub fn SaveDC(d:H)->i32;pub fn RestoreDC(d:H,i:i32)->i32;pub fn IntersectClipRect(d:H,l:i32,t:i32,r:i32,b:i32)->i32;pub fn CreateFontW(h:i32,w:i32,e:i32,o:i32,weight:i32,i:u32,u:u32,s:u32,c:u32,op:u32,cp:u32,q:u32,p:u32,n:W)->H;pub fn SetBrushOrgEx(d:H,x:i32,y:i32,p:*mut Point)->i32;pub fn MoveToEx(d:H,x:i32,y:i32,p:*mut Point)->i32;pub fn LineTo(d:H,x:i32,y:i32)->i32;pub fn CreatePen(s:i32,w:i32,c:u32)->H;pub fn Ellipse(d:H,l:i32,t:i32,r:i32,b:i32)->i32;pub fn RoundRect(d:H,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->i32;pub fn Arc(d:H,l:i32,t:i32,r:i32,b:i32,x:i32,y:i32,ex:i32,ey:i32)->i32;pub fn Polyline(d:H,p:*const Point,n:i32)->i32;pub fn RectVisible(d:H,r:*const Rect)->i32;
}
#[link(name="comdlg32")] extern "system" {pub fn GetOpenFileNameW(o:*mut Ofn)->i32;}
#[link(name="shell32")] extern "system" {pub fn DragAcceptFiles(h:H,b:i32);pub fn DragQueryFileW(h:H,i:u32,p:PW,n:u32)->u32;pub fn DragFinish(h:H);pub fn SHCreateItemFromParsingName(p:W,b:H,i:*const Guid,o:*mut H)->Hr;}
#[link(name="ole32")] extern "system" {pub fn CoInitializeEx(p:H,f:u32)->Hr;pub fn CoUninitialize();pub fn CoCreateInstance(c:*const Guid,o:H,f:u32,i:*const Guid,p:*mut H)->Hr;}
pub const fn rgb(r:u32,g:u32,b:u32)->u32{r|(g<<8)|(b<<16)}
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub unsafe fn slot(p:H,n:usize)->*const c_void{*(*(p as *const *const *const c_void)).add(n)}
macro_rules! method {($p:expr,$n:expr,$t:ty)=>{std::mem::transmute::<*const std::ffi::c_void,$t>($crate::win::slot($p,$n))};}
pub(crate) use method;
pub struct Com(pub H);
impl Drop for Com{fn drop(&mut self){unsafe{if !self.0.is_null(){method!(self.0,2,unsafe extern "system" fn(H)->u32)(self.0);}}}}

#[link(name="user32")] extern "system" {pub fn PostMessageW(h:H,m:u32,w:usize,l:isize)->i32;pub fn SystemParametersInfoW(action:u32,param:u32,data:H,flags:u32)->i32;}
#[link(name="runtimeobject")] extern "system" {pub fn RoInitialize(t:u32)->Hr;pub fn RoUninitialize();}

#[link(name="gdi32")] extern "system" {
    pub fn CreateCompatibleBitmap(dc:H,width:i32,height:i32)->H;
    pub fn SetViewportOrgEx(dc:H,x:i32,y:i32,old:*mut Point)->i32;
    pub fn BitBlt(dc:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32;
}
#[link(name="user32")] extern "system" {
 pub fn SetTimer(h:H,id:usize,ms:u32,callback:H)->usize;
 pub fn KillTimer(h:H,id:usize)->i32;
 pub fn GetCursorPos(p:*mut Point)->i32;
 pub fn SetFocus(h:H)->H;
 pub fn GetFocus()->H;
 pub fn GetWindowTextLengthW(h:H)->i32;
 pub fn GetWindowTextW(h:H,s:PW,n:i32)->i32;
}
#[link(name="gdi32")] extern "system" {
 pub fn SetBkColor(d:H,c:u32)->u32;
 pub fn SetDCBrushColor(d:H,c:u32)->u32;
}
#[link(name="comdlg32")] extern "system" {pub fn GetSaveFileNameW(o:*mut Ofn)->i32;}
#[link(name="kernel32")] extern "system" {pub fn MoveFileExW(from:W,to:W,flags:u32)->i32;}

#[link(name="user32")] extern "system" {pub fn GetDC(h:H)->H;pub fn ReleaseDC(h:H,d:H)->i32;}
#[link(name="user32")] extern "system" {
 pub fn SetProcessDpiAwarenessContext(v:H)->i32;
 pub fn GetSystemMetrics(n:i32)->i32;
 pub fn GetWindowRect(h:H,r:*mut Rect)->i32;
 pub fn IsWindowVisible(h:H)->i32;
 pub fn IsIconic(h:H)->i32;
 pub fn EnumWindows(f:unsafe extern "system" fn(H,isize)->i32,l:isize)->i32;
 pub fn SetForegroundWindow(h:H)->i32;
 pub fn RegisterHotKey(h:H,id:i32,modifiers:u32,key:u32)->i32;
 pub fn UnregisterHotKey(h:H,id:i32)->i32;
 pub fn GetForegroundWindow()->H;
 pub fn OpenClipboard(h:H)->i32; pub fn CloseClipboard()->i32; pub fn EmptyClipboard()->i32; pub fn SetClipboardData(f:u32,h:H)->H;
 pub fn MessageBoxW(h:H,t:W,c:W,flags:u32)->i32;
 pub fn SetCursor(h:H)->H;
 pub fn SetWindowDisplayAffinity(h:H,v:u32)->i32;
 pub fn GetAsyncKeyState(v:i32)->i16;
 pub fn MonitorFromPoint(p:Point,f:u32)->H;
 pub fn SetLayeredWindowAttributes(h:H,key:u32,a:u8,f:u32)->i32;
 pub fn GetWindowLongW(h:H,n:i32)->i32;
}
#[link(name="kernel32")] extern "system" {
 pub fn GlobalAlloc(f:u32,n:usize)->H; pub fn GlobalLock(h:H)->H; pub fn GlobalUnlock(h:H)->i32; pub fn GlobalFree(h:H)->H;
}
#[link(name="dwmapi")] extern "system" {
 pub fn DwmSetWindowAttribute(h:H,a:u32,p:*const std::ffi::c_void,n:u32)->Hr;
 pub fn DwmGetWindowAttribute(h:H,a:u32,p:*mut std::ffi::c_void,n:u32)->Hr;
 pub fn DwmFlush()->Hr;
}
#[link(name="gdi32")] extern "system" {
 pub fn GdiFlush()->i32;
 pub fn CreatePolygonRgn(p:*const Point,n:i32,mode:i32)->H;
 pub fn SelectClipRgn(d:H,r:H)->i32;
 pub fn SetPixelV(d:H,x:i32,y:i32,c:u32)->i32;
}
#[repr(C)] #[derive(Clone,Copy)] pub struct Blend{pub op:u8,pub flags:u8,pub alpha:u8,pub format:u8}
#[link(name="msimg32")] extern "system" {pub fn AlphaBlend(d:H,x:i32,y:i32,w:i32,h:i32,s:H,sx:i32,sy:i32,sw:i32,sh:i32,b:Blend)->i32;}
#[link(name="shell32")] extern "system" {pub fn ShellExecuteW(h:H,op:W,file:W,args:W,dir:W,show:i32)->H;}
#[link(name="user32")] extern "system" {pub fn FrameRect(d:H,r:*const Rect,b:H)->i32;}
