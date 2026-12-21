//! Native, event-driven Win32 frontend. No graphics engine or background worker.
#![allow(dead_code)]
use crate::core::*;
use serde::{Deserialize, Serialize};
use std::{cell::{Cell,RefCell}, ffi::c_void, num::NonZeroIsize, path::PathBuf, ptr};
use raw_window_handle::{DisplayHandle,HandleError,HasDisplayHandle,HasWindowHandle,RawDisplayHandle,RawWindowHandle,Win32WindowHandle,WindowHandle,WindowsDisplayHandle};
#[path="printing.rs"] mod printing;
#[path="shell.rs"] mod shell;
type H = *mut c_void;
type W = usize;
type L = isize;
type R = isize;
const NIL:H=ptr::null_mut();
const WM_CREATE:u32=1; const WM_DESTROY:u32=2; const WM_SIZE:u32=5; const WM_SETFOCUS:u32=7;
const WM_CLOSE:u32=0x10; const WM_COMMAND:u32=0x111; const WM_TIMER:u32=0x113; const WM_NOTIFY:u32=0x4e;
const WM_DROPFILES:u32=0x233; const WM_SETFONT:u32=0x30; const WM_SETREDRAW:u32=0xb;
const WM_USER:u32=0x400; const WS_CHILD:u32=0x40000000; const WS_VISIBLE:u32=0x10000000;
const WS_TABSTOP:u32=0x10000; const WS_VSCROLL:u32=0x200000; const WS_HSCROLL:u32=0x100000;
const EM_SETSEL:u32=0xb1; const EM_REPLACESEL:u32=0xc2;
const EM_SETBKGNDCOLOR:u32=WM_USER+67; const EM_SETCHARFORMAT:u32=WM_USER+68;
const EM_SETTEXTMODE:u32=WM_USER+89; const EM_SETUNDOLIMIT:u32=WM_USER+82;
const EM_REDO:u32=WM_USER+84; const EM_EXLIMITTEXT:u32=WM_USER+53; const EM_SETTARGETDEVICE:u32=WM_USER+72;
const EM_SETEVENTMASK:u32=WM_USER+69; const EM_EMPTYUNDOBUFFER:u32=0xcd;
const ID_EDITOR:usize=1; const ID_QUERY:usize=3; const ID_REPLACE:usize=4;
const NEW:usize=100; const NEW_MD:usize=101; const OPEN:usize=102; const SAVE:usize=103; const SAVE_AS:usize=104; const SAVE_ALL:usize=105; const CLOSE:usize=106; const EXIT:usize=107; const NEW_WIN:usize=108; const PRINT:usize=109; const PAGE:usize=110;
const UNDO:usize=120; const REDO:usize=121; const CUT:usize=122; const COPY:usize=123; const PASTE:usize=124; const DELETE:usize=125; const SELECT_ALL:usize=126; const FIND:usize=127; const NEXT:usize=128; const PREV:usize=129; const REPLACE:usize=130; const REPLACE_ALL:usize=131; const REPLACE_ONE:usize=137; const HIDE_FIND:usize=132; const GO:usize=133; const DATE:usize=134; const CLEAR:usize=135; const BING:usize=136;
const ZOOM_IN:usize=140; const ZOOM_OUT:usize=141; const ZOOM_RESET:usize=142; const WRAP:usize=143; const STATUS:usize=144; const DARK:usize=145; const LANG:usize=146; const RESTORE:usize=147; const MONO:usize=148; const MD:usize=149;
const BOLD:usize=160; const ITALIC:usize=161; const STRIKE:usize=162; const LINK:usize=163; const BULLET:usize=164; const NUMBERED:usize=165; const INDENT:usize=166; const OUTDENT:usize=167; const H1:usize=170; const TABLE:usize=180; const ENCODING:usize=200; const EOL:usize=210; const RECENT:usize=300;
#[repr(C)]
#[derive(Clone, Copy)]
struct Point {x:i32,y:i32}
#[repr(C)] #[derive(Clone, Copy)] struct Rect {left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)] struct Msg { hwnd:H,message:u32,wparam:W,lparam:L,time:u32,pt:Point,private:u32 }
#[repr(C)] struct WndClass {style:u32,proc:Option<unsafe extern "system" fn(H,u32,W,L)->R>,cls_extra:i32,wnd_extra:i32,instance:H,icon:H,cursor:H,background:H,menu:*const u16,class:*const u16}
#[repr(C)] struct InitControls {size:u32,icc:u32}
#[repr(C)] struct Notify {hwnd:H,id:W,code:u32}
#[repr(C)] struct Accel {flags:u8,key:u16,cmd:u16}
#[repr(C)] struct TextLength {flags:u32,codepage:u32}
#[repr(C)] struct GetText {cb:u32,flags:u32,codepage:u32,default_char:*const u8,used_default:*mut i32}
#[repr(C)] struct CharFormat {size:u32,mask:u32,effects:u32,height:i32,offset:i32,color:u32,charset:u8,pitch:u8,face:[u16;32]}
#[link(name="user32")] extern "system" {
 fn RegisterClassW(c:*const WndClass)->u16; fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,param:H)->H;
 fn DefWindowProcW(h:H,m:u32,w:W,l:L)->R; fn ShowWindow(h:H,cmd:i32)->i32; fn UpdateWindow(h:H)->i32; fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32; fn TranslateMessage(m:*const Msg)->i32; fn DispatchMessageW(m:*const Msg)->R; fn PostQuitMessage(n:i32); fn DestroyWindow(h:H)->i32;
 fn SendMessageW(h:H,m:u32,w:W,l:L)->R; fn SetWindowTextW(h:H,t:*const u16)->i32; fn GetWindowTextW(h:H,t:*mut u16,n:i32)->i32; fn GetWindowTextLengthW(h:H)->i32; fn MoveWindow(h:H,x:i32,y:i32,w:i32,hg:i32,repaint:i32)->i32; fn GetClientRect(h:H,r:*mut Rect)->i32; fn SetFocus(h:H)->H; fn GetFocus()->H; fn InvalidateRect(h:H,r:*const Rect,erase:i32)->i32; fn FillRect(dc:H,r:*const Rect,brush:H)->i32;
 fn LoadCursorW(inst:H,name:*const u16)->H; fn LoadIconW(inst:H,name:*const u16)->H; fn CreateMenu()->H; fn CreatePopupMenu()->H; fn AppendMenuW(menu:H,flags:u32,id:W,text:*const u16)->i32; fn SetMenu(h:H,m:H)->i32; fn GetMenu(h:H)->H; fn DestroyMenu(h:H)->i32; fn DrawMenuBar(h:H)->i32;
 fn SetTimer(h:H,id:W,ms:u32,callback:H)->W; fn KillTimer(h:H,id:W)->i32; fn CreateAcceleratorTableW(a:*const Accel,n:i32)->H; fn TranslateAcceleratorW(h:H,a:H,m:*mut Msg)->i32; fn DestroyAcceleratorTable(h:H)->i32; fn MessageBoxW(h:H,text:*const u16,title:*const u16,typ:u32)->i32;
}
#[link(name="kernel32")] extern "system" {fn GetModuleHandleW(n:*const u16)->H; fn LoadLibraryW(n:*const u16)->H; fn CreateMutexW(attributes:H,owner:i32,name:*const u16)->H; fn GetLastError()->u32; fn CloseHandle(h:H)->i32;}
#[link(name="comctl32")] extern "system" {fn InitCommonControlsEx(c:*const InitControls)->i32;}
#[link(name="gdi32")] extern "system" {fn CreateFontW(h:i32,w:i32,e:i32,o:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->H; fn DeleteObject(o:H)->i32; fn GetStockObject(i:i32)->H; fn SetTextColor(dc:H,c:u32)->u32; fn SetBkColor(dc:H,c:u32)->u32; fn CreateSolidBrush(c:u32)->H;}
#[link(name="shell32")] extern "system" {fn DragAcceptFiles(h:H,accept:i32);fn DragQueryFileW(h:H,i:u32,buf:*mut u16,n:u32)->u32;fn DragFinish(h:H);fn ShellExecuteW(h:H,op:*const u16,file:*const u16,params:*const u16,dir:*const u16,show:i32)->H;}
#[link(name="dwmapi")] extern "system" {fn DwmSetWindowAttribute(h:H,a:u32,p:*const c_void,n:u32)->i32;}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
fn rgb(r:u32,g:u32,b:u32)->u32{r|(g<<8)|(b<<16)}
fn tr(da:bool,en:&'static str,dk:&'static str)->&'static str{if da{dk}else{en}}
fn path()->PathBuf {std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(||PathBuf::from(".")).join("WindowsLiteApps").join("Notepad10").join("session.json")}
#[derive(Serialize,Deserialize)] #[serde(default)] struct Settings {danish:bool,dark:bool,wrap:bool,status:bool,#[serde(deserialize_with="deserialize_font")] font:i32,mono:bool,restore:bool}
fn deserialize_font<'de,D:serde::Deserializer<'de>>(d:D)->Result<i32,D::Error>{let n=f64::deserialize(d)?;Ok((n.round() as i32).clamp(8,48))}
impl Default for Settings {fn default()->Self{Self{danish:false,dark:false,wrap:false,status:true,font:16,mono:true,restore:false}}}
#[derive(Default,Serialize,Deserialize)] #[serde(default)] struct Session {settings:Settings,docs:Vec<Document>,active:usize,recent:Vec<PathBuf>,next:u64}
struct App {h:H,editor:H,query:H,replacement:H,find_buttons:Vec<H>,font:H,ui_font:H,brush:H,s:Session,session_path:PathBuf,persistent:bool,find_mode:u8,query_action:usize,edited:bool,loading:bool,closing:bool,scheduled:bool}
// Raw pointer to the one UI-thread-owned state; synchronous child messages use try_borrow_mut.
thread_local!{
 static APP:RefCell<Option<Box<App>>>=const{RefCell::new(None)};
 static PENDING_PAINT:Cell<bool>=const{Cell::new(false)};
 static PENDING_CLOSE:Cell<bool>=const{Cell::new(false)};
}
// rfd already uses raw-window-handle; owning the picker prevents editing the
// application while a synchronous file dialog is open.
struct DialogParent(H);
impl HasWindowHandle for DialogParent {
 fn window_handle(&self)->Result<WindowHandle<'_>,HandleError>{
   let hwnd=NonZeroIsize::new(self.0 as isize).ok_or(HandleError::Unavailable)?;
   Ok(unsafe{WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(hwnd)))})
 }
}
impl HasDisplayHandle for DialogParent {
 fn display_handle(&self)->Result<DisplayHandle<'_>,HandleError>{
   Ok(unsafe{DisplayHandle::borrow_raw(RawDisplayHandle::Windows(WindowsDisplayHandle::new()))})
 }
}
unsafe fn text(h:H)->String{let n=GetWindowTextLengthW(h).max(0) as usize;let mut v=vec![0u16;n+1];let got=GetWindowTextW(h,v.as_mut_ptr(),v.len() as i32).max(0) as usize;String::from_utf16_lossy(&v[..got]).replace("\r\n","\n").replace('\r',"\n")}
unsafe fn editor_len(h:H)->usize{let req=TextLength{flags:8,codepage:1200};send(h,WM_USER+95,&req as *const _ as W,0).max(0) as usize}
unsafe fn editor_text(h:H)->String{let n=editor_len(h);let mut buf=vec![0u16;n+1];let req=GetText{cb:((n+1)*2).min(u32::MAX as usize) as u32,flags:0,codepage:1200,default_char:ptr::null(),used_default:ptr::null_mut()};let got=send(h,WM_USER+94,&req as *const _ as W,buf.as_mut_ptr() as L).max(0) as usize;String::from_utf16_lossy(&buf[..got.min(n)]).replace("\r\n","\n").replace('\r',"\n")}
unsafe fn set(h:H,s:&str){SetWindowTextW(h,wide(s).as_ptr());}
unsafe fn child(h:H,class:&str,label:&str,style:u32,id:usize)->H{CreateWindowExW(0,wide(class).as_ptr(),wide(label).as_ptr(),WS_CHILD|WS_VISIBLE|style,0,0,10,10,h,id as H,GetModuleHandleW(ptr::null()),NIL)}
unsafe fn send(h:H,m:u32,w:W,l:L)->R{SendMessageW(h,m,w,l)}
unsafe fn info(h:H,s:&str){MessageBoxW(h,wide(s).as_ptr(),wide("Notepad Lite 10").as_ptr(),0x30);}
unsafe fn menu_item(m:H,id:usize,s:&str){AppendMenuW(m,0,id,wide(s).as_ptr());}
unsafe fn sub(m:H,s:&str)->H{let p=CreatePopupMenu();AppendMenuW(m,0x10,p as usize,wide(s).as_ptr());p}
unsafe fn check_item(m:H,id:usize,s:&str,b:bool){AppendMenuW(m,if b{8}else{0},id,wide(s).as_ptr());}
fn selection_chars(s:&str,n:usize)->usize{let mut units=0;let mut chars=0;for c in s.chars(){if units+c.len_utf16()>n{break;}units+=c.len_utf16();chars+=1;}chars}
fn selection_units(s:&str,n:usize)->usize{s.chars().take(n).map(char::len_utf16).sum()}
impl App {
 fn new(h:H,persistent:bool)->Self {
    let p=path();
    let mut s:Session=std::fs::read(&p).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default();
    if !persistent || !s.settings.restore { s.docs.clear(); s.active=0; }
    if !persistent { s.settings.restore=false; }
    s.next=s.next.max(s.docs.iter().map(|d|d.id).max().unwrap_or(0)+1);
    if s.docs.is_empty(){s.docs.push(Document::new(s.next,false));s.next+=1;}
    s.active=s.active.min(s.docs.len()-1);s.settings.font=s.settings.font.clamp(8,48);
    Self{h,editor:NIL,query:NIL,replacement:NIL,find_buttons:vec![],font:NIL,ui_font:NIL,brush:NIL,s,session_path:p,persistent,find_mode:0,query_action:FIND,edited:false,loading:false,closing:false,scheduled:false}
 }
 fn da(&self)->bool{self.s.settings.danish}
 fn doc(&self)->&Document{&self.s.docs[self.s.active]}
 fn doc_mut(&mut self)->&mut Document{&mut self.s.docs[self.s.active]}
 unsafe fn create(&mut self)->bool {
 self.editor=child(self.h,"RICHEDIT50W","",WS_TABSTOP|WS_VSCROLL|WS_HSCROLL|4|0x40|0x80|0x100|0x1000,ID_EDITOR);
 self.query=child(self.h,"EDIT","",WS_TABSTOP|0x80|0x800000,ID_QUERY);self.replacement=child(self.h,"EDIT","",WS_TABSTOP|0x80|0x800000,ID_REPLACE);
 if self.editor.is_null()||self.query.is_null()||self.replacement.is_null(){return false;}send(self.editor,EM_SETTEXTMODE,1|8|32,0);send(self.editor,EM_EXLIMITTEXT,0,0x7ffffffe);send(self.editor,EM_SETUNDOLIMIT,64,0);send(self.editor,EM_SETEVENTMASK,0,1|0x80000);
 for (id,label) in [(PREV,"↑"),(NEXT,"↓"),(REPLACE_ONE,"Replace"),(REPLACE_ALL,"All"),(HIDE_FIND,"×")] {self.find_buttons.push(child(self.h,"BUTTON",label,WS_TABSTOP,id));}
 if self.find_buttons.iter().any(|h|h.is_null()){return false;}let f=GetStockObject(17);for h in self.find_buttons.iter().chain([self.query,self.replacement].iter()){send(*h,WM_SETFONT,f as usize,1);}
 self.load();self.apply_style();self.menus();self.layout();DragAcceptFiles(self.h,1);SetFocus(self.editor);true}
 unsafe fn menus(&self){shell::rebuild_menu(self);self.layout();}
 unsafe fn layout(&self) {
    if self.editor.is_null() {return;}
    let mut r:Rect=std::mem::zeroed();GetClientRect(self.h,&mut r);
    let w=r.right.max(1);let h=r.bottom.max(1);let z=|v|shell::scale(self.h,v);
    let find=self.find_mode!=0;let replace=self.find_mode==2;
    ShowWindow(self.query,if find{8}else{0});ShowWindow(self.replacement,if replace{8}else{0});
    let qw=(w-z(175)).clamp(z(95),z(350));
    MoveWindow(self.query,z(8),z(9),qw,z(25),1);
    MoveWindow(self.replacement,z(8),z(39),qw,z(25),1);
    for (i,b) in self.find_buttons.iter().enumerate(){
       let visible=find&&match i{0=>self.query_action==FIND,2|3=>replace,_=>true};
       ShowWindow(*b,if visible{8}else{0});
       let (bx,by,bw)=match i{0=>(qw+z(12),9,36),1=>(qw+z(52),9,36),
       2=>(qw+z(12),39,80),3=>(qw+z(96),39,55),_=>(qw+z(100),9,36)};
       MoveWindow(*b,bx,z(by),z(bw),z(25),1);
    }
    set(self.find_buttons[1],if self.query_action==FIND{"↓"}else{"OK"});
    set(self.find_buttons[2],tr(self.da(),"Replace","Erstat"));
    set(self.find_buttons[3],tr(self.da(),"All","Alle"));
    let cue=match self.query_action{
      GO=>tr(self.da(),"Line number","Linjenummer"),TABLE=>tr(self.da(),"Columns x rows (e.g. 3x3)","Kolonner x rækker (fx 3x3)"),
      LINK=>"URL",_=>tr(self.da(),"Find text","Find tekst")};
    send(self.query,0x1501,1,wide(cue).as_ptr() as L);
    send(self.replacement,0x1501,1,wide(tr(self.da(),"Replacement","Erstatning")).as_ptr() as L);
    let top=z(if replace{70}else if find{40}else{shell::ACCENT_HEIGHT});
    let bottom=if self.s.settings.status{z(shell::STATUS_HEIGHT)}else{0};
    let eh=(h-top-bottom).max(1);
    MoveWindow(self.editor,0,top,w,eh,1);
    // A small document inset is intentional; keep the rest of the window clear.
    let mut er:Rect=std::mem::zeroed();GetClientRect(self.editor,&mut er);let margin=Rect{left:z(5),top:z(5),right:(er.right-z(5)).max(z(6)),bottom:(er.bottom-z(3)).max(z(6))};
    send(self.editor,0xb3,0,&margin as *const _ as L);
    InvalidateRect(self.h,ptr::null(),1);
 }
 unsafe fn apply_style(&mut self){let prior_loading=self.loading;self.loading=true;let dark=self.s.settings.dark;let d:i32=if dark{1}else{0};if DwmSetWindowAttribute(self.h,20,&d as *const _ as *const c_void,4)<0{DwmSetWindowAttribute(self.h,19,&d as *const _ as *const c_void,4);}let bg=if dark{rgb(40,40,40)}else{rgb(255,255,255)};let fg=if dark{rgb(235,235,235)}else{rgb(24,24,24)};if !self.brush.is_null(){DeleteObject(self.brush);}self.brush=CreateSolidBrush(bg);send(self.editor,EM_SETBKGNDCOLOR,0,bg as L);let ui_old=self.ui_font;self.ui_font=CreateFontW(-shell::scale(self.h,13),0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());if !self.ui_font.is_null(){for h in self.find_buttons.iter().chain([self.query,self.replacement].iter()){send(*h,WM_SETFONT,self.ui_font as usize,1);}}if !ui_old.is_null(){DeleteObject(ui_old);}let old=self.font;self.font=CreateFontW(-shell::scale(self.h,self.s.settings.font),0,0,0,400,0,0,0,1,0,0,5,0,wide(if self.s.settings.mono{"Consolas"}else{"Segoe UI"}).as_ptr());send(self.editor,WM_SETFONT,self.font as usize,1);if !old.is_null(){DeleteObject(old);}let mut cf:CharFormat=std::mem::zeroed();cf.size=std::mem::size_of::<CharFormat>() as u32;cf.mask=0x40000000;cf.color=fg;send(self.editor,EM_SETCHARFORMAT,4,&cf as *const _ as L);send(self.editor,EM_SETCHARFORMAT,0,&cf as *const _ as L);send(self.editor,EM_SETTARGETDEVICE,0,if self.s.settings.wrap{0}else{1});InvalidateRect(self.h,ptr::null(),1);shell::invalidate_bottom(self.h);self.loading=prior_loading;}
 unsafe fn update_title(&self){
    let dirty=self.edited||self.doc().dirty();
    let mark=if dirty{"*"}else{""};
    set(self.h,&format!("{mark}{} | Notepad Lite 10",self.doc().name(self.da())));
 }
 unsafe fn load(&mut self){self.loading=true;self.find_mode=0;self.query_action=FIND;let readonly=self.doc().binary_preview;send(self.editor,0xcf,0,0);let s=self.doc().text.clone();set(self.editor,&s.replace('\n',"\r\n"));send(self.editor,EM_EMPTYUNDOBUFFER,0,0);let (a,b)=self.doc().selection;send(self.editor,EM_SETSEL,selection_units(&s,a),selection_units(&s,b) as L);send(self.editor,0xcf,readonly as W,0);self.edited=false;self.loading=false;self.update_title();self.status();}
 unsafe fn selection(&self)->(usize,usize){let mut range=[0i32;2];send(self.editor,WM_USER+52,0,range.as_mut_ptr() as L);(range[0].max(0) as usize,range[1].max(0) as usize)}
 unsafe fn sync(&mut self){if self.edited{let t=editor_text(self.editor);self.doc_mut().text=t;self.edited=false;self.update_title();}let (a,b)=self.selection();let d=self.doc_mut();d.selection=(selection_chars(&d.text,a),selection_chars(&d.text,b));}
 unsafe fn status(&self){shell::invalidate_bottom(self.h);}
 unsafe fn schedule(&mut self){if !self.scheduled{self.scheduled=SetTimer(self.h,1,2000,NIL)!=0;}}
 unsafe fn snapshot(&mut self)->bool{self.sync();if !self.persistent{return true;}let result=(||->Result<(),String>{if let Some(p)=self.session_path.parent(){std::fs::create_dir_all(p).map_err(|e|e.to_string())?;}let tmp=self.session_path.with_extension("tmp");let f=std::fs::File::create(&tmp).map_err(|e|e.to_string())?;let mut writer=std::io::BufWriter::new(f);if self.s.settings.restore{serde_json::to_writer(&mut writer,&self.s).map_err(|e|e.to_string())?;}else{#[derive(Serialize)] struct WithoutDocs<'a>{settings:&'a Settings,docs:[u8;0],active:usize,recent:&'a [PathBuf],next:u64}serde_json::to_writer(&mut writer,&WithoutDocs{settings:&self.s.settings,docs:[],active:0,recent:&self.s.recent,next:self.s.next}).map_err(|e|e.to_string())?;}use std::io::Write;writer.flush().map_err(|e|e.to_string())?;drop(writer);std::fs::rename(tmp,&self.session_path).map_err(|e|e.to_string())?;Ok(())})();if let Err(e)=result{info(self.h,&format!("Session: {e}"));false}else{true}}

 unsafe fn new_doc(&mut self,md:bool){self.sync();let id=self.s.next;self.s.next+=1;self.s.docs.push(Document::new(id,md));self.s.active=self.s.docs.len()-1;self.load();self.menus();self.schedule();SetFocus(self.editor);}
 unsafe fn open_path(&mut self,p:PathBuf){self.sync();if let Some(i)=self.s.docs.iter().position(|d|d.path.as_ref()==Some(&p)){self.s.active=i;self.load();self.menus();self.schedule();SetFocus(self.editor);return;}match open_document(p.clone(),self.s.next){Ok(d)=>{self.s.next+=1;if self.doc().path.is_none()&&self.doc().text.is_empty()&&!self.doc().dirty(){let i=self.s.active;self.s.docs[i]=d;}else{self.s.docs.push(d);self.s.active=self.s.docs.len()-1;}self.recent(p);self.load();self.menus();self.schedule();SetFocus(self.editor);},Err(e)=>info(self.h,&e)}}
 fn recent(&mut self,p:PathBuf){self.s.recent.retain(|v|v!=&p);self.s.recent.insert(0,p);self.s.recent.truncate(20);}
 unsafe fn save(&mut self,i:usize,force:bool)->bool{self.sync();let d=&self.s.docs[i];if d.binary_preview{info(self.h,tr(self.da(),"Binary previews cannot be saved.","Binære visninger kan ikke gemmes."));return false;}let p=if force||d.path.is_none(){rfd::FileDialog::new().set_parent(&DialogParent(self.h)).set_title(tr(self.da(),"Save as","Gem som")).add_filter(tr(self.da(),"All files","Alle filer"),&["*"]).set_file_name(d.path.as_ref().and_then(|p|p.file_name()).and_then(|p|p.to_str()).unwrap_or(if d.markdown{"Untitled.md"}else{"Untitled.txt"})).save_file()}else{d.path.clone()};let Some(p)=p else{return false;};if self.s.docs.iter().enumerate().any(|(j,d)|j!=i&&d.path.as_ref()==Some(&p)){info(self.h,tr(self.da(),"File is already open in another document.","Filen er allerede åben i et andet dokument."));return false;}match encode(&d.text,d.encoding,d.eol).and_then(|b|std::fs::write(&p,b).map_err(|e|e.to_string())){Ok(())=>{let d=&mut self.s.docs[i];d.path=Some(p.clone());d.mark_saved();self.recent(p);self.update_title();self.menus();self.schedule();true},Err(e)=>{info(self.h,&e);false}}}
 unsafe fn confirm(&mut self,i:usize)->bool{self.sync();if !self.s.docs[i].dirty(){return true;}let s=format!("{} {}?",tr(self.da(),"Save changes to","Gem ændringer i"),self.s.docs[i].name(self.da()));match MessageBoxW(self.h,wide(&s).as_ptr(),wide("Notepad Lite 10").as_ptr(),3|0x30){6=>self.save(i,false),7=>true,_=>false}}
 unsafe fn close_document(&mut self){let i=self.s.active;if !self.confirm(i){return;}self.s.docs.remove(i);if self.s.docs.is_empty(){let id=self.s.next;self.s.next+=1;self.s.docs.push(Document::new(id,false));}self.s.active=i.min(self.s.docs.len()-1);self.load();self.menus();self.schedule();SetFocus(self.editor);}
 unsafe fn exit(&mut self){if self.closing{return;}self.sync();if !self.s.settings.restore{for i in 0..self.s.docs.len(){if !self.confirm(i){return;}}}if !self.snapshot()&&self.s.settings.restore{return;}self.closing=true;DestroyWindow(self.h);}
 unsafe fn replace_selection(&mut self,s:&str){if self.doc().binary_preview{return;}send(self.editor,EM_REPLACESEL,1,wide(&s.replace('\n',"\r\n")).as_ptr() as L);self.changed();}
 unsafe fn changed(&mut self){if self.loading||self.doc().binary_preview{return;}let first=!self.edited;self.edited=true;if first{self.update_title();}self.status();self.schedule();}
 unsafe fn select_chars(&self,a:usize,b:usize){let d=self.doc();send(self.editor,EM_SETSEL,selection_units(&d.text,a),selection_units(&d.text,b) as L);send(self.editor,0xb7,0,0);SetFocus(self.editor);}
 unsafe fn find(&mut self,back:bool){self.sync();let q=text(self.query);if q.is_empty(){self.command(FIND);return;}let d=self.doc();let (a,b)=ordered(d.selection);if let Some((a,b))=crate::core::find(&d.text,&q,if back{a}else{b},back,false){self.select_chars(a,b);}else{info(self.h,tr(self.da(),"No matches found","Ingen resultater"));}}
 unsafe fn prompt(&mut self,action:usize){self.find_mode=1;self.query_action=action;set(self.query,match action{TABLE=>"3x3",GO=>"1",LINK=>"https://",_=>""});self.layout();SetFocus(self.query);send(self.query,EM_SETSEL,0,-1);}
 unsafe fn format(&mut self,action:usize){self.sync();let mut d=self.doc().clone();let old=d.text.clone();match action{BOLD=>d.wrap("**","**","text"),ITALIC=>d.wrap("*","*","text"),STRIKE=>d.wrap("~~","~~","text"),BULLET=>d.lines("- ",false),NUMBERED=>d.lines("",true),INDENT=>d.indent(true),OUTDENT=>d.indent(false),H1..=176=>d.lines(["# ","## ","### ","#### ","##### ","###### ",""][action-H1],false),CLEAR=>{let t=clear_formatting(d.selected());d.edit(&t);},_=>{}}if d.text!=old{self.doc_mut().markdown=true;self.replace_document(&old,&d.text,d.selection);}self.menus();}
 unsafe fn replace_document(&mut self,old:&str,new:&str,sel:(usize,usize)){// Only replace the differing span, preserving RichEdit's native undo.
 let mut prefix=0;for (a,b) in old.chars().zip(new.chars()){if a!=b{break;}prefix+=1;}let a=byte_at(old,prefix);let b=byte_at(new,prefix);let mut suffix=0;for (x,y) in old[a..].chars().rev().zip(new[b..].chars().rev()){if x!=y{break;}suffix+=1;}let oe=old.chars().count()-suffix;let ne=new.chars().count()-suffix;send(self.editor,EM_SETSEL,selection_units(old,prefix),selection_units(old,oe) as L);self.replace_selection(&new[b..byte_at(new,ne)]);self.sync();self.select_chars(sel.0,sel.1);self.status();}
 unsafe fn submit_query(&mut self){if self.doc().binary_preview&&matches!(self.query_action,TABLE|LINK){self.find_mode=0;self.query_action=FIND;self.layout();SetFocus(self.editor);return;}let value=text(self.query);match self.query_action{GO=>{self.sync();if let Ok(n)=value.parse::<usize>(){let i=self.doc().text.split('\n').take(n.saturating_sub(1)).map(|l|l.chars().count()+1).sum::<usize>().min(self.doc().text.chars().count());self.select_chars(i,i);}},TABLE=>{if let Some((c,r))=value.to_lowercase().split_once('x'){if let (Ok(c),Ok(r))=(c.trim().parse(),r.trim().parse()){self.doc_mut().markdown=true;self.replace_selection(&table(c,r));}}},LINK=>{self.sync();let label=self.doc().selected().to_owned();self.doc_mut().markdown=true;self.replace_selection(&format!("[{}]({})",if label.is_empty(){&value}else{&label},value));},_=>{self.find(false);return;}}self.find_mode=0;self.query_action=FIND;self.menus();SetFocus(self.editor);}
 unsafe fn command(&mut self,id:usize){if self.doc().binary_preview&&matches!(id,UNDO|REDO|CUT|PASTE|DELETE|REPLACE|REPLACE_ONE|REPLACE_ALL|DATE|LINK|TABLE|BOLD|ITALIC|STRIKE|BULLET|NUMBERED|INDENT|OUTDENT|CLEAR|MD|H1..=176|ENCODING..=204|EOL..=212|500..=524){return;}match id{
 500..=524=>{let n=id-500;self.doc_mut().markdown=true;self.replace_selection(&table(n%5+1,n/5+1));self.status();SetFocus(self.editor);},
 NEW=>self.new_doc(false),NEW_MD=>self.new_doc(true),NEW_WIN=>{if let Err(e)=std::env::current_exe().and_then(|p|std::process::Command::new(p).arg("--new-window").spawn()){info(self.h,&e.to_string());}},OPEN=>{if let Some(ps)=rfd::FileDialog::new().set_parent(&DialogParent(self.h)).set_title(tr(self.da(),"Open","Åbn")).add_filter(tr(self.da(),"All files","Alle filer"),&["*"]).add_filter(tr(self.da(),"Text documents","Tekstdokumenter"),&["txt"]).pick_files(){for p in ps{self.open_path(p);}}},SAVE=>{self.save(self.s.active,false);},SAVE_AS=>{self.save(self.s.active,true);},SAVE_ALL=>{for i in 0..self.s.docs.len(){if !self.s.docs[i].binary_preview&&(self.s.docs[i].dirty()||i==self.s.active){if !self.save(i,false){break;}}}},CLOSE=>self.close_document(),EXIT=>self.exit(),PRINT|PAGE=>{self.sync();if let Err(e)=printing::print_document(&self.doc().text,id==PAGE,self.s.settings.font as f32){info(self.h,&e);}},
 UNDO|REDO|CUT|COPY|PASTE|DELETE|SELECT_ALL=>{let m=match id{UNDO=>0xc7,REDO=>EM_REDO,CUT=>0x300,COPY=>0x301,PASTE=>0x302,DELETE=>0x303,_=>EM_SETSEL};send(self.editor,m,0,if id==SELECT_ALL{-1}else{0});if matches!(id,UNDO|REDO|CUT|PASTE|DELETE){self.changed();}SetFocus(self.editor);},FIND=>{self.sync();let selected=self.doc().selected().to_owned();if !selected.is_empty()&&!selected.contains('\n'){set(self.query,&selected);}self.find_mode=1;self.query_action=FIND;self.layout();SetFocus(self.query);send(self.query,EM_SETSEL,0,-1);},NEXT=>{if self.query_action!=FIND{self.submit_query();}else{self.find(false);}},PREV=>self.find(true),REPLACE=>{self.sync();let selected=self.doc().selected().to_owned();if !selected.is_empty()&&!selected.contains('\n'){set(self.query,&selected);}self.find_mode=2;self.query_action=FIND;self.layout();SetFocus(self.query);send(self.query,EM_SETSEL,0,-1);},REPLACE_ONE=>{self.sync();let q=text(self.query);if !q.is_empty()&&self.doc().selected().to_lowercase()==q.to_lowercase(){self.replace_selection(&text(self.replacement));}self.find(false);},REPLACE_ALL=>{self.sync();let q=text(self.query);if !q.is_empty(){let old=self.doc().text.clone();let new=crate::core::replace_insensitive(&old,&q,&text(self.replacement));if new!=old{self.replace_document(&old,&new,(0,0));}}},HIDE_FIND=>{self.find_mode=0;self.query_action=FIND;self.layout();SetFocus(self.editor);},GO|LINK|TABLE=>self.prompt(id),DATE=>self.replace_selection(&chrono::Local::now().format("%H:%M %d/%m/%Y").to_string()),BING=>{self.sync();let q=self.doc().selected();if !q.is_empty(){let enc=q.bytes().map(|b|if b.is_ascii_alphanumeric(){(b as char).to_string()}else{format!("%{b:02X}")}).collect::<String>();ShellExecuteW(self.h,wide("open").as_ptr(),wide(&format!("https://www.bing.com/search?q={enc}")).as_ptr(),ptr::null(),ptr::null(),1);}},
 BOLD|ITALIC|STRIKE|BULLET|NUMBERED|INDENT|OUTDENT|CLEAR|H1..=176=>self.format(id),ZOOM_IN|ZOOM_OUT|ZOOM_RESET=>{self.s.settings.font=match id{ZOOM_IN=>(self.s.settings.font+2).min(48),ZOOM_OUT=>(self.s.settings.font-2).max(8),_=>16};self.apply_style();self.status();self.schedule();},DARK|LANG|RESTORE|MONO|WRAP|STATUS|MD=>{match id{DARK=>self.s.settings.dark=!self.s.settings.dark,LANG=>self.s.settings.danish=!self.s.settings.danish,RESTORE=>self.s.settings.restore=self.persistent&&!self.s.settings.restore,MONO=>self.s.settings.mono=!self.s.settings.mono,WRAP=>self.s.settings.wrap=!self.s.settings.wrap,STATUS=>self.s.settings.status=!self.s.settings.status,MD=>{let b=self.doc().markdown;self.doc_mut().markdown=!b;},_=>{}}if matches!(id,DARK|MONO|WRAP){self.apply_style();}self.menus();self.update_title();self.status();self.schedule();},ENCODING..=204=>{self.doc_mut().encoding=[Encoding::Utf8,Encoding::Utf8Bom,Encoding::Utf16Le,Encoding::Utf16Be,Encoding::Windows1252][id-ENCODING];self.update_title();self.status();self.menus();self.schedule();},EOL..=212=>{self.doc_mut().eol=[Eol::CrLf,Eol::Lf,Eol::Cr][id-EOL];self.update_title();self.status();self.menus();self.schedule();},RECENT..=319=>{if let Some(p)=self.s.recent.get(id-RECENT).cloned(){self.open_path(p);}},
 shell::DOCUMENT_FIRST..=shell::DOCUMENT_LAST=>{
    let i=id-shell::DOCUMENT_FIRST;
    if i<self.s.docs.len()&&i!=self.s.active{self.sync();self.s.active=i;self.load();self.menus();self.schedule();SetFocus(self.editor);}
 },
 shell::ABOUT=>{MessageBoxW(self.h,wide(&format!("Notepad Lite 10 {}\n\nWindows Lite Apps by Simonfas\nNative Rust / Win32 text editor",env!("CARGO_PKG_VERSION"))).as_ptr(),wide("Notepad Lite 10").as_ptr(),0x40);},
 shell::HELP=>{MessageBoxW(self.h,wide(tr(self.da(),"Ctrl+N: New document\nCtrl+Shift+N: New window\nCtrl+O: Open\nCtrl+S: Save\nCtrl+F: Find\nCtrl+H: Replace\nCtrl+G: Go to line\nCtrl+W: Close document\nCtrl+Plus/Minus: Zoom\nCtrl+0: Reset zoom\nUse the Documents menu to switch between open files.","Ctrl+N: Nyt dokument\nCtrl+Shift+N: Nyt vindue\nCtrl+O: Åbn\nCtrl+S: Gem\nCtrl+F: Find\nCtrl+H: Erstat\nCtrl+G: Gå til linje\nCtrl+W: Luk dokument\nCtrl+Plus/Minus: Zoom\nCtrl+0: Nulstil zoom\nBrug menuen Dokumenter til at skifte mellem åbne filer.")).as_ptr(),wide("Notepad Lite 10").as_ptr(),0x40);},_=>{}}}
}
unsafe extern "system" fn wnd(h:H,m:u32,w:W,l:L)->R{
 if m==WM_DESTROY{PostQuitMessage(0);return 0;}
 if m==WM_CREATE{return 0;}
 if m==0x24{shell::min_size(h,l);return 0;}
 let result=APP.with(|cell|{
    let Ok(mut slot)=cell.try_borrow_mut() else{
       if m==0x000f{PENDING_PAINT.with(|v|v.set(true));}
       if m==WM_CLOSE{PENDING_CLOSE.with(|v|v.set(true));return Some(0);}
       return None;
    };
    let a=slot.as_mut()?;
    match m{
      WM_SIZE=>{if w!=1{a.layout();a.status();}Some(0)},
      WM_SETFOCUS=>{SetFocus(a.editor);Some(0)},
      WM_CLOSE=>{a.exit();Some(0)},
      WM_COMMAND=>{let id=w&0xffff;let code=w>>16;if id==ID_EDITOR&&code==0x300{a.changed();}else if id>=100{a.command(id);}Some(0)},
      WM_NOTIFY=>{if l==0{return None;}let n=&*(l as *const Notify);if n.id==ID_EDITOR&&n.code==0x702{a.status();}Some(0)},
      WM_TIMER=>{if w==1{KillTimer(h,1);a.scheduled=false;a.snapshot();a.update_title();}Some(0)},
      WM_DROPFILES=>{
        let drop=w as H;let n=DragQueryFileW(drop,u32::MAX,ptr::null_mut(),0);
        for i in 0..n{let len=DragQueryFileW(drop,i,ptr::null_mut(),0);let mut buf=vec![0u16;len as usize+1];
        DragQueryFileW(drop,i,buf.as_mut_ptr(),len+1);use std::os::windows::ffi::OsStringExt;
        a.open_path(PathBuf::from(std::ffi::OsString::from_wide(&buf[..len as usize])));}DragFinish(drop);Some(0)},
      0x000f=>{shell::paint(a);Some(0)},
      0x02e0=>{shell::dpi_changed(h,l);a.apply_style();a.layout();Some(0)},
      0x14=>{if !a.brush.is_null(){let mut r:Rect=std::mem::zeroed();GetClientRect(h,&mut r);FillRect(w as H,&r,a.brush);Some(1)}else{None}},
      0x138|0x133=>{if a.s.settings.dark&&!a.brush.is_null(){SetTextColor(w as H,rgb(235,235,235));SetBkColor(w as H,rgb(40,40,40));Some(a.brush as R)}else{None}},
      _=>None
    }
 });
 result.unwrap_or_else(||DefWindowProcW(h,m,w,l))
}
pub fn run(){unsafe{
 shell::init();
 // Only one primary instance writes the shared recovery session. Secondary windows
 // start empty, keep independent documents and ask before discarding unsaved edits.
 let requested_independent=std::env::args_os().any(|v|v=="--new-window");
 let mut mutex=if requested_independent{NIL}else{CreateMutexW(NIL,0,wide("Local\\WindowsLiteApps.NotepadLite10.Session").as_ptr())};
 let persistent=!mutex.is_null()&&GetLastError()!=183;
 if !persistent&&!mutex.is_null(){CloseHandle(mutex);mutex=NIL;}
 let instance=GetModuleHandleW(ptr::null());
 if LoadLibraryW(wide("Msftedit.dll").as_ptr()).is_null(){info(NIL,"Could not load Windows RichEdit.");if !mutex.is_null(){CloseHandle(mutex);}return;}
 InitCommonControlsEx(&InitControls{size:8,icc:8});
 let class=wide("WindowsLiteAppsNotepadLite10");
 let wc=WndClass{style:3,proc:Some(wnd),cls_extra:0,wnd_extra:0,instance,icon:LoadIconW(instance,1usize as *const u16),cursor:LoadCursorW(NIL,32512usize as *const u16),background:NIL,menu:ptr::null(),class:class.as_ptr()};
 if RegisterClassW(&wc)==0{if !mutex.is_null(){CloseHandle(mutex);}return;}
 // WS_OVERLAPPEDWINDOW + WS_CLIPCHILDREN: caption buttons, system menu,
 // resize, minimize/maximize, keyboard move/size, snap and Alt+Tab are OS-owned.
 let h=CreateWindowExW(0,class.as_ptr(),wide("Notepad Lite 10").as_ptr(),0x02cf0000,0x80000000u32 as i32,0x80000000u32 as i32,1080,700,NIL,NIL,instance,NIL);
 if h.is_null(){if !mutex.is_null(){CloseHandle(mutex);}return;}
 let mut a=Box::new(App::new(h,persistent));
 if !a.create(){info(h,"Could not initialize editor.");DestroyWindow(h);if !mutex.is_null(){CloseHandle(mutex);}return;}
 for p in std::env::args_os().skip(1).filter(|v|v!="--new-window"){a.open_path(PathBuf::from(p));}
 APP.with(|s|*s.borrow_mut()=Some(a));
 ShowWindow(h,5);UpdateWindow(h);
 APP.with(|s|{if let Some(a)=s.borrow().as_ref(){SetFocus(a.editor);}});
 let mut shortcuts=vec![];
 for (flags,key,id) in [
 (9,b'N' as u16,NEW),(13,b'N' as u16,NEW_WIN),(9,b'O' as u16,OPEN),
 (9,b'S' as u16,SAVE),(13,b'S' as u16,SAVE_AS),(25,b'S' as u16,SAVE_ALL),
 (9,b'W' as u16,CLOSE),(13,b'W' as u16,EXIT),(9,b'F' as u16,FIND),
 (9,b'H' as u16,REPLACE),(9,b'G' as u16,GO),(9,b'P' as u16,PRINT),(9,b'E' as u16,BING),
 (1,0x72,NEXT),(5,0x72,PREV),(1,0x74,DATE),(1,0x70,shell::HELP),
 (9,0x6b,ZOOM_IN),(9,0xbb,ZOOM_IN),(13,0xbb,ZOOM_IN),(9,0x6d,ZOOM_OUT),(9,0xbd,ZOOM_OUT),(9,b'0' as u16,ZOOM_RESET)
 ]{shortcuts.push(Accel{flags,key,cmd:id as u16});}
 let accel=CreateAcceleratorTableW(shortcuts.as_ptr(),shortcuts.len() as i32);
 let mut msg:Msg=std::mem::zeroed();
 while GetMessageW(&mut msg,NIL,0,0)>0{
   let query_focused=APP.with(|s|s.borrow().as_ref().is_some_and(|a|GetFocus()==a.query||GetFocus()==a.replacement));
   if msg.message==0x100&&query_focused&&matches!(msg.wparam,13|27){
     APP.with(|s|{if let Some(a)=s.borrow_mut().as_mut(){if msg.wparam==27{a.command(HIDE_FIND);}else if GetFocus()==a.replacement{a.command(REPLACE_ONE);}else{a.submit_query();}}});
   } else if accel.is_null()||TranslateAcceleratorW(h,accel,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}
   if PENDING_PAINT.with(|v|v.replace(false)){InvalidateRect(h,ptr::null(),1);}
   if PENDING_CLOSE.with(|v|v.replace(false)){send(h,WM_CLOSE,0,0);}
 }
 if !accel.is_null(){DestroyAcceleratorTable(accel);}
 APP.with(|s|{if let Some(a)=s.borrow_mut().take(){if !a.font.is_null(){DeleteObject(a.font);}if !a.ui_font.is_null(){DeleteObject(a.ui_font);}if !a.brush.is_null(){DeleteObject(a.brush);}}});
 if !mutex.is_null(){CloseHandle(mutex);}
}}
#[cfg(test)] mod tests{use super::*;#[test]fn classic_defaults(){let s=Settings::default();assert!(!s.dark&&!s.danish&&!s.wrap&&!s.restore&&s.mono&&s.status);assert_eq!(s.font,16);}#[test]fn utf16_positions(){let s="a😀\nø";assert_eq!(selection_units(s,2),3);assert_eq!(selection_chars(s,3),2);assert_eq!(selection_chars(s,4),3);}}
