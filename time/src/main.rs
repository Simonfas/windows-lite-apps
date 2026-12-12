#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
mod core;
#[cfg(windows)] mod win;
#[cfg(windows)] mod app;
#[cfg(windows)] mod cities;
#[cfg(windows)] mod ui;
#[cfg(any(windows,test))] mod icons;
#[cfg(windows)] mod map;
#[cfg(not(windows))] fn main(){eprintln!("Time is a native Windows app. Run cargo test to test the timing engine.");}
#[cfg(windows)] mod desktop {
use crate::{app::*,ui::*,win::*};
use std::{cell::{Cell,RefCell},time::{Duration,Instant}};
thread_local!{static STATE:RefCell<Option<(App,Renderer)>>=const{RefCell::new(None)};}
thread_local!{static SMALL_ICON:Cell<H>=const{Cell::new(NULL)};}
const TRAY:u32=0x8001;const EXIT:u32=0x8002;
fn with<R>(f:impl FnOnce(&mut App,&mut Renderer)->R)->Option<R>{STATE.with(|s|{let mut b=s.try_borrow_mut().ok()?;let(a,r)=b.as_mut()?;Some(f(a,r))})}
unsafe fn app_icon()->H{let icon=LoadIconW(GetModuleHandleW(std::ptr::null()),101usize as *const u16);if icon.is_null(){LoadIconW(NULL,32512usize as *const u16)}else{icon}}
unsafe fn small_icon()->H{SMALL_ICON.with(|cache|{let old=cache.get();if !old.is_null(){return old}let icon=LoadImageW(GetModuleHandleW(std::ptr::null()),101usize as *const u16,1,GetSystemMetrics(49),GetSystemMetrics(50),0);if icon.is_null(){app_icon()}else{cache.set(icon);icon}})}
unsafe fn tray(h:H,add:bool)->bool{let mut n:Notify=std::mem::zeroed();n.size=std::mem::size_of::<Notify>()as u32;n.hwnd=h;n.id=1;n.flags=1|2|4;n.callback=TRAY;n.icon=small_icon();copy_wide(&mut n.tip,"Time");Shell_NotifyIconW(if add{0}else{2},&mut n)!=0}
unsafe fn title_theme(h:H,light:bool){let dark=(!light)as i32;let _=DwmSetWindowAttribute(h,20,&dark,4);}
unsafe fn schedule(h:H,a:&mut App){let visible=IsWindowVisible(h)!=0&&IsIconic(h)==0;let fast=visible&&a.page==Page::Stopwatch&&a.watch.start.is_some()&&a.modal.is_none()&&a.notices.is_empty();let needed=a.timers.iter().any(|t|t.clock.started.is_some())||a.focus.started.is_some()||a.alarms.iter().any(|t|t.enabled||t.snooze.is_some())||!a.notices.is_empty()||(visible&&a.page==Page::World);let ms=if fast{33}else if needed{1000}else{0};if a.interval!=ms{KillTimer(h,1);if ms!=0{SetTimer(h,1,ms,NULL);}a.interval=ms;}}
unsafe fn refresh(h:H){with(|a,_|{title_theme(h,a.light);schedule(h,a);});invalidate(h);}
unsafe fn show(h:H){ShowWindow(h,if IsIconic(h)!=0{9}else{5});SetForegroundWindow(h);refresh(h);}
unsafe fn invoke(h:H,act:Action){with(|a,_|a.action(act,h));refresh(h);}
unsafe fn exit(h:H){with(|a,_|{a.save();if a.tray_ready{tray(h,false);a.tray_ready=false;}});DestroyWindow(h);}
unsafe fn popup(h:H){let da=with(|a,_|a.da).unwrap_or(false);let menu=CreatePopupMenu();let open=wide(if da{"Åbn Time"}else{"Open Time"});let close=wide(if da{"Afslut Time"}else{"Exit Time"});AppendMenuW(menu,0,1,open.as_ptr());AppendMenuW(menu,0,2,close.as_ptr());let mut p=Point::default();GetCursorPos(&mut p);SetForegroundWindow(h);let cmd=TrackPopupMenu(menu,0x100|2,p.x,p.y,0,h,std::ptr::null());DestroyMenu(menu);match cmd{1=>show(h),2=>exit(h),_=>{}}}
unsafe fn paste(h:H){if OpenClipboard(h)==0{return}let mem=GetClipboardData(13);if !mem.is_null(){let p=GlobalLock(mem) as *const u16;if !p.is_null(){let max=(GlobalSize(mem)/2).min(4096);let s=std::slice::from_raw_parts(p,max);let s=from_wide(s);with(|a,_|a.paste_text(&s));GlobalUnlock(mem);}}CloseClipboard();invalidate(h);}
#[link(name="user32")]extern "system"{fn OpenClipboard(h:H)->i32;fn CloseClipboard()->i32;fn GetClipboardData(f:u32)->H;}
#[link(name="kernel32")]extern "system"{fn GlobalLock(h:H)->H;fn GlobalUnlock(h:H)->i32;fn GlobalSize(h:H)->usize;}
unsafe extern "system" fn wnd(h:H,m:u32,w:W,l:L)->L{match m{
 0x0001=>{SendMessageW(h,0x0080,0,small_icon() as L);with(|a,_|{a.tray_ready=tray(h,true);title_theme(h,a.light);});0},
 0x000F=>{if with(|a,r|paint(a,r,h)).is_none(){let mut p:Paint=std::mem::zeroed();BeginPaint(h,&mut p);EndPaint(h,&p);}0},
 0x0014=>1,
 0x0005|0x0018=>{with(|a,_|schedule(h,a));invalidate(h);0},
 0x0024=>{let mm=&mut*(l as *mut MinMax);let dpi=GetDpiForWindow(h).max(96)as i32;mm.min_track.x=720*dpi/96;mm.min_track.y=590*dpi/96;0},
 0x02E0=>{let r=*(l as *const Rect);SetWindowPos(h,NULL,r.left,r.top,r.w(),r.h(),0x14);invalidate(h);0},
 0x0201=>{let x=(l as u16)as i16 as i32;let y=((l>>16)as u16)as i16 as i32;let act=with(|a,_|{a.selected=None;a.hits.iter().rev().find(|(r,_)|r.contains(x,y)).map(|(_,a)|*a)}).flatten();if let Some(act)=act{invoke(h,act);}0},
 0x020A=>{let delta=((w>>16)as u16)as i16 as i32;with(|a,_|{if a.notices.is_empty(){if a.modal.as_ref().is_some_and(|m|matches!(m.kind,Edit::City)){a.change_city_page(if delta>0{-1}else{1});}else if a.modal.is_none(){a.scroll=(a.scroll-delta*3/4).clamp(0,a.max_scroll);a.selected=None;}}});invalidate(h);0},
 0x0100=>{let key=w as u32;let ctrl=GetKeyState(0x11)<0;let shift=GetKeyState(0x10)<0;if ctrl&&key==0x56{paste(h);return 0;}let act=with(|a,_|{if key==13{a.city_search();}if ctrl&&key==0x41{if let Some(m)=&mut a.modal{m.select_all=true;}return None}if (key==0x26||key==0x28)&&a.notices.is_empty(){if let Some(m)=&a.modal{if matches!(m.kind,Edit::Timer(_))&&m.active>0{return Some(Action::TimerStep(m.active,if key==0x26{1}else{-1}));}}}if key==9{if a.notices.is_empty(){if let Some(m)=&mut a.modal{if m.fields.len()>1{m.active=if shift{(m.active+m.fields.len()-1)%m.fields.len()}else{(m.active+1)%m.fields.len()};m.select_all=true;a.selected=None;return None;}}}let n=a.hits.len();if n>0{a.selected=Some(match a.selected{Some(i) if shift=>(i+n-1)%n,Some(i)=>(i+1)%n,None if shift=>n-1,None=>0});}return None;}if key==27{return if !a.notices.is_empty(){Some(Action::NoticeDismiss)}else if a.modal.is_some(){Some(Action::Cancel)}else if a.compact{Some(Action::Back)}else{None}}if key==13||key==32&&a.modal.is_none(){if let Some(i)=a.selected{return a.hits.get(i).map(|(_,a)|*a);}if key==13{if !a.notices.is_empty(){return Some(Action::NoticeDismiss)}if let Some(m)=&a.modal{if matches!(m.kind,Edit::City){let i=a.city_page*6;return a.city_results.get(i).map(|_|Action::CityPick(i));}return Some(Action::Save);}}else if a.page==Page::Stopwatch{return Some(Action::WatchToggle)}else if a.page==Page::Focus{return Some(Action::FocusStart)}}if a.modal.is_none()&&a.notices.is_empty(){match key{0x21=>a.scroll=(a.scroll-350).max(0),0x22=>a.scroll=(a.scroll+350).min(a.max_scroll),0x26=>a.scroll=(a.scroll-45).max(0),0x28=>a.scroll=(a.scroll+45).min(a.max_scroll),_=>{}}}None}).flatten();if let Some(act)=act{invoke(h,act);}else{invalidate(h);}0},
 0x0102=>{if let Some(c)=char::from_u32(w as u32){with(|a,_|{if a.notices.is_empty(){a.input(c);}});invalidate(h);}0},
 0x0113=>{let visible=IsWindowVisible(h)!=0&&IsIconic(h)==0;let (fresh,redraw,beep)=with(|a,_|{let now=Instant::now();let fresh=a.tick(now);let beep=a.sound&&!a.notices.is_empty()&&a.last_notice.map_or(true,|t|now.saturating_duration_since(t)>=Duration::from_secs(8));if beep{a.last_notice=Some(now);}let redraw=visible&&(a.notices.is_empty()&&a.modal.is_none()&&match a.page{Page::Stopwatch=>a.watch.start.is_some(),Page::Timers=>a.timers.iter().any(|t|t.clock.started.is_some()),Page::Focus=>a.focus.started.is_some(),Page::World=>{let s=serial(local())/60;let c=a.last_second!=s;a.last_second=s;c},_=>false});schedule(h,a);(fresh,redraw,beep)}).unwrap_or((false,false,false));if beep{MessageBeep(0x40);}if fresh{show(h);}else if redraw{invalidate(h);}0},
 0x0010=>{let hide=with(|a,_|a.tray&&a.tray_ready&&a.active()).unwrap_or(false);if hide{ShowWindow(h,0);with(|a,_|schedule(h,a));}else{exit(h);}0},
 TRAY=>{match l as u32{0x0202|0x0203=>show(h),0x0205=>popup(h),_=>{}}0},EXIT=>{exit(h);0},
 0x0016=>{if w!=0{with(|a,_|a.save());}0},
 0x0002=>{KillTimer(h,1);with(|a,_|{if a.tray_ready{tray(h,false);a.tray_ready=false;}});PostQuitMessage(0);0},
 _=>DefWindowProcW(h,m,w,l)}}
pub fn run(){unsafe{let mutex=CreateMutexW(NULL,1,wide("Local\\TimeLite-1").as_ptr());if mutex.is_null(){return}if GetLastError()==183{MessageBoxW(NULL,wide("Time is already running. Check the system tray.").as_ptr(),wide("Time").as_ptr(),0x40);CloseHandle(mutex);return}SetProcessDpiAwarenessContext(-4isize as H);let i=GetModuleHandleW(std::ptr::null());let class=wide("TimeLiteNativeWindow");let wc=WndClass{style:0,proc:Some(wnd),cls:0,wnd:0,instance:i,icon:app_icon(),cursor:LoadCursorW(NULL,32512usize as *const u16),background:NULL,menu:std::ptr::null(),name:class.as_ptr()};if RegisterClassW(&wc)==0{CloseHandle(mutex);return}STATE.with(|s|*s.borrow_mut()=Some((App::new(),Renderer::new())));let h=CreateWindowExW(0,class.as_ptr(),wide("Time").as_ptr(),0x00CF0000,0x80000000u32 as i32,0x80000000u32 as i32,1080,760,NULL,NULL,i,NULL);if !h.is_null(){ShowWindow(h,5);UpdateWindow(h);refresh(h);let mut m:Msg=std::mem::zeroed();while GetMessageW(&mut m,NULL,0,0)>0{TranslateMessage(&m);DispatchMessageW(&m);}}STATE.with(|s|{s.borrow_mut().take();});SMALL_ICON.with(|cache|{let icon=cache.replace(NULL);if !icon.is_null(){DestroyIcon(icon);}});CloseHandle(mutex);}}
}
#[cfg(windows)] fn main(){desktop::run();}
