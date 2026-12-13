#![allow(non_snake_case, non_camel_case_types, dead_code)]
use std::ffi::c_void;
pub type H = isize;
pub type U = u32;
pub type W = usize;
pub type L = isize;
pub type B = i32;
pub type P = *mut c_void;
pub type PC = *const u16;
pub type PW = *mut u16;
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub fn from_wide(s:&[u16])->String{String::from_utf16_lossy(&s[..s.iter().position(|&x|x==0).unwrap_or(s.len())])}
pub unsafe fn ptr_string(p:PC)->String{if p.is_null(){return String::new()} let mut n=0;while *p.add(n)!=0 && n<32768{n+=1}from_wide(std::slice::from_raw_parts(p,n))}
pub fn rgb(r:u8,g:u8,b:u8)->U{r as U|((g as U)<<8)|((b as U)<<16)}
pub fn low(l:L)->i32{(l as u16 as i16) as i32} pub fn high(l:L)->i32{((l>>16) as u16 as i16) as i32}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Point{pub x:i32,pub y:i32}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct Rect{pub l:i32,pub t:i32,pub r:i32,pub b:i32}
impl Rect{pub fn new(l:i32,t:i32,r:i32,b:i32)->Self{Self{l,t,r,b}}pub fn contains(&self,x:i32,y:i32)->bool{x>=self.l&&x<self.r&&y>=self.t&&y<self.b}}
#[repr(C)] pub struct WndClass{pub size:U,pub style:U,pub proc:Option<unsafe extern "system" fn(H,U,W,L)->L>,pub cls:i32,pub wnd:i32,pub instance:H,pub icon:H,pub cursor:H,pub brush:H,pub menu:PC,pub name:PC,pub small:H}
#[repr(C)] pub struct Msg{pub hwnd:H,pub msg:U,pub w:W,pub l:L,pub time:U,pub pt:Point,pub private:U}
#[repr(C)] pub struct Paint{pub dc:H,pub erase:B,pub rect:Rect,pub restore:B,pub inc:B,pub reserved:[u8;32]}
#[repr(C)] pub struct MinMax{pub reserved:Point,pub max_size:Point,pub max_pos:Point,pub min_track:Point,pub max_track:Point}
#[repr(C)] pub struct MonitorInfo{pub size:U,pub monitor:Rect,pub work:Rect,pub flags:U}
#[repr(C)] #[derive(Default,Clone,Copy)] pub struct FileTime{pub low:U,pub high:U}
impl FileTime{pub fn value(self)->u64{(self.high as u64)<<32|self.low as u64}}
#[repr(C)] pub struct ProcessEntry{pub size:U,pub usage:U,pub pid:U,pub heap:usize,pub module:U,pub threads:U,pub parent:U,pub priority:i32,pub flags:U,pub exe:[u16;260]}
#[repr(C)] #[derive(Default)] pub struct MemoryStatus{pub size:U,pub load:U,pub total:u64,pub avail:u64,pub page_total:u64,pub page_avail:u64,pub virt_total:u64,pub virt_avail:u64,pub extended:u64}
#[repr(C)] #[derive(Default)] pub struct ProcessMemory{pub size:U,pub faults:U,pub peak_ws:usize,pub ws:usize,pub peak_paged:usize,pub paged:usize,pub peak_nonpaged:usize,pub nonpaged:usize,pub page:usize,pub peak_page:usize,pub private:usize}
// PROCESS_MEMORY_COUNTERS_EX2 extends EX without changing its prefix.
#[repr(C)] #[derive(Default)] pub struct ProcessMemoryEx2{pub base:ProcessMemory,pub private_ws:usize,pub shared_commit:u64}
#[repr(C)] #[derive(Clone,Copy,Default)] pub struct PerfInfo{pub size:u32,pub commit:usize,pub limit:usize,pub peak:usize,pub physical:usize,pub available:usize,pub cache:usize,pub kernel:usize,pub paged:usize,pub nonpaged:usize,pub page:usize,pub handles:u32,pub processes:u32,pub threads:u32}
#[link(name="kernel32")] extern "system"{pub fn K32GetPerformanceInfo(info:*mut PerfInfo,size:u32)->B;}
#[repr(C)] #[derive(Default)] pub struct IoCounters{pub reads:u64,pub writes:u64,pub other:u64,pub read_bytes:u64,pub write_bytes:u64,pub other_bytes:u64}
#[repr(C)] #[derive(Default,Clone,Copy)] pub struct ServiceStatus{pub kind:U,pub state:U,pub controls:U,pub exit:U,pub specific:U,pub checkpoint:U,pub hint:U,pub pid:U,pub flags:U}
#[repr(C)] pub struct ServiceEntry{pub name:PC,pub display:PC,pub status:ServiceStatus}
#[repr(C)] pub struct PdhValue{pub status:U,pub value:f64}
#[repr(C)] pub struct PdhItem{pub name:PC,pub value:PdhValue}
#[repr(C)] pub struct ShellInfo{pub icon:H,pub index:i32,pub attributes:U,pub display:[u16;260],pub kind:[u16;80]}
#[repr(C)] pub struct TokenUser{pub sid:P,pub attributes:U}
#[link(name="kernel32")] extern "system" {
 pub fn GetModuleHandleW(name:PC)->H;pub fn GetLastError()->U;pub fn GetCurrentProcessId()->U;pub fn GetTickCount64()->u64;pub fn GetActiveProcessorCount(group:u16)->U;
 pub fn CreateToolhelp32Snapshot(flags:U,pid:U)->H;pub fn Process32FirstW(h:H,e:*mut ProcessEntry)->B;pub fn Process32NextW(h:H,e:*mut ProcessEntry)->B;pub fn OpenProcess(access:U,inherit:B,pid:U)->H;pub fn CloseHandle(h:H)->B;pub fn GetProcessTimes(h:H,c:*mut FileTime,e:*mut FileTime,k:*mut FileTime,u:*mut FileTime)->B;pub fn GetSystemTimes(i:*mut FileTime,k:*mut FileTime,u:*mut FileTime)->B;pub fn GlobalMemoryStatusEx(m:*mut MemoryStatus)->B;pub fn K32GetProcessMemoryInfo(h:H,m:*mut ProcessMemory,n:U)->B;pub fn GetProcessIoCounters(h:H,m:*mut IoCounters)->B;pub fn QueryFullProcessImageNameW(h:H,flags:U,p:PW,n:*mut U)->B;pub fn ProcessIdToSessionId(pid:U,s:*mut U)->B;pub fn TerminateProcess(h:H,code:U)->B;pub fn SetPriorityClass(h:H,priority:U)->B;pub fn SetProcessInformation(h:H,class:U,p:P,n:U)->B;pub fn IsWow64Process2(h:H,p:*mut u16,n:*mut u16)->B;pub fn GetDiskFreeSpaceExW(path:PC,avail:*mut u64,total:*mut u64,free:*mut u64)->B;
}
#[link(name="user32")] extern "system" {
 pub fn RegisterClassExW(c:*const WndClass)->u16;pub fn CreateWindowExW(ex:U,class:PC,name:PC,style:U,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,p:P)->H;pub fn DefWindowProcW(h:H,m:U,w:W,l:L)->L;pub fn DestroyWindow(h:H)->B;pub fn ShowWindow(h:H,c:i32)->B;pub fn UpdateWindow(h:H)->B;pub fn GetMessageW(m:*mut Msg,h:H,a:U,b:U)->B;pub fn TranslateMessage(m:*const Msg)->B;pub fn DispatchMessageW(m:*const Msg)->L;pub fn PostQuitMessage(code:i32);pub fn PostMessageW(h:H,m:U,w:W,l:L)->B;pub fn SendMessageW(h:H,m:U,w:W,l:L)->L;pub fn GetClientRect(h:H,r:*mut Rect)->B;pub fn GetDlgItem(h:H,id:i32)->H;pub fn GetWindowRect(h:H,r:*mut Rect)->B;pub fn InvalidateRect(h:H,r:*const Rect,erase:B)->B;pub fn BeginPaint(h:H,p:*mut Paint)->H;pub fn EndPaint(h:H,p:*const Paint)->B;pub fn SetTimer(h:H,id:W,ms:U,cb:P)->W;pub fn KillTimer(h:H,id:W)->B;pub fn LoadCursorW(h:H,name:PC)->H;pub fn LoadIconW(h:H,name:PC)->H;pub fn DestroyIcon(h:H)->B;pub fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,w:i32,h:i32,step:U,brush:H,flags:U)->B;pub fn FillRect(dc:H,r:*const Rect,b:H)->i32;pub fn DrawTextW(dc:H,t:PC,n:i32,r:*mut Rect,flags:U)->i32;pub fn MoveWindow(h:H,x:i32,y:i32,w:i32,height:i32,repaint:B)->B;pub fn SetWindowTextW(h:H,t:PC)->B;pub fn GetWindowTextW(h:H,t:PW,n:i32)->i32;pub fn GetWindowTextLengthW(h:H)->i32;pub fn SetFocus(h:H)->H;pub fn GetDpiForWindow(h:H)->U;pub fn SetProcessDpiAwarenessContext(v:H)->B;pub fn IsIconic(h:H)->B;pub fn IsZoomed(h:H)->B;pub fn ScreenToClient(h:H,p:*mut Point)->B;pub fn ClientToScreen(h:H,p:*mut Point)->B;pub fn MonitorFromWindow(h:H,f:U)->H;pub fn GetMonitorInfoW(h:H,i:*mut MonitorInfo)->B;pub fn EnumWindows(cb:Option<unsafe extern "system" fn(H,L)->B>,l:L)->B;pub fn IsWindowVisible(h:H)->B;pub fn GetWindow(h:H,c:U)->H;pub fn GetWindowThreadProcessId(h:H,p:*mut U)->U;pub fn MessageBoxW(h:H,t:PC,c:PC,f:U)->i32;pub fn CreatePopupMenu()->H;pub fn AppendMenuW(h:H,f:U,id:W,t:PC)->B;pub fn TrackPopupMenu(h:H,f:U,x:i32,y:i32,r:i32,owner:H,rect:*const Rect)->U;pub fn DestroyMenu(h:H)->B;pub fn GetKeyState(k:i32)->i16;
}
#[link(name="gdi32")] extern "system" {
 pub fn CreateSolidBrush(c:U)->H;pub fn CreatePen(style:i32,width:i32,color:U)->H;pub fn DeleteObject(h:H)->B;pub fn SelectObject(dc:H,h:H)->H;pub fn GetStockObject(i:i32)->H;pub fn SetBkMode(dc:H,m:i32)->i32;pub fn SetBkColor(dc:H,c:U)->U;pub fn SetTextColor(dc:H,c:U)->U;pub fn CreateFontW(h:i32,w:i32,e:i32,o:i32,weight:i32,i:U,u:U,s:U,ch:U,op:U,cp:U,q:U,p:U,face:PC)->H;pub fn MoveToEx(dc:H,x:i32,y:i32,p:*mut Point)->B;pub fn LineTo(dc:H,x:i32,y:i32)->B;pub fn Polygon(dc:H,p:*const Point,n:i32)->B;pub fn CreateCompatibleDC(dc:H)->H;pub fn CreateCompatibleBitmap(dc:H,w:i32,h:i32)->H;pub fn DeleteDC(dc:H)->B;pub fn BitBlt(dc:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,rop:U)->B;pub fn RoundRect(dc:H,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->B;pub fn SaveDC(dc:H)->i32;pub fn RestoreDC(dc:H,n:i32)->B;pub fn IntersectClipRect(dc:H,l:i32,t:i32,r:i32,b:i32)->i32;
}
#[link(name="advapi32")] extern "system" {
 pub fn OpenSCManagerW(machine:PC,db:PC,access:U)->H;pub fn EnumServicesStatusExW(h:H,level:U,kind:U,state:U,buf:*mut u8,size:U,needed:*mut U,count:*mut U,resume:*mut U,group:PC)->B;pub fn CloseServiceHandle(h:H)->B;pub fn OpenServiceW(h:H,n:PC,access:U)->H;pub fn StartServiceW(h:H,n:U,args:*const PC)->B;pub fn ControlService(h:H,c:U,s:*mut ServiceStatus)->B;pub fn OpenProcessToken(h:H,access:U,t:*mut H)->B;pub fn GetTokenInformation(h:H,class:U,b:P,size:U,needed:*mut U)->B;pub fn LookupAccountSidW(system:PC,sid:P,name:PW,n:*mut U,domain:PW,d:*mut U,kind:*mut U)->B;
 pub fn RegOpenKeyExW(root:H,path:PC,options:U,access:U,out:*mut H)->i32;pub fn RegCreateKeyExW(root:H,path:PC,res:U,class:PW,opt:U,access:U,sec:P,out:*mut H,disp:*mut U)->i32;pub fn RegCloseKey(h:H)->i32;pub fn RegEnumValueW(h:H,index:U,name:PW,n:*mut U,res:*mut U,kind:*mut U,data:*mut u8,size:*mut U)->i32;pub fn RegQueryValueExW(h:H,name:PC,res:*mut U,kind:*mut U,data:*mut u8,size:*mut U)->i32;pub fn RegSetValueExW(h:H,name:PC,res:U,kind:U,data:*const u8,size:U)->i32;
}
#[link(name="pdh")] extern "system" {pub fn PdhOpenQueryW(src:PC,user:W,q:*mut H)->i32;pub fn PdhAddEnglishCounterW(q:H,path:PC,user:W,c:*mut H)->i32;pub fn PdhCollectQueryData(q:H)->i32;pub fn PdhGetFormattedCounterValue(c:H,fmt:U,kind:*mut U,val:*mut PdhValue)->i32;pub fn PdhGetFormattedCounterArrayW(c:H,fmt:U,size:*mut U,count:*mut U,buf:*mut PdhItem)->i32;pub fn PdhCloseQuery(q:H)->i32;}
#[link(name="shell32")] extern "system" {pub fn SHGetFileInfoW(path:PC,attr:U,info:*mut ShellInfo,size:U,flags:U)->usize;pub fn ShellExecuteW(h:H,op:PC,file:PC,args:PC,dir:PC,show:i32)->H;}
#[link(name="dwmapi")] extern "system" {pub fn DwmSetWindowAttribute(h:H,a:U,v:*const c_void,n:U)->i32;}
pub const HKCU:H=0x80000001u32 as i32 as H;pub const HKLM:H=0x80000002u32 as i32 as H;
#[link(name="kernel32")] extern "system"{pub fn IsProcessCritical(h:H,critical:*mut B)->B;}
#[link(name="user32")] extern "system"{pub fn SetWindowPos(h:H,after:H,x:i32,y:i32,cx:i32,cy:i32,flags:U)->B;pub fn IsDialogMessageW(h:H,m:*mut Msg)->B;}
#[link(name="advapi32")] extern "system"{pub fn QueryServiceStatus(h:H,status:*mut ServiceStatus)->B;}

#[link(name="kernel32")] extern "system" {pub fn ExpandEnvironmentStringsW(src:PC,dst:PW,size:U)->U;}
#[link(name="user32")] extern "system" {pub fn GetFocus()->H;pub fn CreateIconFromResourceEx(bits:*const u8,size:U,icon:B,version:U,cx:i32,cy:i32,flags:U)->H;}
#[link(name="gdi32")] extern "system" {pub fn Rectangle(dc:H,l:i32,t:i32,r:i32,b:i32)->B;pub fn Ellipse(dc:H,l:i32,t:i32,r:i32,b:i32)->B;}

#[link(name="user32")] extern "system" {pub fn RedrawWindow(h:H,rect:*const Rect,region:H,flags:U)->B;}

#[link(name="kernel32")] extern "system"{pub fn GetProcessHandleCount(h:H,count:*mut U)->B;pub fn GetPriorityClass(h:H)->U;pub fn GetSystemTimeAsFileTime(t:*mut FileTime);pub fn WaitForSingleObject(h:H,ms:U)->U;}
#[link(name="ntdll")] extern "system"{pub fn NtQueryInformationProcess(h:H,class:U,buf:P,len:U,returned:*mut U)->i32;}

#[repr(C)] pub struct BitmapInfo{pub size:U,pub width:i32,pub height:i32,pub planes:u16,pub bits:u16,pub compression:U,pub image_size:U,pub xppm:i32,pub yppm:i32,pub used:U,pub important:U,pub colors:[U;1]}
#[repr(C)] pub struct ChooseColor{pub size:U,pub owner:H,pub instance:H,pub result:U,pub custom:*mut U,pub flags:U,pub data:L,pub hook:H,pub template:PC}
#[link(name="gdi32")] extern "system"{pub fn StretchDIBits(dc:H,x:i32,y:i32,w:i32,h:i32,sx:i32,sy:i32,sw:i32,sh:i32,bits:*const c_void,info:*const BitmapInfo,usage:U,rop:U)->i32;}
#[link(name="user32")] extern "system"{pub fn SetCapture(h:H)->H;pub fn ReleaseCapture()->B;}
#[link(name="comdlg32")] extern "system"{pub fn ChooseColorW(cc:*mut ChooseColor)->B;}

#[link(name="user32")] extern "system"{pub fn AdjustWindowRectExForDpi(rect:*mut Rect,style:U,menu:B,ex:U,dpi:U)->B;pub fn EnableWindow(h:H,enable:B)->B;pub fn IsChild(parent:H,child:H)->B;pub fn SetForegroundWindow(h:H)->B;}
