#![allow(non_snake_case, dead_code)]
use std::ffi::c_void;
pub type H= isize; pub type W=usize; pub type L=isize; pub type R=isize;
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Point {pub x:i32,pub y:i32}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Rect {pub left:i32,pub top:i32,pub right:i32,pub bottom:i32}
#[repr(C)] pub struct Msg {pub hwnd:H,pub message:u32,pub w:W,pub l:L,pub time:u32,pub pt:Point,pub private:u32}
#[repr(C)] pub struct Paint {pub dc:H,pub erase:i32,pub rect:Rect,pub restore:i32,pub inc:i32,pub reserved:[u8;32]}
#[repr(C)] pub struct Class {pub size:u32,pub style:u32,pub proc:Option<unsafe extern "system" fn(H,u32,W,L)->R>,pub cls_extra:i32,pub wnd_extra:i32,pub instance:H,pub icon:H,pub cursor:H,pub background:H,pub menu:*const u16,pub name:*const u16,pub small_icon:H}
#[repr(C)] pub struct Create {pub param:*mut c_void,pub instance:H,pub menu:H,pub parent:H,pub cy:i32,pub cx:i32,pub y:i32,pub x:i32,pub style:i32,pub name:*const u16,pub class:*const u16,pub ex:u32}
#[repr(C)] pub struct MinMax {pub reserved:Point,pub max_size:Point,pub max_pos:Point,pub min_track:Point,pub max_track:Point}
#[repr(C)] #[derive(Default)] pub struct Time {pub year:u16,pub month:u16,pub weekday:u16,pub day:u16,pub hour:u16,pub minute:u16,pub second:u16,pub ms:u16}
#[repr(C)] pub struct CharFormat {pub size:u32,pub mask:u32,pub effects:u32,pub height:i32,pub offset:i32,pub color:u32,pub charset:u8,pub pitch:u8,pub face:[u16;32]}
#[repr(C)] pub struct ParaFormat {pub size:u32,pub mask:u32,pub numbering:u16,pub effects:u16,pub start:i32,pub right:i32,pub offset:i32,pub align:u16,pub count:i16,pub tabs:[i32;32]}
#[repr(C, packed(4))] pub struct Stream {pub cookie:usize,pub error:u32,pub callback:Option<unsafe extern "system" fn(usize,*mut u8,i32,*mut i32)->u32>}
#[repr(C)] pub struct Range {pub min:i32,pub max:i32}
#[repr(C)] pub struct OpenFile {pub size:u32,pub owner:H,pub instance:H,pub filter:*const u16,pub custom:*mut u16,pub max_custom:u32,pub filter_index:u32,pub file:*mut u16,pub max_file:u32,pub file_title:*mut u16,pub max_title:u32,pub initial_dir:*const u16,pub title:*const u16,pub flags:u32,pub file_offset:u16,pub ext_offset:u16,pub def_ext:*const u16,pub data:L,pub hook:H,pub template:*const u16,pub reserved:*mut c_void,pub reserved2:u32,pub flags_ex:u32}
#[link(name="user32")] extern "system" {
 pub fn RegisterClassExW(c:*const Class)->u16; pub fn CreateWindowExW(ex:u32,cl:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,inst:H,param:*mut c_void)->H;
 pub fn DefWindowProcW(h:H,m:u32,w:W,l:L)->R; pub fn DestroyWindow(h:H)->i32; pub fn ShowWindow(h:H,cmd:i32)->i32; pub fn IsWindowVisible(h:H)->i32; pub fn SetForegroundWindow(h:H)->i32; pub fn SetFocus(h:H)->H; pub fn GetFocus()->H; pub fn GetParent(h:H)->H;
 pub fn GetMessageW(m:*mut Msg,h:H,a:u32,b:u32)->i32; pub fn TranslateMessage(m:*const Msg)->i32; pub fn DispatchMessageW(m:*const Msg)->R; pub fn PostQuitMessage(code:i32); pub fn PostMessageW(h:H,m:u32,w:W,l:L)->i32; pub fn SendMessageW(h:H,m:u32,w:W,l:L)->R;
 pub fn GetClientRect(h:H,r:*mut Rect)->i32; pub fn GetWindowRect(h:H,r:*mut Rect)->i32; pub fn ScreenToClient(h:H,p:*mut Point)->i32; pub fn ClientToScreen(h:H,p:*mut Point)->i32; pub fn MoveWindow(h:H,x:i32,y:i32,w:i32,he:i32,repaint:i32)->i32; pub fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32; pub fn BeginPaint(h:H,p:*mut Paint)->H; pub fn EndPaint(h:H,p:*const Paint)->i32;
 pub fn FillRect(dc:H,r:*const Rect,brush:H)->i32; pub fn DrawTextW(dc:H,t:*const u16,n:i32,r:*mut Rect,flags:u32)->i32; pub fn LoadCursorW(inst:H,name:*const u16)->H; pub fn LoadIconW(inst:H,name:*const u16)->H; pub fn SetWindowTextW(h:H,t:*const u16)->i32; pub fn GetWindowTextLengthW(h:H)->i32; pub fn GetWindowTextW(h:H,t:*mut u16,n:i32)->i32; pub fn GetKeyState(key:i32)->i16;
 pub fn CreatePopupMenu()->H; pub fn AppendMenuW(menu:H,flags:u32,id:usize,t:*const u16)->i32; pub fn TrackPopupMenu(menu:H,flags:u32,x:i32,y:i32,res:i32,owner:H,r:*const Rect)->u32; pub fn DestroyMenu(menu:H)->i32; pub fn MessageBoxW(h:H,t:*const u16,caption:*const u16,flags:u32)->i32;
 pub fn SetTimer(h:H,id:usize,ms:u32,callback:H)->usize; pub fn KillTimer(h:H,id:usize)->i32; pub fn SetCapture(h:H)->H; pub fn ReleaseCapture()->i32; pub fn GetCapture()->H; pub fn GetSystemMetrics(i:i32)->i32; pub fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,he:i32,flags:u32)->i32; pub fn GetDpiForWindow(h:H)->u32; pub fn SetProcessDpiAwarenessContext(ctx:H)->i32; pub fn SetCursor(h:H)->H;
}
#[link(name="gdi32")] extern "system" {
 pub fn CreateSolidBrush(c:u32)->H; pub fn DeleteObject(h:H)->i32; pub fn SelectObject(dc:H,obj:H)->H; pub fn SetBkMode(dc:H,m:i32)->i32; pub fn SetTextColor(dc:H,c:u32)->u32; pub fn SetBkColor(dc:H,c:u32)->u32; pub fn CreateFontW(h:i32,w:i32,esc:i32,ori:i32,weight:i32,italic:u32,under:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->H;
 pub fn CreateCompatibleDC(dc:H)->H; pub fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H; pub fn DeleteDC(dc:H)->i32; pub fn BitBlt(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:u32)->i32; pub fn CreatePen(style:i32,width:i32,color:u32)->H; pub fn MoveToEx(dc:H,x:i32,y:i32,p:*mut Point)->i32; pub fn LineTo(dc:H,x:i32,y:i32)->i32;
 pub fn SaveDC(dc:H)->i32; pub fn RestoreDC(dc:H,s:i32)->i32; pub fn IntersectClipRect(dc:H,x:i32,y:i32,r:i32,b:i32)->i32;
}
#[link(name="kernel32")] extern "system" {pub fn GetModuleHandleW(n:*const u16)->H; pub fn LoadLibraryW(n:*const u16)->H; pub fn GetLocalTime(t:*mut Time); pub fn MoveFileExW(a:*const u16,b:*const u16,flags:u32)->i32; pub fn CreateMutexW(attr:*const c_void,owner:i32,name:*const u16)->H; pub fn GetLastError()->u32; pub fn CloseHandle(h:H)->i32;}
#[link(name="dwmapi")] extern "system" {pub fn DwmSetWindowAttribute(h:H,a:u32,v:*const c_void,size:u32)->i32;}
#[link(name="comdlg32")] extern "system" {pub fn GetOpenFileNameW(f:*mut OpenFile)->i32;}
pub const WM_ACTIVATE:u32=6; pub const WM_CREATE:u32=1; pub const WM_DESTROY:u32=2; pub const WM_MOVE:u32=3; pub const WM_SIZE:u32=5; pub const WM_SETFOCUS:u32=7; pub const WM_PAINT:u32=15; pub const WM_CLOSE:u32=16; pub const WM_ERASEBKGND:u32=20; pub const WM_GETMINMAXINFO:u32=36; pub const WM_NCCREATE:u32=129; pub const WM_NCCALCSIZE:u32=131; pub const WM_NCPAINT:u32=133; pub const WM_NCACTIVATE:u32=134; pub const WM_NCHITTEST:u32=132; pub const WM_NCDESTROY:u32=130; pub const WM_KEYDOWN:u32=256; pub const WM_COMMAND:u32=273; pub const WM_TIMER:u32=275; pub const WM_CTLCOLOREDIT:u32=307; pub const WM_LBUTTONDOWN:u32=513; pub const WM_LBUTTONDBLCLK:u32=515; pub const WM_LBUTTONUP:u32=514; pub const WM_MOUSEMOVE:u32=512; pub const WM_RBUTTONUP:u32=517; pub const WM_MOUSEWHEEL:u32=522; pub const WM_DPICHANGED:u32=0x02e0; pub const WM_CAPTURECHANGED:u32=0x0215;
pub const DWMWA_BORDER_COLOR:u32=34; pub const DWMWA_COLOR_NONE:u32=0xFFFFFFFE;
pub const SWP_FRAMECHANGED:u32=0x0020; pub const SWP_NOMOVE:u32=0x0002; pub const SWP_NOSIZE:u32=0x0001; pub const SWP_NOZORDER:u32=0x0004; pub const SWP_NOACTIVATE:u32=0x0010;
pub const WS_POPUP:u32=0x80000000; pub const WS_EX_APPWINDOW:u32=0x00040000; pub const WS_THICKFRAME:u32=0x40000; pub const WS_SYSMENU:u32=0x80000; pub const WS_MINIMIZEBOX:u32=0x20000; pub const WS_CHILD:u32=0x40000000; pub const WS_VISIBLE:u32=0x10000000; pub const WS_VSCROLL:u32=0x00200000; pub const WS_TABSTOP:u32=0x10000;
pub const DT_LEFT:u32=0; pub const DT_CENTER:u32=1; pub const DT_RIGHT:u32=2; pub const DT_VCENTER:u32=4; pub const DT_SINGLELINE:u32=32; pub const DT_WORDBREAK:u32=16; pub const DT_NOPREFIX:u32=0x800; pub const DT_END_ELLIPSIS:u32=0x8000;
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub fn rgb(c:u32)->u32 { ((c&255)<<16)|(c&0xff00)|((c>>16)&255) }
pub fn rect(x:i32,y:i32,w:i32,h:i32)->Rect{Rect{left:x,top:y,right:x+w,bottom:y+h}}
pub fn xy(l:L)->Point{Point{x:(l as u16 as i16) as i32,y:((l>>16) as u16 as i16) as i32}}
pub unsafe fn window_text(h:H)->String{let n=GetWindowTextLengthW(h).max(0) as usize; let mut b=vec![0u16;n+1];let n=GetWindowTextW(h,b.as_mut_ptr(),b.len() as i32).max(0) as usize;String::from_utf16_lossy(&b[..n])}
pub unsafe fn client(h:H)->Rect{let mut r=Rect::default();GetClientRect(h,&mut r);r}
pub unsafe fn fill(dc:H,r:Rect,c:u32){let b=CreateSolidBrush(rgb(c));FillRect(dc,&r,b);DeleteObject(b);}
pub unsafe fn text(dc:H,font:H,s:&str,mut r:Rect,c:u32,flags:u32){let old=SelectObject(dc,font);SetBkMode(dc,1);SetTextColor(dc,rgb(c));let t=wide(s);DrawTextW(dc,t.as_ptr(),(t.len()-1) as i32,&mut r,flags|DT_NOPREFIX);SelectObject(dc,old);}
pub unsafe fn line(dc:H,a:Point,b:Point,c:u32){let p=CreatePen(0,1,rgb(c));let old=SelectObject(dc,p);MoveToEx(dc,a.x,a.y,std::ptr::null_mut());LineTo(dc,b.x,b.y);SelectObject(dc,old);DeleteObject(p);}

#[link(name="comctl32")] extern "system" {
 pub fn SetWindowSubclass(h:H,proc:Option<unsafe extern "system" fn(H,u32,W,L,usize,usize)->R>,id:usize,data:usize)->i32;
 pub fn RemoveWindowSubclass(h:H,proc:Option<unsafe extern "system" fn(H,u32,W,L,usize,usize)->R>,id:usize)->i32;
 pub fn DefSubclassProc(h:H,m:u32,w:W,l:L)->R;
}
#[link(name="user32")] extern "system" {pub fn GetDC(h:H)->H;pub fn ReleaseDC(h:H,dc:H)->i32;pub fn MonitorFromRect(r:*const Rect,flags:u32)->H;pub fn GetMonitorInfoW(h:H,info:*mut MonitorInfo)->i32;}
#[repr(C)] pub struct MonitorInfo{pub size:u32,pub monitor:Rect,pub work:Rect,pub flags:u32}
#[link(name="ole32")] extern "system" {pub fn OleInitialize(p:*mut c_void)->i32;pub fn OleUninitialize();}

#[link(name="shell32")] extern "system" {
    pub fn SetCurrentProcessExplicitAppUserModelID(id:*const u16)->i32;
}

#[link(name="gdi32")] extern "system" {
    fn RoundRect(dc:H,left:i32,top:i32,right:i32,bottom:i32,width:i32,height:i32)->i32;
}
// All GDI resources are released immediately after painting.
pub unsafe fn rounded(dc:H,r:Rect,diameter:i32,color:u32,border:u32){
    let brush=CreateSolidBrush(rgb(color));
    let pen=CreatePen(0,1,rgb(border));
    if brush!=0 && pen!=0 {
        let old_brush=SelectObject(dc,brush);
        let old_pen=SelectObject(dc,pen);
        RoundRect(dc,r.left,r.top,r.right,r.bottom,diameter,diameter);
        SelectObject(dc,old_pen);
        SelectObject(dc,old_brush);
    } else { fill(dc,r,color); }
    if pen!=0 {DeleteObject(pen);}
    if brush!=0 {DeleteObject(brush);}
}

#[link(name="gdi32")] extern "system" {
    pub fn GetStockObject(index:i32)->H;
    pub fn Polyline(dc:H,points:*const Point,count:i32)->i32;
    pub fn PolyBezier(dc:H,points:*const Point,count:u32)->i32;
    pub fn Ellipse(dc:H,left:i32,top:i32,right:i32,bottom:i32)->i32;
}
