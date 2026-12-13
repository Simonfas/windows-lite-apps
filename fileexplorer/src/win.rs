#![allow(non_snake_case, dead_code)]
use std::ffi::c_void;
pub type H = isize;
pub type P = *mut c_void;
pub type Hr = i32;
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Rect { pub l:i32,pub t:i32,pub r:i32,pub b:i32 }
impl Rect {pub fn new(l:i32,t:i32,r:i32,b:i32)->Self{Self{l,t,r,b}} pub fn contains(&self,x:i32,y:i32)->bool{x>=self.l&&x<self.r&&y>=self.t&&y<self.b}}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Point{pub x:i32,pub y:i32}
#[repr(C)] #[derive(Clone,Copy)] pub struct Msg{pub hwnd:H,pub message:u32,pub w:usize,pub l:isize,pub time:u32,pub pt:Point,pub private:u32}
#[repr(C)] pub struct Paint{pub dc:H,pub erase:i32,pub rect:Rect,pub restore:i32,pub inc:i32,pub reserved:[u8;32]}
#[repr(C)] pub struct WClass{pub size:u32,pub style:u32,pub proc:Option<unsafe extern "system" fn(H,u32,usize,isize)->isize>,pub cls_extra:i32,pub wnd_extra:i32,pub instance:H,pub icon:H,pub cursor:H,pub background:H,pub menu:*const u16,pub class:*const u16,pub small:H}
#[repr(C)] #[derive(Clone,Copy,PartialEq,Eq)] pub struct Guid(pub u32,pub u16,pub u16,pub [u8;8]);
#[repr(C)] pub struct FolderSettings{pub mode:u32,pub flags:u32}
#[repr(C)] pub struct FileInfo{pub icon:H,pub index:i32,pub attrs:u32,pub display:[u16;260],pub kind:[u16;80]}
#[repr(C)] pub struct InvokeInfo{pub size:u32,pub mask:u32,pub hwnd:H,pub verb:*const u8,pub params:*const u8,pub dir:*const u8,pub show:i32,pub hotkey:u32,pub icon:H}
#[link(name="user32")] extern "system" {
 pub fn RegisterClassExW(c:*const WClass)->u16; pub fn CreateWindowExW(ex:u32,class:*const u16,name:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,param:P)->H;
 pub fn DefWindowProcW(h:H,m:u32,w:usize,l:isize)->isize; pub fn DestroyWindow(h:H)->i32; pub fn ShowWindow(h:H,n:i32)->i32; pub fn UpdateWindow(h:H)->i32; pub fn GetMessageW(m:*mut Msg,h:H,a:u32,b:u32)->i32; pub fn TranslateMessage(m:*const Msg)->i32; pub fn DispatchMessageW(m:*const Msg)->isize; pub fn PostQuitMessage(n:i32); pub fn PostMessageW(h:H,m:u32,w:usize,l:isize)->i32;
 pub fn BeginPaint(h:H,p:*mut Paint)->H; pub fn EndPaint(h:H,p:*const Paint)->i32; pub fn FillRect(dc:H,r:*const Rect,b:H)->i32; pub fn DrawTextW(dc:H,s:*const u16,n:i32,r:*mut Rect,f:u32)->i32; pub fn GetClientRect(h:H,r:*mut Rect)->i32; pub fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32; pub fn MoveWindow(h:H,x:i32,y:i32,w:i32,hh:i32,repaint:i32)->i32;
 pub fn SetWindowTextW(h:H,s:*const u16)->i32; pub fn GetWindowTextW(h:H,s:*mut u16,n:i32)->i32; pub fn GetWindowTextLengthW(h:H)->i32; pub fn SendMessageW(h:H,m:u32,w:usize,l:isize)->isize; pub fn SetFocus(h:H)->H; pub fn GetFocus()->H; pub fn GetKeyState(k:i32)->i16; pub fn GetCursorPos(p:*mut Point)->i32; pub fn LoadCursorW(i:H,n:*const u16)->H; pub fn LoadIconW(i:H,n:*const u16)->H; pub fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,w:i32,h:i32,step:u32,brush:H,flags:u32)->i32; pub fn DestroyIcon(h:H)->i32; pub fn GetDpiForWindow(h:H)->u32; pub fn SetProcessDpiAwarenessContext(v:H)->i32;
 pub fn MessageBoxW(h:H,t:*const u16,c:*const u16,f:u32)->i32; pub fn CreatePopupMenu()->H; pub fn AppendMenuW(h:H,f:u32,id:usize,t:*const u16)->i32; pub fn TrackPopupMenu(h:H,f:u32,x:i32,y:i32,res:i32,owner:H,r:*const Rect)->i32; pub fn DestroyMenu(h:H)->i32; pub fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,hh:i32,flags:u32)->i32; pub fn EnumChildWindows(h:H,cb:Option<unsafe extern "system" fn(H,isize)->i32>,l:isize)->i32; pub fn GetClassNameW(h:H,s:*mut u16,n:i32)->i32;
}
#[link(name="gdi32")] extern "system" {pub fn CreateSolidBrush(c:u32)->H;pub fn DeleteObject(h:H)->i32;pub fn SelectObject(dc:H,h:H)->H;pub fn SetBkMode(dc:H,m:i32)->i32;pub fn SetTextColor(dc:H,c:u32)->u32;pub fn SetBkColor(dc:H,c:u32)->u32;pub fn CreateFontW(h:i32,w:i32,esc:i32,orient:i32,weight:i32,italic:u32,under:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,name:*const u16)->H;pub fn CreateCompatibleDC(dc:H)->H;pub fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H;pub fn DeleteDC(dc:H)->i32;pub fn BitBlt(d:H,x:i32,y:i32,w:i32,h:i32,s:H,sx:i32,sy:i32,rop:u32)->i32;}
#[link(name="kernel32")] extern "system" {pub fn GetModuleHandleW(n:*const u16)->H;}
#[link(name="ole32")] extern "system" {pub fn OleInitialize(p:P)->Hr;pub fn OleUninitialize();pub fn CoCreateInstance(clsid:*const Guid,outer:P,ctx:u32,iid:*const Guid,out:*mut P)->Hr;pub fn CoTaskMemFree(p:P);}
#[link(name="shell32")] extern "system" {pub fn SHParseDisplayName(n:*const u16,bc:P,pidl:*mut P,mask:u32,attrs:*mut u32)->Hr;pub fn SHGetNameFromIDList(pidl:P,sig:u32,out:*mut *mut u16)->Hr;pub fn SHGetFileInfoW(path:*const u16,attr:u32,info:*mut FileInfo,size:u32,flags:u32)->usize;pub fn SHGetKnownFolderPath(id:*const Guid,flags:u32,token:H,out:*mut *mut u16)->Hr;pub fn ShellExecuteW(h:H,op:*const u16,file:*const u16,args:*const u16,dir:*const u16,show:i32)->H;}
#[link(name="dwmapi")] extern "system" {pub fn DwmSetWindowAttribute(h:H,a:u32,v:*const i32,n:u32)->Hr;}
#[link(name="uxtheme")] extern "system" {pub fn SetWindowTheme(h:H,app:*const u16,id:*const u16)->Hr;}
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|((g as u32)<<8)|((b as u32)<<16)}
pub unsafe fn from_w(p:*const u16)->String{if p.is_null(){return String::new()} let mut n=0;while *p.add(n)!=0{n+=1;}String::from_utf16_lossy(std::slice::from_raw_parts(p,n))}
pub unsafe fn method(p:P,i:usize)->*const c_void{*(*(p as *const *const *const c_void)).add(i)}
macro_rules! com {($p:expr,$i:expr,$ty:ty $(,$a:expr)*)=>{{let f:$ty=std::mem::transmute(crate::win::method($p,$i));f($p $(,$a)*)}}} pub(crate) use com;
pub unsafe fn release(p:P){if !p.is_null(){com!(p,2,unsafe extern "system" fn(P)->u32);}}

#[repr(C)] pub struct MonitorInfo{pub size:u32,pub monitor:Rect,pub work:Rect,pub flags:u32}
#[repr(C)] pub struct TrackMouse{pub size:u32,pub flags:u32,pub hwnd:H,pub hover:u32}
#[link(name="user32")] extern "system" {
 pub fn IsZoomed(h:H)->i32;
 pub fn IsIconic(h:H)->i32;
 pub fn MonitorFromWindow(h:H,flags:u32)->H;
 pub fn MonitorFromRect(r:*const Rect,flags:u32)->H;
 pub fn GetMonitorInfoW(h:H,info:*mut MonitorInfo)->i32;
 pub fn ScreenToClient(h:H,p:*mut Point)->i32;
 pub fn GetSystemMetricsForDpi(index:i32,dpi:u32)->i32;
 pub fn RedrawWindow(h:H,r:*const Rect,region:H,flags:u32)->i32;
 pub fn TrackMouseEvent(t:*mut TrackMouse)->i32;
 pub fn GetSysColor(index:i32)->u32;
}
#[link(name="gdi32")] extern "system" {
 pub fn CreatePen(style:i32,width:i32,color:u32)->H;
 pub fn MoveToEx(dc:H,x:i32,y:i32,old:*mut Point)->i32;
 pub fn LineTo(dc:H,x:i32,y:i32)->i32;
 pub fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->i32;
 pub fn GetStockObject(i:i32)->H;
}
#[link(name="kernel32")] extern "system" {
 pub fn GetProcAddress(module:H,name:*const u8)->P;
}
#[link(name="ntdll")] extern "system" {pub fn RtlGetVersion(info:*mut VersionInfo)->i32;}
#[repr(C)] pub struct VersionInfo{pub size:u32,pub major:u32,pub minor:u32,pub build:u32,pub platform:u32,pub csd:[u16;128]}

#[repr(C)] pub struct NmHdr{pub hwnd:H,pub id:usize,pub code:i32}
pub type SubclassProc=unsafe extern "system" fn(H,u32,usize,isize,usize,usize)->isize;
#[link(name="comctl32")] extern "system" {
 pub fn SetWindowSubclass(h:H,proc:Option<SubclassProc>,id:usize,data:usize)->i32;
 pub fn RemoveWindowSubclass(h:H,proc:Option<SubclassProc>,id:usize)->i32;
 pub fn DefSubclassProc(h:H,m:u32,w:usize,l:isize)->isize;
}
#[link(name="user32")] extern "system" {
 pub fn IsChild(parent:H,child:H)->i32;
 pub fn GetParent(h:H)->H;
 pub fn GetAncestor(h:H,flags:u32)->H;
 pub fn GetWindowLongPtrW(h:H,index:i32)->isize;
 pub fn SetWindowLongPtrW(h:H,index:i32,value:isize)->isize;
 pub fn IsWindowVisible(h:H)->i32;
 pub fn ClientToScreen(h:H,point:*mut Point)->i32;
}
pub unsafe fn class_name(h:H)->String{let mut b=[0u16;128];let n=GetClassNameW(h,b.as_mut_ptr(),128).max(0);String::from_utf16_lossy(&b[..n as usize])}

#[link(name="user32")] extern "system" {
 pub fn FrameRect(dc:H,r:*const Rect,brush:H)->i32;
 pub fn IsWindow(h:H)->i32;
}
#[repr(C)] pub struct LvHitTest{pub pt:Point,pub flags:u32,pub item:i32,pub subitem:i32,pub group:i32}
#[repr(C)] pub struct NmCustomDraw{pub hdr:NmHdr,pub stage:u32,pub dc:H,pub rect:Rect,pub item:usize,pub state:u32,pub param:isize}
// Full documented v6 NMLVCUSTOMDRAW, including the group face color.
#[repr(C)] pub struct NmLvCustomDraw{pub draw:NmCustomDraw,pub text:u32,pub background:u32,pub subitem:i32,pub item_type:u32,pub face:u32,pub icon_effect:i32,pub icon_phase:i32,pub part:i32,pub state:i32,pub text_rect:Rect,pub align:u32}
#[repr(C)] pub struct LvGroup{
 pub size:u32,pub mask:u32,pub header:*mut u16,pub header_max:i32,pub footer:*mut u16,pub footer_max:i32,
 pub group_id:i32,pub state_mask:u32,pub state:u32,pub align:u32,pub subtitle:*mut u16,pub subtitle_max:u32,
 pub task:*mut u16,pub task_max:u32,pub description_top:*mut u16,pub description_top_max:u32,
 pub description_bottom:*mut u16,pub description_bottom_max:u32,pub title_image:i32,pub extended_image:i32,
 pub first_item:i32,pub items:u32,pub subset_title:*mut u16,pub subset_title_max:u32,
}
#[cfg(all(test,target_pointer_width="64"))]
#[test] fn group_abi(){use std::mem::{size_of,offset_of};assert_eq!(size_of::<LvGroup>(),152);assert_eq!(offset_of!(LvGroup,state),44);assert_eq!(offset_of!(LvGroup,subtitle),56);assert_eq!(offset_of!(LvGroup,subset_title),136);assert_eq!(offset_of!(NmLvCustomDraw,face),96);assert_eq!(size_of::<NmLvCustomDraw>(),136);}

#[cfg(all(test,target_pointer_width="64"))]
#[test]
fn list_custom_draw_abi(){
 use std::mem::{size_of,offset_of};
 assert_eq!(size_of::<NmHdr>(),24);
 assert_eq!(size_of::<NmCustomDraw>(),80);
 assert_eq!(offset_of!(NmCustomDraw,item),56);
 assert_eq!(offset_of!(NmLvCustomDraw,background),84);
 assert_eq!(offset_of!(NmLvCustomDraw,item_type),92);
 assert_eq!(size_of::<LvHitTest>(),24);
}

// HDITEMW, including the modern filter/state tail, for HDM_GETITEMW.
#[repr(C)] pub struct HeaderItem{
 pub mask:u32,pub width:i32,pub text:*mut u16,pub bitmap:H,pub text_max:i32,pub format:i32,
 pub param:isize,pub image:i32,pub order:i32,pub kind:u32,pub filter:P,pub state:u32,
}
#[cfg(all(test,target_pointer_width="64"))]
#[test]
fn header_item_abi(){
 use std::mem::{size_of,offset_of};
 assert_eq!(size_of::<HeaderItem>(),72);
 assert_eq!(offset_of!(HeaderItem,format),28);
 assert_eq!(offset_of!(HeaderItem,filter),56);
}

// Full LVITEMW layout; the Shell is free to fill callback text and images.
#[repr(C)] pub struct LvItem {
 pub mask:u32,pub item:i32,pub subitem:i32,pub state:u32,pub state_mask:u32,
 pub text:*mut u16,pub text_max:i32,pub image:i32,pub param:isize,pub indent:i32,
 pub group_id:i32,pub columns:u32,pub column_indices:*mut u32,pub column_formats:*mut i32,pub group:i32,
}
#[link(name="user32")] extern "system" {
 pub fn MapWindowPoints(from:H,to:H,points:*mut Point,count:u32)->i32;
}
#[link(name="gdi32")] extern "system" {
 pub fn SaveDC(dc:H)->i32;
 pub fn RestoreDC(dc:H,saved:i32)->i32;
 pub fn IntersectClipRect(dc:H,l:i32,t:i32,r:i32,b:i32)->i32;
}
#[link(name="comctl32")] extern "system" {
 pub fn ImageList_Draw(list:H,index:i32,dc:H,x:i32,y:i32,style:u32)->i32;
 pub fn ImageList_GetIconSize(list:H,w:*mut i32,h:*mut i32)->i32;
}
#[cfg(all(test,target_pointer_width="64"))]
#[test]
fn lvitem_abi(){
 use std::mem::{size_of,offset_of};
 assert_eq!(size_of::<LvItem>(),88);
 assert_eq!(offset_of!(LvItem,text),24);
 assert_eq!(offset_of!(LvItem,image),36);
 assert_eq!(offset_of!(LvItem,column_indices),64);
}

// NMLISTVIEW and NMLVODSTATECHANGE are the documented WM_NOTIFY payloads.
#[repr(C)] pub struct NmListView{
 pub hdr:NmHdr,pub item:i32,pub subitem:i32,pub new_state:u32,pub old_state:u32,
 pub changed:u32,pub action:Point,pub param:isize,
}
#[repr(C)] pub struct NmLvOdStateChange{
 pub hdr:NmHdr,pub from:i32,pub to:i32,pub new_state:u32,pub old_state:u32,
}
#[link(name="user32")] extern "system"{pub fn DrawFocusRect(dc:H,r:*const Rect)->i32;}
#[cfg(all(test,target_pointer_width="64"))]
#[test]
fn list_selection_notification_abi(){
 use std::mem::{size_of,offset_of};
 assert_eq!(size_of::<NmListView>(),64);
 assert_eq!(offset_of!(NmListView,new_state),32);
 assert_eq!(offset_of!(NmListView,changed),40);
 assert_eq!(offset_of!(NmListView,param),56);
 assert_eq!(size_of::<NmLvOdStateChange>(),40);
 assert_eq!(offset_of!(NmLvOdStateChange,new_state),32);
}

#[repr(C)] pub struct ScrollBarInfo{pub size:u32,pub rect:Rect,pub line_button:i32,pub thumb_top:i32,pub thumb_bottom:i32,pub reserved:i32,pub state:[u32;6]}
#[link(name="user32")] extern "system"{
 pub fn GetScrollBarInfo(h:H,id:i32,info:*mut ScrollBarInfo)->i32;
 pub fn GetWindowRect(h:H,r:*mut Rect)->i32;
 pub fn GetWindowDC(h:H)->H;
 pub fn ReleaseDC(h:H,dc:H)->i32;
}
#[test] fn scrollbar_info_abi(){assert_eq!(std::mem::size_of::<ScrollBarInfo>(),60);assert_eq!(std::mem::offset_of!(ScrollBarInfo,state),36);}

#[repr(C)] pub struct PropertyKey{pub fmt:Guid,pub pid:u32}
#[repr(C)] pub struct TileViewInfo{pub size:u32,pub mask:u32,pub flags:u32,pub tile:Point,pub lines:i32,pub margin:Rect}
#[link(name="propsys")] extern "system"{pub fn PSGetPropertyKeyFromName(name:*const u16,key:*mut PropertyKey)->Hr;}
#[link(name="kernel32")] extern "system"{
 pub fn GetLogicalDrives()->u32;
 pub fn GetDriveTypeW(root:*const u16)->u32;
 pub fn GetDiskFreeSpaceExW(root:*const u16,available:*mut u64,total:*mut u64,free:*mut u64)->i32;
 pub fn SetThreadErrorMode(mode:u32,old:*mut u32)->i32;
}

#[repr(C)] pub struct LvGroupMetrics{pub size:u32,pub mask:u32,pub left:u32,pub top:u32,pub right:u32,pub bottom:u32,pub color_left:u32,pub color_top:u32,pub color_right:u32,pub color_bottom:u32,pub header:u32,pub footer:u32}
#[test] fn group_metrics_abi(){assert_eq!(std::mem::size_of::<LvGroupMetrics>(),48);assert_eq!(std::mem::offset_of!(LvGroupMetrics,header),40);}
