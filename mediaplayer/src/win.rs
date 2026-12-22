#![allow(non_snake_case, dead_code)]
use std::ffi::c_void;
pub type H = *mut c_void;
pub type W = usize;
pub type L = isize;
pub const NULL: H = std::ptr::null_mut();
#[repr(C)] #[derive(Clone, Copy, Default, PartialEq, Eq)] pub struct Rect { pub left:i32,pub top:i32,pub right:i32,pub bottom:i32 }
impl Rect { pub fn new(left:i32,top:i32,right:i32,bottom:i32)->Self{Self{left,top,right,bottom}} pub fn contains(self,x:i32,y:i32)->bool{x>=self.left&&x<self.right&&y>=self.top&&y<self.bottom} pub fn w(self)->i32{self.right-self.left} pub fn h(self)->i32{self.bottom-self.top} }
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Point{pub x:i32,pub y:i32}
#[repr(C)] pub struct Msg {pub hwnd:H,pub message:u32,pub w:W,pub l:L,pub time:u32,pub pt:Point,pub private:u32}
#[repr(C)] pub struct Paint{pub dc:H,pub erase:i32,pub rect:Rect,pub restore:i32,pub inc:i32,pub reserved:[u8;32]}
#[repr(C)] pub struct Class{pub size:u32,pub style:u32,pub proc:Option<unsafe extern "system" fn(H,u32,W,L)->L>,pub cls_extra:i32,pub wnd_extra:i32,pub instance:H,pub icon:H,pub cursor:H,pub background:H,pub menu:*const u16,pub name:*const u16,pub small:H}
#[repr(C)] pub struct OpenFile {pub size:u32,pub owner:H,pub instance:H,pub filter:*const u16,pub custom:*mut u16,pub custom_size:u32,pub filter_index:u32,pub file:*mut u16,pub max_file:u32,pub file_title:*mut u16,pub max_title:u32,pub initial:*const u16,pub title:*const u16,pub flags:u32,pub offset:u16,pub extension:u16,pub def_ext:*const u16,pub data:L,pub hook:H,pub template:*const u16,pub reserved:H,pub reserved2:u32,pub flags_ex:u32}
#[repr(C)] pub struct MonitorInfo{pub size:u32,pub monitor:Rect,pub work:Rect,pub flags:u32}
#[repr(C)] pub struct Placement{pub length:u32,pub flags:u32,pub show:u32,pub min:Point,pub max:Point,pub normal:Rect}
#[link(name="user32")] extern "system" {
 pub fn RegisterClassExW(c:*const Class)->u16; pub fn CreateWindowExW(ex:u32,class:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,param:H)->H;
 pub fn DefWindowProcW(h:H,m:u32,w:W,l:L)->L; pub fn ShowWindow(h:H,cmd:i32)->i32; pub fn UpdateWindow(h:H)->i32; pub fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32; pub fn TranslateMessage(m:*const Msg)->i32; pub fn DispatchMessageW(m:*const Msg)->L; pub fn PostQuitMessage(n:i32); pub fn DestroyWindow(h:H)->i32;
 pub fn PostMessageW(h:H,m:u32,w:W,l:L)->i32; pub fn ScreenToClient(h:H,p:*mut Point)->i32; pub fn GetParent(h:H)->H; pub fn GetWindow(h:H,cmd:u32)->H;
 pub fn BeginPaint(h:H,p:*mut Paint)->H; pub fn EndPaint(h:H,p:*const Paint)->i32; pub fn GetClientRect(h:H,r:*mut Rect)->i32; pub fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32; pub fn FillRect(dc:H,r:*const Rect,b:H)->i32; pub fn DrawTextW(dc:H,t:*const u16,n:i32,r:*mut Rect,flags:u32)->i32;
 pub fn LoadCursorW(inst:H,name:*const u16)->H; pub fn LoadIconW(inst:H,name:*const u16)->H; pub fn SetCursor(c:H)->H; pub fn MoveWindow(h:H,x:i32,y:i32,w:i32,height:i32,repaint:i32)->i32; pub fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,height:i32,flags:u32)->i32; pub fn GetDpiForWindow(h:H)->u32; pub fn SetProcessDpiAwarenessContext(v:H)->i32; pub fn GetSystemMetrics(n:i32)->i32; pub fn GetWindowRect(h:H,r:*mut Rect)->i32;
 pub fn SetTimer(h:H,id:W,ms:u32,callback:H)->W; pub fn KillTimer(h:H,id:W)->i32; pub fn SetCapture(h:H)->H; pub fn ReleaseCapture()->i32; pub fn SetFocus(h:H)->H; pub fn GetCursorPos(p:*mut Point)->i32; pub fn ClientToScreen(h:H,p:*mut Point)->i32; pub fn GetKeyState(k:i32)->i16;
 pub fn CreatePopupMenu()->H; pub fn AppendMenuW(menu:H,flags:u32,id:W,text:*const u16)->i32; pub fn TrackPopupMenu(menu:H,flags:u32,x:i32,y:i32,r:i32,h:H,rect:*const Rect)->u32; pub fn DestroyMenu(menu:H)->i32;
 pub fn MessageBoxW(h:H,text:*const u16,title:*const u16,flags:u32)->i32; pub fn SetWindowTextW(h:H,t:*const u16)->i32; pub fn GetWindowLongPtrW(h:H,index:i32)->L; pub fn SetWindowLongPtrW(h:H,index:i32,v:L)->L; pub fn MonitorFromWindow(h:H,flags:u32)->H; pub fn GetMonitorInfoW(h:H,m:*mut MonitorInfo)->i32; pub fn GetWindowPlacement(h:H,p:*mut Placement)->i32; pub fn SetWindowPlacement(h:H,p:*const Placement)->i32;
}
#[link(name="gdi32")] extern "system" {
 pub fn CreateSolidBrush(color:u32)->H; pub fn DeleteObject(o:H)->i32; pub fn CreateCompatibleDC(dc:H)->H; pub fn DeleteDC(dc:H)->i32; pub fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H; pub fn SelectObject(dc:H,obj:H)->H; pub fn BitBlt(d:H,x:i32,y:i32,w:i32,h:i32,s:H,sx:i32,sy:i32,rop:u32)->i32;
 pub fn SetTextColor(dc:H,c:u32)->u32; pub fn SetBkMode(dc:H,m:i32)->i32; pub fn CreateFontW(height:i32,width:i32,esc:i32,orientation:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->H; pub fn CreatePen(style:i32,width:i32,color:u32)->H; pub fn MoveToEx(dc:H,x:i32,y:i32,p:*mut Point)->i32; pub fn LineTo(dc:H,x:i32,y:i32)->i32; pub fn Ellipse(dc:H,l:i32,t:i32,r:i32,b:i32)->i32; pub fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,ew:i32,eh:i32)->i32; pub fn Polygon(dc:H,p:*const Point,n:i32)->i32;
}
#[link(name="kernel32")] extern "system" {pub fn GetModuleHandleW(name:*const u16)->H;pub fn LoadLibraryExW(name:*const u16,file:H,flags:u32)->H;pub fn GetProcAddress(lib:H,name:*const u8)->H;pub fn FreeLibrary(lib:H)->i32;}
#[link(name="comdlg32")] extern "system" {pub fn GetOpenFileNameW(f:*mut OpenFile)->i32;}
#[link(name="shell32")] extern "system" {pub fn DragAcceptFiles(h:H,yes:i32);pub fn DragQueryFileW(h:H,index:u32,buf:*mut u16,n:u32)->u32;pub fn DragFinish(h:H);}
#[link(name="dwmapi")] extern "system" {pub fn DwmSetWindowAttribute(h:H,a:u32,p:*const i32,n:u32)->i32;}
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|((g as u32)<<8)|((b as u32)<<16)}
pub unsafe fn client(h:H)->Rect{let mut r=Rect::default();GetClientRect(h,&mut r);r}
pub unsafe fn message(h:H,s:&str){MessageBoxW(h,wide(s).as_ptr(),wide("Media Player Lite").as_ptr(),0x40);}
pub unsafe fn menu(h:H,items:&[(u32,String)],p:Point)->u32{let m=CreatePopupMenu();if m.is_null(){return 0}for (id,s) in items{AppendMenuW(m,if *id==0{0x800}else{0},*id as usize,wide(s).as_ptr());}let id=TrackPopupMenu(m,0x102,p.x,p.y,0,h,std::ptr::null());DestroyMenu(m);id}
pub unsafe fn choose(h:H,subs:bool)->Vec<std::path::PathBuf>{let mut b=vec![0u16;32768];let mut f:OpenFile=std::mem::zeroed();let filter=if subs{"Subtitles\0*.srt;*.ass;*.ssa;*.vtt;*.sub;*.idx\0All files\0*.*\0"}else{"Media files\0*.mp4;*.mkv;*.avi;*.mov;*.webm;*.wmv;*.mpg;*.mpeg;*.ts;*.m2ts;*.mp3;*.wav;*.flac;*.aac;*.m4a;*.ogg;*.opus;*.wma;*.ac3;*.eac3;*.dts;*.m4v;*.aiff;*.mka;*.3gp\0All files\0*.*\0"};let filter=wide(filter);f.size=std::mem::size_of::<OpenFile>() as u32;f.owner=h;f.filter=filter.as_ptr();f.file=b.as_mut_ptr();f.max_file=b.len() as u32;f.flags=0x80000|0x1000|0x800|0x8|if subs{0}else{0x200};if GetOpenFileNameW(&mut f)==0{return vec![]}use std::os::windows::ffi::OsStringExt;let parts:Vec<_>=b.split(|x|*x==0).take_while(|s|!s.is_empty()).map(std::ffi::OsString::from_wide).collect();if parts.len()==1{vec![parts[0].clone().into()]}else if parts.len()>1{let dir=std::path::PathBuf::from(&parts[0]);parts[1..].iter().map(|p|dir.join(p)).collect()}else{vec![]}}
#[link(name="gdi32")] extern "system" {pub fn SetViewportOrgEx(dc:H,x:i32,y:i32,p:*mut Point)->i32;}
#[link(name="user32")] extern "system" {pub fn IsIconic(h:H)->i32; pub fn IsZoomed(h:H)->i32;}

#[link(name="user32")] extern "system" {
 pub fn GetForegroundWindow()->H;
 pub fn WindowFromPoint(p:Point)->H;
 pub fn IsChild(parent:H,child:H)->i32;
 pub fn GetAsyncKeyState(key:i32)->i16;
}
