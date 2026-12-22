use crate::{core,vlc::Player,win::*};
use std::{cell::{Cell,RefCell},path::PathBuf,ptr,time::{Instant,SystemTime,UNIX_EPOCH}};
const BG:u32=0x221b18; const BAR:u32=0x201e1d; const FG:u32=0xf5f5f5; const MUTED:u32=0xb3b3b3; const ACCENT:u32=0x388bff;
const STYLE:u32=0x06cf0000; // WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS
const TIMER:usize=1;
const FULLSCREEN_TIMER:usize=2;
const FULLSCREEN_POLL_MS:u32=100;
const FULLSCREEN_IDLE_MS:u128=3000;
const WM_LAYOUT:u32=0x8001; // coalesced layout request
#[derive(Clone,Copy,Debug,PartialEq,Eq)] enum ModeCommand { Full, Mini, Restore }
const SWP_FRAMECHANGED:u32=0x0020;
const SWP_NOZORDER:u32=0x0004;
const SWP_NOACTIVATE:u32=0x0010;
const SWP_NOMOVE:u32=0x0002;
const SWP_NOSIZE:u32=0x0001;
const WM_VIDEO_DBLCLICK:u32=0x8002;
#[derive(Copy,Clone,Debug,PartialEq,Eq)] enum Action{Open,Queue,Shuffle,Prev,Back,Play,Forward,Next,Repeat,Subs,Volume,Full,Mini,More}
#[derive(Clone,Copy)] struct Button{action:Action,r:Rect}
struct Layout { top:Rect, body:Rect, bar:Rect, seek:Rect, buttons:Vec<Button> }
impl Layout{fn new(r:Rect,d:u32,full:bool,mini:bool,hidden:bool)->Self{let s=|v:i32|v*d as i32/96;let w=r.w();let h=r.h();
 if full&&hidden{return Self{top:Rect::new(0,0,w,0),body:Rect::new(0,0,w,h),bar:Rect::new(0,h,w,h),seek:Rect::new(0,h,0,h),buttons:vec![]}}let th=if full||mini{0}else{s(42)};let bh=if mini{s(74)}else{s(108)};let top=Rect::new(0,0,w,th);let bar=Rect::new(0,(h-bh).max(th),w,h);let body=Rect::new(0,th,w,bar.top);let seek=Rect::new(s(78),bar.top+s(16),(w-s(78)).max(s(79)),bar.top+s(38));let mut buttons=vec![];if th>0{buttons.push(Button{action:Action::Open,r:Rect::new(s(8),0,s(150),th)});buttons.push(Button{action:Action::Queue,r:Rect::new(s(155),0,s(255),th)});}
 let center=w/2;let step=if mini{s(35)}else{s(44)};let cy=bar.top+if mini{s(55)}else{s(76)};
 let center_actions=if mini{vec![Action::Prev,Action::Play,Action::Next]}else{vec![Action::Shuffle,Action::Prev,Action::Back,Action::Play,Action::Forward,Action::Next,Action::Repeat]};let half=(center_actions.len()/2) as i32;
 for (i,a) in center_actions.into_iter().enumerate(){let cx=center+(i as i32-half)*step;let width=if a==Action::Play{s(44)}else{step-s(4)};buttons.push(Button{action:a,r:Rect::new(cx-width/2,cy-s(21),cx+width/2,cy+s(21))});}
 let end_actions=if mini{vec![Action::Mini,Action::More]}else{vec![Action::Subs,Action::Volume,Action::Full,Action::Mini,Action::More]};let count=end_actions.len() as i32;let st=if mini{s(32)}else{s(36)};for (i,a) in end_actions.into_iter().enumerate(){let cx=w-s(22)-(count-1-i as i32)*st;buttons.push(Button{action:a,r:Rect::new(cx-st/2,cy-s(18),cx+st/2,cy+s(18))});}Self{top,body,bar,seek,buttons}}
 fn hit(&self,x:i32,y:i32)->Option<Action>{self.buttons.iter().find(|b|b.r.contains(x,y)).map(|b|b.action)} }
struct App { hwnd:H, video:H, player:Option<Player>, queue:Vec<PathBuf>, index:usize, title:String, artist:String, status:String, time:i64,duration:i64,state:i32,video_visible:bool, shuffle:bool,repeat:bool,volume:i32,saved_volume:i32,rate:f32,eq:Option<u32>,hover:Option<Action>,mode_press:Option<Action>,drag:bool,fraction:f32,full:bool,mini:bool,placement:Option<Placement>,old_style:isize, timer_ms:u32,metadata_ticks:u32, compat:bool, resume:Option<(i64,bool)>, controls_hidden:bool, fullscreen_timer:bool, last_pointer:Option<(i32,i32)>, last_activity:Instant }
thread_local!{static APP:RefCell<Option<App>>=const{RefCell::new(None)};static LAYOUT_PENDING:Cell<bool>=const{Cell::new(false)};static MODE_PENDING:Cell<Option<ModeCommand>>=const{Cell::new(None)};static WINDOW_MODE:Cell<u8>=const{Cell::new(0)};static CURSOR_HIDDEN:Cell<bool>=const{Cell::new(false)};}
fn mode_exits(cmd:ModeCommand,full:bool,mini:bool)->bool{matches!(cmd,ModeCommand::Restore)||(cmd==ModeCommand::Full&&full)||(cmd==ModeCommand::Mini&&mini)}
fn request_mode(mode:ModeCommand){MODE_PENDING.with(|p|p.set(Some(mode)));}
fn request_layout(){LAYOUT_PENDING.with(|p|p.set(true));}
fn mode_log(msg:&str){use std::io::Write;let path=std::env::temp_dir().join(format!("MediaPlayerLite-window-{}.log",std::process::id()));if let Ok(mut f)=std::fs::OpenOptions::new().create(true).append(true).open(path){let _=writeln!(f,"{:?} {msg}",SystemTime::now());}}
impl App {
 fn new(hwnd:H,video:H)->Self{Self{hwnd,video,player:None,queue:vec![],index:0,title:String::new(),artist:String::new(),status:String::new(),time:0,duration:0,state:0,video_visible:false,shuffle:false,repeat:false,volume:100,saved_volume:100,rate:1.0,eq:None,hover:None,mode_press:None,drag:false,fraction:0.0,full:false,mini:false,placement:None,old_style:0,timer_ms:0,metadata_ticks:0,compat:false,resume:None,controls_hidden:false,fullscreen_timer:false,last_pointer:None,last_activity:Instant::now()}}
 unsafe fn layout(&self)->Layout{Layout::new(client(self.hwnd),GetDpiForWindow(self.hwnd).max(96),self.full,self.mini,self.controls_hidden)}
 unsafe fn repaint(&self){InvalidateRect(self.hwnd,ptr::null(),0);}
 unsafe fn bottom(&self){if self.controls_hidden{return}let l=self.layout();InvalidateRect(self.hwnd,&l.bar,0);}
 unsafe fn timer(&mut self,ms:u32){if self.timer_ms==ms{return}if self.timer_ms!=0{KillTimer(self.hwnd,TIMER);}self.timer_ms=if ms!=0&&SetTimer(self.hwnd,TIMER,ms,NULL)!=0{ms}else{0};}
 // Fullscreen input monitoring is independent of playback (including pause).
 // The renderer owns child windows, so use screen coordinates rather than
 // relying on WM_MOUSEMOVE reaching the main Win32 message queue.
 unsafe fn pointer_in_player(&self,p:Point)->bool{
  let target=WindowFromPoint(p);
  !target.is_null()&&(target==self.hwnd||IsChild(self.hwnd,target)!=0)
 }
 unsafe fn reveal_controls(&mut self){
  self.last_activity=Instant::now();
  if !self.controls_hidden{return}
  self.controls_hidden=false;CURSOR_HIDDEN.with(|v|v.set(false));
  // Restore the standard cursor before handing control to another window.
  SetCursor(LoadCursorW(NULL,32512usize as *const u16));
  request_layout();
 }
 unsafe fn fullscreen_watch(&mut self,on:bool){
  self.reveal_controls();self.last_pointer=None;
  if self.fullscreen_timer{KillTimer(self.hwnd,FULLSCREEN_TIMER);self.fullscreen_timer=false;}
  if on{self.fullscreen_timer=SetTimer(self.hwnd,FULLSCREEN_TIMER,FULLSCREEN_POLL_MS,NULL)!=0;}
 }
 unsafe fn fullscreen_tick(&mut self){
  if !self.full||!self.fullscreen_timer{return}
  let mut p=Point::default();
  if GetCursorPos(&mut p)==0||GetForegroundWindow()!=self.hwnd||IsIconic(self.hwnd)!=0||!self.pointer_in_player(p){
   self.last_pointer=None;self.reveal_controls();return
  }
  let pos=(p.x,p.y);let moved=self.last_pointer!=Some(pos);self.last_pointer=Some(pos);
  let interacting=self.drag||self.mode_press.is_some()||[1,2,4,5,6].iter().any(|k|GetAsyncKeyState(*k)<0);
  if moved||interacting{self.reveal_controls();return}
  if core::fullscreen_idle(self.last_activity.elapsed().as_millis(),FULLSCREEN_IDLE_MS){
   if !self.controls_hidden{
    self.controls_hidden=true;self.hover=None;CURSOR_HIDDEN.with(|v|v.set(true));
    // Defer renderer geometry changes until after the timer returns.
    request_layout();
   }
   // Reassert only while the pointer belongs to our foreground window.
   SetCursor(NULL);
  }
 }
 // The video host always covers the complete content area; VLC owns its
 // descendants and performs aspect-preserving centering within this HWND.
 unsafe fn sync_video_bounds(&self)->bool{
  if IsIconic(self.hwnd)!=0{return false}
  let l=self.layout();let target=l.body;
  if target.w()<=0||target.h()<=0{return false}
  let mut actual=Rect::default();if GetWindowRect(self.video,&mut actual)==0{return false}
  let mut origin=Point{x:actual.left,y:actual.top};if ScreenToClient(self.hwnd,&mut origin)==0{return false}
  if origin.x==target.left&&origin.y==target.top&&actual.w()==target.w()&&actual.h()==target.h(){return false}
  if SetWindowPos(self.video,NULL,target.left,target.top,target.w(),target.h(),0x14)==0{return false}
  // The renderer follows its parent HWND; do not call LibVLC while resizing.
  true
 }
 unsafe fn resize(&self){self.sync_video_bounds();self.repaint();}
 unsafe fn video(&mut self,on:bool){if on!=self.video_visible{self.video_visible=on;if on{self.sync_video_bounds();}ShowWindow(self.video,if on{8}else{0});self.repaint();}}
 unsafe fn open_files(&mut self,files:Vec<PathBuf>,append:bool){if files.is_empty(){return}let files:Vec<_>=files.into_iter().map(|p|if p.is_absolute(){p}else{std::env::current_dir().map(|d|d.join(&p)).unwrap_or(p)}).collect();if append&&!self.queue.is_empty(){self.queue.extend(files);return}self.queue=files;self.index=0;self.start();}
 unsafe fn start(&mut self){let Some(path)=self.queue.get(self.index).cloned()else{return};if self.player.is_none(){match Player::new(self.video,self.compat){Ok(p)=>self.player=Some(p),Err(e)=>{self.status=e.clone();self.state=7;self.video(false);self.repaint();message(self.hwnd,&e);return}}}self.time=0;self.duration=0;self.state=1;self.drag=false;self.title=path.file_stem().unwrap_or_default().to_string_lossy().into_owned();self.artist.clear();self.status="Opening media…".into();self.metadata_ticks=0;self.resume=None;self.sync_video_bounds();
 let audio=path.extension().and_then(|e|e.to_str()).map(|e|matches!(e.to_ascii_lowercase().as_str(),"mp3"|"wav"|"flac"|"aac"|"m4a"|"ogg"|"opus"|"wma"|"ac3"|"eac3"|"dts"|"aiff"|"mka")).unwrap_or(false);self.video(!audio);let result=self.player.as_ref().unwrap().open(&path);if let Err(e)=result{self.status=e;self.state=7;self.timer(0);self.video(false);self.repaint();return}let p=self.player.as_ref().unwrap();p.volume(self.volume);p.rate(self.rate);p.equalizer(self.eq);
 self.timer(250);self.repaint();}
 unsafe fn tick(&mut self){let Some(p)=self.player.as_ref()else{return};let state=p.state();let old=self.state;self.state=state;let time=p.time();let length=p.length();if time>=0{self.time=time}if length>0{self.duration=length}let video=p.has_video();
 if let Some((pos,paused))=self.resume{if state==3&&length>0{p.seek(pos);if paused{p.toggle();}self.resume=None;}else if state>=5{self.resume=None;}}
 if self.metadata_ticks<12&&(state==3||state==4){self.metadata_ticks+=1;if self.metadata_ticks==1||self.metadata_ticks==4||self.metadata_ticks==12{let title=p.meta(0);let artist=p.meta(1);if !title.is_empty(){self.title=title;}self.artist=artist;}}
 if state==6&&old!=6{self.time=self.duration;self.bottom();if self.queue.len()==1&&self.repeat{self.start();return}if self.advance(){return}}
 self.status=match state{1|2=>"Opening media…",7=>"Playback failed. Check the file or codec.",_=>""}.into();if state==3||state==4{if video||self.metadata_ticks>=4{self.video(video)}}else if state==5||state==6||state==7{self.video(false)};if state==6||state==7||state==5{self.timer(0)}else{self.timer(if state==4||IsIconic(self.hwnd)!=0{1000}else{250})}if self.sync_video_bounds()||old!=state{self.repaint()}else{self.bottom()}}
 unsafe fn advance(&mut self)->bool{let seed=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;if let Some(i)=core::next_index(self.index,self.queue.len(),self.repeat,self.shuffle,seed){self.index=i;self.start();true}else{false}}
 unsafe fn seek(&mut self,target:i64){if let Some(p)=&self.player{p.seek(target);self.time=target.clamp(0,self.duration.max(0));self.bottom()}}
 unsafe fn set_volume(&mut self,v:i32){self.volume=v.clamp(0,200);if self.volume>0{self.saved_volume=self.volume;}if let Some(p)=&self.player{p.volume(self.volume);}self.bottom()}
 unsafe fn point(&self)->Point{let mut p=Point::default();GetCursorPos(&mut p);p}
 unsafe fn action(&mut self,a:Action){match a{
 Action::Open=>{let files=choose(self.hwnd,false);self.open_files(files,false)},
 Action::Queue=>self.queue_menu(), Action::Shuffle=>{self.shuffle=!self.shuffle;self.bottom()}, Action::Repeat=>{self.repeat=!self.repeat;self.bottom()},
 Action::Prev=>{if self.time>3000{self.seek(0)}else if self.index>0{self.index-=1;self.start()}else if self.repeat&&!self.queue.is_empty(){self.index=self.queue.len()-1;self.start()}},
 Action::Next=>{self.advance();}, Action::Back=>self.seek(self.time-10000), Action::Forward=>self.seek(self.time+30000),
 Action::Play=>{if self.queue.is_empty(){self.action(Action::Open)}else if self.state==6||self.state==7||self.state==5||self.state==0{self.start()}else if let Some(p)=&self.player{p.toggle();self.timer(250);self.tick()}},
 Action::Subs=>self.track_menu(true), Action::Volume=>self.volume_menu(), Action::Full=>request_mode(ModeCommand::Full), Action::Mini=>request_mode(ModeCommand::Mini),Action::More=>self.more(),}}
 unsafe fn queue_menu(&mut self){let mut items=vec![(1,"Open files…".into()),(2,"Add to queue…".into()),(0,String::new())];for (i,p) in self.queue.iter().enumerate().take(200){items.push((100+i as u32,format!("{}{}",if i==self.index{"▶ "}else{""},p.file_name().unwrap_or_default().to_string_lossy())))}let id=menu(self.hwnd,&items,self.point());self.repaint();match id{1=>self.action(Action::Open),2=>{let files=choose(self.hwnd,false);self.open_files(files,true)},100..=299=>{self.index=(id-100) as usize;self.start()},_=>{}}}
 unsafe fn track_menu(&mut self,sub:bool){let mut items=vec![];if sub{items.push((1,"Open subtitle file…".into()));items.push((0,String::new()));}let tracks=self.player.as_ref().map(|p|p.tracks(sub)).unwrap_or_default();for (i,(_,name)) in tracks.iter().enumerate(){items.push((100+i as u32,name.clone()));}if tracks.is_empty(){items.push((2,"No tracks available".into()));}let id=menu(self.hwnd,&items,self.point());self.repaint();if id==1&&sub{let files=choose(self.hwnd,true);if let(Some(p),Some(file))=(&self.player,files.first()){if !p.add_sub(file){message(self.hwnd,"Could not load subtitles.")}}}else if id>=100{if let(Some(p),Some((id,_)))=(&self.player,tracks.get((id-100) as usize)){p.select_track(sub,*id)}}}
 unsafe fn volume_menu(&mut self){let mut items:Vec<(u32,String)>=vec![(1,(if self.volume==0{"Unmute"}else{"Mute"}).to_owned()),(0,String::new())];for (i,v) in [0,10,25,50,75,100,125,150,200].iter().enumerate(){items.push((100+i as u32,format!("{}{}%",if *v==self.volume{"✓ "}else{""},v)));}let id=menu(self.hwnd,&items,self.point());self.repaint();if id==1{self.set_volume(if self.volume==0{self.saved_volume}else{0})}else if (100..109).contains(&id){self.set_volume([0,10,25,50,75,100,125,150,200][(id-100) as usize])}}
 unsafe fn more(&mut self){let items=vec![(1,"Properties\tCtrl+I".into()),(2,"Equalizer presets\tCtrl+Shift+E".into()),(3,"Playback speed".into()),(4,"Audio tracks".into()),(5,"Subtitles".into()),(6,"Stop".into()),(0,String::new()),(7,"Open file\tCtrl+O".into()),(8,"Queue".into()),(10,"Video settings".into()),(9,"About".into())];let id=menu(self.hwnd,&items,self.point());self.repaint();match id{1=>self.properties(),2=>self.eq_menu(),3=>self.speed_menu(),4=>self.track_menu(false),5=>self.track_menu(true),6=>{if let Some(p)=&self.player{p.stop()}self.state=5;self.time=0;self.timer(0);self.video(false);self.repaint()},7=>self.action(Action::Open),8=>self.queue_menu(),10=>self.video_menu(),9=>message(self.hwnd,"Media Player Lite 1.0.6\nNative Rust / Win32 / LibVLC 3\nNo browser engine or managed UI runtime."),_=>{}}}
 unsafe fn video_menu(&mut self){
  let items=vec![(1,"Fit video to window".into()),(0,String::new()),(2,format!("{}Automatic renderer",if !self.compat{"✓ "}else{""})),(3,format!("{}Direct3D 9 (compatibility)",if self.compat{"✓ "}else{""})),(0,String::new()),(4,"Video layout diagnostics".into())];
  let id=menu(self.hwnd,&items,self.point());
  match id{1=>{self.resize();if let Some(p)=&self.player{p.fit();}},2|3=>{let compat=id==3;if self.compat!=compat{self.compat=compat;let active=matches!(self.state,1|2|3|4);let resume=(self.time,self.state==4);self.timer(0);drop(self.player.take());if active{self.start();if self.state!=7{self.resume=Some(resume);}}}},4=>self.video_diagnostics(),_=>{}}
  self.repaint();
 }
 unsafe fn video_diagnostics(&self){
  let l=self.layout();let host=client(self.video);let mut out=format!("DPI: {}\nRenderer: {}\nTarget video area: {} x {}\nVideo host: {} x {}\n",GetDpiForWindow(self.hwnd),if self.compat{"Direct3D 9"}else{"Automatic"},l.body.w(),l.body.h(),host.w(),host.h());
  if let Some(p)=&self.player{let(w,h)=p.size();out.push_str(&format!("Source video: {w} x {h}\n"));}
  // Read only: never resize VLC's internal windows ourselves.
  let mut child=GetWindow(self.video,5);let mut n=0;while !child.is_null()&&n<16{let mut r=Rect::default();GetWindowRect(child,&mut r);let mut o=Point{x:r.left,y:r.top};ScreenToClient(self.video,&mut o);out.push_str(&format!("Renderer child {}: {},{} / {} x {}\n",n+1,o.x,o.y,r.w(),r.h()));child=GetWindow(child,2);n+=1;}
  message(self.hwnd,&out);
 }
 unsafe fn speed_menu(&mut self){let rates:[f32;9]=[0.25,0.5,0.75,1.0,1.25,1.5,1.75,2.0,3.0];let items:Vec<_>=rates.iter().enumerate().map(|(i,r)|(100+i as u32,format!("{}{r}×",if *r==self.rate{"✓ "}else{""}))).collect();let id=menu(self.hwnd,&items,self.point());self.repaint();if let Some(r)=id.checked_sub(100).and_then(|i|rates.get(i as usize)){if self.player.as_ref().map_or(true,|p|p.rate(*r)){self.rate=*r}else{message(self.hwnd,"This media does not support the requested rate.")}}}
 unsafe fn eq_menu(&mut self){let Some(p)=&self.player else{message(self.hwnd,"Open media first.");return};let presets=p.presets();let mut items=vec![(1,"Off".into())];for(i,name)in presets.iter().enumerate(){items.push((100+i as u32,format!("{}{name}",if self.eq==Some(i as u32){"✓ "}else{""})))}let id=menu(self.hwnd,&items,self.point());self.repaint();if id==1{self.eq=None;p.equalizer(None)}else if id>=100&&((id-100) as usize)<presets.len(){self.eq=Some(id-100);p.equalizer(self.eq)}}
 unsafe fn properties(&self){let Some(path)=self.queue.get(self.index)else{message(self.hwnd,"No file selected.");return};let (w,h)=self.player.as_ref().map(|p|p.size()).unwrap_or_default();let bytes=std::fs::metadata(path).map(|m|m.len()).unwrap_or_default();message(self.hwnd,&format!("{}\n\nPath: {}\nSize: {:.2} MiB\nDuration: {}\nResolution: {} × {}\nArtist: {}\nAudio tracks: {}",self.title,path.display(),bytes as f64/1048576.0,core::clock(self.duration),w,h,self.artist,self.player.as_ref().map(|p|p.tracks(false).iter().filter(|(id,_)|*id>=0).count()).unwrap_or(0)))}
 // Capture the normal window before any style or placement change.
 unsafe fn save_placement(&mut self)->bool {
  let mut p:Placement=std::mem::zeroed();p.length=std::mem::size_of::<Placement>() as u32;
  if GetWindowPlacement(self.hwnd,&mut p)==0{return false}
  self.old_style=GetWindowLongPtrW(self.hwnd,-16);self.placement=Some(p);true
 }
 unsafe fn monitor(&self)->Option<MonitorInfo>{
  let mut m:MonitorInfo=std::mem::zeroed();m.size=std::mem::size_of::<MonitorInfo>() as u32;
  let monitor=MonitorFromWindow(self.hwnd,2);
  if monitor.is_null()||GetMonitorInfoW(monitor,&mut m)==0||m.monitor.w()<=0||m.monitor.h()<=0{return None}Some(m)
 }
 unsafe fn restore(&mut self)->bool {
  let Some(p)=self.placement.take()else{return false};
  let was_mini=self.mini;self.fullscreen_watch(false);self.full=false;self.mini=false;WINDOW_MODE.with(|m|m.set(0));
  // WS_MAXIMIZE/WS_MINIMIZE are state bits, restored by SetWindowPlacement.
  let normal_style=(self.old_style as u32 & !0x21000000) as isize;
  SetWindowLongPtrW(self.hwnd,-16,normal_style);
  let after=if was_mini{(-2isize) as H}else{NULL};
  let flags=SWP_NOMOVE|SWP_NOSIZE|SWP_FRAMECHANGED|SWP_NOACTIVATE|if was_mini{0}else{SWP_NOZORDER};
  let frame=SetWindowPos(self.hwnd,after,0,0,0,0,flags)!=0;
  let placed=SetWindowPlacement(self.hwnd,&p)!=0;
  mode_log(&format!("restore: frame={frame} placement={placed}"));request_layout();frame&&placed
 }
 unsafe fn change_mode(&mut self,cmd:ModeCommand){
  mode_log(&format!("begin {cmd:?}; full={} mini={}",self.full,self.mini));
  self.hover=None;self.mode_press=None;
  if self.drag{self.drag=false;ReleaseCapture();}
  let exit=mode_exits(cmd,self.full,self.mini);
  if exit{if self.full||self.mini{self.restore();}return}
  if (self.full||self.mini)&&!self.restore(){return}
  let Some(m)=self.monitor()else{mode_log("monitor unavailable");return};
  if !self.save_placement(){mode_log("GetWindowPlacement failed");return}
  // Leave maximized state before changing frame styles. Keep the same video
  // HWND and never stop, reopen, reparent or call the codec from this path.
  if IsZoomed(self.hwnd)!=0||IsIconic(self.hwnd)!=0{ShowWindow(self.hwnd,9);}
  if cmd==ModeCommand::Full{
   self.full=true;WINDOW_MODE.with(|v|v.set(1));
   let style=(self.old_style as u32 & !0x21cf0000)|0x96000000;
   mode_log("set fullscreen style");SetWindowLongPtrW(self.hwnd,-16,style as isize);
   let valid=(GetWindowLongPtrW(self.hwnd,-16) as u32&0x80cf0000)==0x80000000;
   mode_log(&format!("fullscreen style applied={valid}; resize top-level"));
   let ok=valid&&SetWindowPos(self.hwnd,NULL,m.monitor.left,m.monitor.top,m.monitor.w(),m.monitor.h(),SWP_FRAMECHANGED|SWP_NOZORDER|SWP_NOACTIVATE)!=0;
   if !ok{mode_log("fullscreen failed; restoring");self.restore();return}
  }else{
   self.mini=true;WINDOW_MODE.with(|v|v.set(2));
   let d=GetDpiForWindow(self.hwnd).max(96) as i32;
   let w=(440*d/96).min(m.work.w().max(1));let h=(300*d/96).min(m.work.h().max(1));
   if SetWindowPos(self.hwnd,(-1isize) as H,(m.work.right-w-20).max(m.work.left),(m.work.bottom-h-20).max(m.work.top),w,h,SWP_NOACTIVATE)==0{mode_log("mini failed; restoring");self.restore();return}
  }
  if self.full{self.fullscreen_watch(true);}
  mode_log("top-level transition complete; layout queued");request_layout();
 }
 unsafe fn key(&mut self,k:u32){if self.full{self.reveal_controls();}let ctrl=GetKeyState(17)<0;let shift=GetKeyState(16)<0;match (k,ctrl,shift){(79,true,_)=>self.action(Action::Open),(73,true,_)=>self.properties(),(69,true,true)=>self.eq_menu(),(32,false,_)=>self.action(Action::Play),(37,false,_)=>self.seek(self.time-10000),(39,false,_)=>self.seek(self.time+30000),(38,false,_)=>self.set_volume(self.volume+5),(40,false,_)=>self.set_volume(self.volume-5),(77,false,_)=>self.set_volume(if self.volume==0{self.saved_volume}else{0}),(70,false,_)|(122,_,_)=>request_mode(ModeCommand::Full),(27,_,_)=>request_mode(ModeCommand::Restore),(78,true,_)=>self.action(Action::Next),(80,true,_)=>self.action(Action::Prev),_=>{}}if self.full{self.reveal_controls();}}
}
unsafe fn fill(dc:H,r:Rect,c:u32){if r.w()<=0||r.h()<=0{return}let b=CreateSolidBrush(c);FillRect(dc,&r,b);DeleteObject(b);}
unsafe fn text(dc:H,r:Rect,s:&str,color:u32,size:i32,bold:bool,center:bool,d:u32){if r.w()<=0||r.h()<=0{return}let face=wide("Segoe UI");let font=CreateFontW(-size*d as i32/96,0,0,0,if bold{600}else{400},0,0,0,1,0,0,5,0,face.as_ptr());let old=SelectObject(dc,font);SetBkMode(dc,1);SetTextColor(dc,color);let mut r=r;DrawTextW(dc,wide(s).as_ptr(),-1,&mut r,0x8000|0x20|0x4|0x800|if center{1}else{0});SelectObject(dc,old);DeleteObject(font);}
unsafe fn ellipse(dc:H,r:Rect,inside:u32,edge:u32,width:i32){let brush=CreateSolidBrush(inside);let pen=CreatePen(0,width,edge);let b=SelectObject(dc,brush);let p=SelectObject(dc,pen);Ellipse(dc,r.left,r.top,r.right,r.bottom);SelectObject(dc,b);SelectObject(dc,p);DeleteObject(brush);DeleteObject(pen);}
unsafe fn line(dc:H,a:Point,b:Point,color:u32,width:i32){let pen=CreatePen(0,width,color);let old=SelectObject(dc,pen);MoveToEx(dc,a.x,a.y,ptr::null_mut());LineTo(dc,b.x,b.y);SelectObject(dc,old);DeleteObject(pen);}
unsafe fn rounded(dc:H,r:Rect,c:u32,edge:u32,radius:i32){let b=CreateSolidBrush(c);let p=CreatePen(0,1,edge);let ob=SelectObject(dc,b);let op=SelectObject(dc,p);RoundRect(dc,r.left,r.top,r.right,r.bottom,radius,radius);SelectObject(dc,ob);SelectObject(dc,op);DeleteObject(b);DeleteObject(p);}
unsafe fn triangle(dc:H,cx:i32,cy:i32,s:i32,dir:i32,color:u32){let b=CreateSolidBrush(color);let p=CreatePen(0,1,color);let ob=SelectObject(dc,b);let op=SelectObject(dc,p);let pts=[Point{x:cx-dir*s/2,y:cy-s},Point{x:cx-dir*s/2,y:cy+s},Point{x:cx+dir*s,y:cy}];Polygon(dc,pts.as_ptr(),3);SelectObject(dc,ob);SelectObject(dc,op);DeleteObject(b);DeleteObject(p);}
unsafe fn draw_button(dc:H,b:Button,a:&App,d:u32){let s=|v:i32|v*d as i32/96;let r=b.r;let cx=(r.left+r.right)/2;let cy=(r.top+r.bottom)/2;let active=(b.action==Action::Repeat&&a.repeat)||(b.action==Action::Shuffle&&a.shuffle);let color=if active{ACCENT}else{FG};if a.hover==Some(b.action){rounded(dc,r,0x373432,0x373432,s(8));}match b.action{
 Action::Play=>{let rad=s(22);ellipse(dc,Rect::new(cx-rad,cy-rad,cx+rad,cy+rad),0x302a2b,ACCENT,s(3));if a.state==3||a.state==2||a.state==1{fill(dc,Rect::new(cx-s(7),cy-s(9),cx-s(2),cy+s(9)),FG);fill(dc,Rect::new(cx+s(2),cy-s(9),cx+s(7),cy+s(9)),FG)}else{triangle(dc,cx,cy,s(10),1,FG)}},
 Action::Prev|Action::Next=>{let dir=if b.action==Action::Prev{-1}else{1};triangle(dc,cx-dir*s(2),cy,s(7),dir,color);fill(dc,Rect::new(cx+dir*s(10)-s(1),cy-s(8),cx+dir*s(10)+s(1),cy+s(8)),color);},
 Action::Open=>text(dc,r,"⌂  Open media",color,15,true,true,d), Action::Queue=>text(dc,r,"☷  Queue",color,15,false,true,d),
 Action::Back=>{text(dc,Rect::new(r.left,r.top,r.right,cy+s(2)),"↶",color,18,false,true,d);text(dc,Rect::new(r.left,cy-s(1),r.right,r.bottom),"10",color,10,false,true,d)},
 Action::Forward=>{text(dc,Rect::new(r.left,r.top,r.right,cy+s(2)),"↷",color,18,false,true,d);text(dc,Rect::new(r.left,cy-s(1),r.right,r.bottom),"30",color,10,false,true,d)},
 Action::Shuffle=>{line(dc,Point{x:cx-s(9),y:cy-s(5)},Point{x:cx+s(8),y:cy+s(5)},color,s(1));line(dc,Point{x:cx-s(9),y:cy+s(5)},Point{x:cx+s(8),y:cy-s(5)},color,s(1));for dy in [-5,5]{line(dc,Point{x:cx+s(8),y:cy+s(dy)},Point{x:cx+s(4),y:cy+s(dy-3)},color,s(1));}},
 Action::Repeat=>text(dc,r,"↻",color,23,false,true,d),Action::Subs=>{rounded(dc,Rect::new(cx-s(10),cy-s(7),cx+s(10),cy+s(7)),BAR,color,s(3));line(dc,Point{x:cx-s(6),y:cy+s(3)},Point{x:cx+s(6),y:cy+s(3)},color,1);},
 Action::Volume=>{fill(dc,Rect::new(cx-s(10),cy-s(4),cx-s(5),cy+s(4)),color);triangle(dc,cx-s(4),cy,s(7),-1,color);text(dc,Rect::new(cx-s(2),r.top,r.right,r.bottom),if a.volume==0{"×"}else{"))"},color,12,false,true,d)},
 Action::Full=>{if a.full{for (dx,dy) in [(-1,-1),(1,1)]{line(dc,Point{x:cx+dx*s(9),y:cy+dy*s(9)},Point{x:cx+dx*s(3),y:cy+dy*s(3)},color,1);line(dc,Point{x:cx+dx*s(3),y:cy+dy*s(3)},Point{x:cx+dx*s(9),y:cy+dy*s(3)},color,1);line(dc,Point{x:cx+dx*s(3),y:cy+dy*s(3)},Point{x:cx+dx*s(3),y:cy+dy*s(9)},color,1);}}else{for (dx,dy) in [(-1,-1),(1,1)]{line(dc,Point{x:cx+dx*s(3),y:cy+dy*s(3)},Point{x:cx+dx*s(9),y:cy+dy*s(9)},color,1);line(dc,Point{x:cx+dx*s(9),y:cy+dy*s(9)},Point{x:cx+dx*s(3),y:cy+dy*s(9)},color,1);line(dc,Point{x:cx+dx*s(9),y:cy+dy*s(9)},Point{x:cx+dx*s(9),y:cy+dy*s(3)},color,1);}}},
 Action::Mini=>{rounded(dc,Rect::new(cx-s(10),cy-s(8),cx+s(10),cy+s(8)),BAR,color,s(2));fill(dc,Rect::new(cx,cy,cx+s(8),cy+s(6)),color);},Action::More=>{for dx in [-6,0,6]{ellipse(dc,Rect::new(cx+s(dx)-s(1),cy-s(1),cx+s(dx)+s(2),cy+s(2)),color,color,1);}},}}
unsafe fn draw(a:&App,dc:H,dirty:Rect){let l=a.layout();let d=GetDpiForWindow(a.hwnd).max(96);let s=|v:i32|v*d as i32/96;let overlaps=|r:Rect|r.left<dirty.right&&r.right>dirty.left&&r.top<dirty.bottom&&r.bottom>dirty.top;
 if overlaps(l.body)&&a.video_visible{fill(dc,l.body,0);}
 if overlaps(l.body)&&!a.video_visible{fill(dc,l.body,BG);let h=l.body.h();for i in 0..24{let r=Rect::new(0,l.body.top+h*i/24,l.body.right,l.body.top+h*(i+1)/24);fill(dc,r,rgb(24+(i/6) as u8,31-(i/8) as u8,37+(i/5) as u8));}
 if a.queue.is_empty(){let mid=(l.body.top+l.body.bottom)/2;text(dc,Rect::new(0,mid-s(60),l.body.right,mid+s(10)),"♫",MUTED,48,false,true,d);text(dc,Rect::new(0,mid+s(16),l.body.right,mid+s(45)),"Open a media file or drag it here",FG,18,false,true,d);text(dc,Rect::new(0,mid+s(48),l.body.right,mid+s(74)),"Video, music, AC3 and more",MUTED,13,false,true,d);}else if !a.mini{let size=s(230).min(l.body.h()-s(26)).min(l.body.w()-s(26)).max(0);if size>10{let r=Rect::new(s(16),l.body.bottom-size-s(16),s(16)+size,l.body.bottom-s(16));rounded(dc,r,0x1e1e1d,0x383c40,s(8));text(dc,r,"♫",0xd0d0d0,(size*96/d as i32/2).max(12),false,true,d);}}}
 if overlaps(l.top){fill(dc,l.top,BAR);text(dc,Rect::new(s(275),0,l.top.right-s(12),l.top.bottom),"Media Player Lite",MUTED,13,false,false,d);}
 if l.bar.h()>0&&overlaps(l.bar){fill(dc,l.bar,if a.video_visible{0x151515}else{BAR});let cy=(l.seek.top+l.seek.bottom)/2;let frac=if a.drag{a.fraction}else if a.duration>0{(a.time as f32/a.duration as f32).clamp(0.0,1.0)}else{0.0};let x=l.seek.left+(l.seek.w() as f32*frac) as i32;let elapsed=if a.drag{(a.duration as f32*frac) as i64}else{a.time};text(dc,Rect::new(s(4),l.seek.top,s(74),l.seek.bottom),&core::clock(elapsed),FG,11,false,true,d);text(dc,Rect::new(l.seek.right+s(4),l.seek.top,l.bar.right-s(4),l.seek.bottom),&core::clock(a.duration),FG,11,false,true,d);fill(dc,Rect::new(l.seek.left,cy-s(2),l.seek.right,cy+s(2)),0x888888);fill(dc,Rect::new(l.seek.left,cy-s(2),x,cy+s(2)),ACCENT);ellipse(dc,Rect::new(x-s(7),cy-s(7),x+s(7),cy+s(7)),ACCENT,0x474747,s(3));if !a.mini{let right=(l.bar.right/2-s(175)).max(s(12));let title=if a.title.is_empty(){"No media selected"}else{&a.title};text(dc,Rect::new(s(15),l.bar.top+s(48),right,l.bar.top+s(79)),title,FG,16,true,false,d);let subtitle=if a.status.is_empty(){&a.artist}else{&a.status};text(dc,Rect::new(s(15),l.bar.top+s(79),right,l.bar.bottom-s(5)),subtitle,MUTED,12,false,false,d);}}
 for b in &l.buttons{if overlaps(b.r){draw_button(dc,*b,a,d);}}}
unsafe fn paint(h:H,a:&App){let mut ps:Paint=std::mem::zeroed();let dc=BeginPaint(h,&mut ps);let r=ps.rect;if !dc.is_null()&&r.w()>0&&r.h()>0{let mem=CreateCompatibleDC(dc);let bm=if mem.is_null(){NULL}else{CreateCompatibleBitmap(dc,r.w(),r.h())};if !mem.is_null()&&!bm.is_null(){let old=SelectObject(mem,bm);SetViewportOrgEx(mem,-r.left,-r.top,ptr::null_mut());draw(a,mem,r);SetViewportOrgEx(mem,0,0,ptr::null_mut());BitBlt(dc,r.left,r.top,r.w(),r.h(),mem,0,0,0x00cc0020);SelectObject(mem,old);DeleteObject(bm);DeleteDC(mem);}else{if !mem.is_null(){DeleteDC(mem);}draw(a,dc,r);}}EndPaint(h,&ps);}
#[repr(C)]struct MinMax{reserved:Point,max_size:Point,max_pos:Point,min_track:Point,max_track:Point}
#[repr(C)]struct TrackMouse{size:u32,flags:u32,hwnd:H,hover:u32}
#[link(name="user32")]extern "system"{fn TrackMouseEvent(t:*mut TrackMouse)->i32;}
unsafe extern "system" fn wnd(h:H,m:u32,w:W,l:L)->L{
 if m==0x14{return 1} // no background erase
 if m==0x20&&(l as u16)==1&&CURSOR_HIDDEN.with(|v|v.get()) {SetCursor(NULL);return 1}
 if m==2{PostQuitMessage(0);return 0}
 if m==0x24&&l!=0{let mode=WINDOW_MODE.with(|v|v.get());let p=&mut*(l as *mut MinMax);let d=GetDpiForWindow(h).max(96) as i32;if mode!=1{p.min_track.x=(if mode==2{380}else{830})*d/96;p.min_track.y=(if mode==2{220}else{360})*d/96;}return 0}
 if m==0x05||m==WM_LAYOUT{request_layout();return 0}
 APP.with(|cell|{let Ok(mut slot)=cell.try_borrow_mut()else{if m==0x47{request_layout();}if m==0x0f{let mut ps:Paint=std::mem::zeroed();BeginPaint(h,&mut ps);EndPaint(h,&ps);request_layout();return 0}return DefWindowProcW(h,m,w,l)};let Some(a)=slot.as_mut()else{return DefWindowProcW(h,m,w,l)};let x=(l as u16 as i16) as i32;let y=((l>>16) as u16 as i16) as i32;
 match m{0x001c=>{if w==0&&a.full{a.reveal_controls();a.last_pointer=None;}DefWindowProcW(h,m,w,l)},0x0f=>{paint(h,a);0},WM_VIDEO_DBLCLICK=>{request_mode(ModeCommand::Full);0},0x02e0=>{let r=*(l as *const Rect);SetWindowPos(h,NULL,r.left,r.top,r.w(),r.h(),0x14);request_layout();0},0x0113=>{if w==TIMER{a.tick()}else if w==FULLSCREEN_TIMER{a.fullscreen_tick()}0},0x0200=>{if a.full{let mut p=Point::default();if GetCursorPos(&mut p)!=0&&a.last_pointer!=Some((p.x,p.y)){a.last_pointer=Some((p.x,p.y));a.reveal_controls();}}let layout=a.layout();if a.drag{a.fraction=core::seek_fraction(x,layout.seek.left,layout.seek.right);a.bottom()}else{let hit=layout.hit(x,y);if a.hover!=hit{let old=a.hover;a.hover=hit;for b in layout.buttons.iter().filter(|b|Some(b.action)==old||Some(b.action)==hit){InvalidateRect(h,&b.r,0);}let mut t=TrackMouse{size:std::mem::size_of::<TrackMouse>() as u32,flags:2,hwnd:h,hover:0};TrackMouseEvent(&mut t);}}0},0x02a3=>{if a.hover.take().is_some(){a.repaint()}0},0x0201=>{SetFocus(h);if a.full&&a.controls_hidden{a.reveal_controls();return 0}if a.full{a.reveal_controls();}let layout=a.layout();if layout.seek.contains(x,y)&&a.duration>0{a.drag=true;a.fraction=core::seek_fraction(x,layout.seek.left,layout.seek.right);SetCapture(h);a.bottom()}else if let Some(b)=layout.hit(x,y){if matches!(b,Action::Full|Action::Mini){a.mode_press=Some(b);SetCapture(h);}else{a.action(b);if a.full{a.reveal_controls();}}}0},0x0202=>{if a.full{a.reveal_controls();}if let Some(b)=a.mode_press.take(){ReleaseCapture();if a.layout().hit(x,y)==Some(b){a.action(b)}}else if a.drag{a.drag=false;ReleaseCapture();let layout=a.layout();a.fraction=core::seek_fraction(x,layout.seek.left,layout.seek.right);a.seek((a.duration as f32*a.fraction) as i64);}0},0x0215=>{a.mode_press=None;if a.drag{a.drag=false;a.bottom()}0},0x0203=>{if a.layout().body.contains(x,y){request_mode(ModeCommand::Full)}0},0x020a=>{if a.full{a.reveal_controls();}let delta=((w>>16) as u16 as i16) as i32;a.set_volume(a.volume+if delta>0{5}else{-5});0},0x0100=>{if !(matches!(w,70|122|27)&&(l&(1isize<<30))!=0){a.key(w as u32);}0},0x0233=>{let drop_handle=w as H;let n=DragQueryFileW(drop_handle,u32::MAX,ptr::null_mut(),0);let mut paths=vec![];use std::os::windows::ffi::OsStringExt;for i in 0..n{let len=DragQueryFileW(drop_handle,i,ptr::null_mut(),0);let mut b=vec![0u16;len as usize+1];DragQueryFileW(drop_handle,i,b.as_mut_ptr(),len+1);let p=PathBuf::from(std::ffi::OsString::from_wide(&b[..len as usize]));if p.is_file(){paths.push(p)}}DragFinish(drop_handle);a.open_files(paths,false);0},0x10=>{a.fullscreen_watch(false);a.timer(0);drop(a.player.take());DestroyWindow(h);MODE_PENDING.with(|p|p.set(None));LAYOUT_PENDING.with(|p|p.set(false));0},_=>DefWindowProcW(h,m,w,l)}})
}
unsafe extern "system" fn video_wnd(h:H,m:u32,w:W,l:L)->L{match m{0x20 if (l as u16)==1&&CURSOR_HIDDEN.with(|v|v.get())=>{SetCursor(NULL);1},0x14=>1,0x0203=>{PostMessageW(GetParent(h),WM_VIDEO_DBLCLICK,0,0);0},0x0f=>{let mut p:Paint=std::mem::zeroed();let dc=BeginPaint(h,&mut p);fill(dc,p.rect,0);EndPaint(h,&p);0},_=>DefWindowProcW(h,m,w,l)}}
pub unsafe fn run(){SetProcessDpiAwarenessContext((-4isize) as H);let inst=GetModuleHandleW(ptr::null());let cls=wide("MediaPlayerLiteWindow");let vid=wide("MediaPlayerLiteVideo");let mut icon=LoadIconW(inst,1usize as *const u16);if icon.is_null(){icon=LoadIconW(NULL,32512usize as *const u16)}let cursor=LoadCursorW(NULL,32512usize as *const u16);let mut c=Class{size:std::mem::size_of::<Class>() as u32,style:8,proc:Some(wnd),cls_extra:0,wnd_extra:0,instance:inst,icon,cursor,background:NULL,menu:ptr::null(),name:cls.as_ptr(),small:icon};if RegisterClassExW(&c)==0{message(NULL,&format!("RegisterClassExW failed: {}",std::io::Error::last_os_error()));return}c.name=vid.as_ptr();c.proc=Some(video_wnd);c.icon=NULL;c.small=NULL;if RegisterClassExW(&c)==0{message(NULL,&format!("RegisterClassExW failed: {}",std::io::Error::last_os_error()));return}
 let h=CreateWindowExW(0,cls.as_ptr(),wide("Media Player Lite").as_ptr(),STYLE,0x80000000u32 as i32,0x80000000u32 as i32,1100,680,NULL,NULL,inst,NULL);if h.is_null(){message(NULL,&format!("CreateWindowExW failed: {}",std::io::Error::last_os_error()));return}let video=CreateWindowExW(0,vid.as_ptr(),ptr::null(),0x46000000,0,0,1,1,h,NULL,inst,NULL);if video.is_null(){message(h,&format!("Cannot create video window: {}",std::io::Error::last_os_error()));DestroyWindow(h);return}let dark=1;DwmSetWindowAttribute(h,20,&dark,4);DragAcceptFiles(h,1);APP.with(|s|*s.borrow_mut()=Some(App::new(h,video)));ShowWindow(h,5);UpdateWindow(h);APP.with(|s|{if let Some(a)=s.borrow_mut().as_mut(){a.resize();let paths:Vec<_>=std::env::args_os().skip(1).map(PathBuf::from).filter(|p|p.is_file()).collect();a.open_files(paths,false);}});let mut msg:Msg=std::mem::zeroed();while GetMessageW(&mut msg,NULL,0,0)>0{
 let handled=if msg.message==0x100&&msg.hwnd!=h{APP.with(|s|{if let Ok(mut slot)=s.try_borrow_mut(){if let Some(a)=slot.as_mut(){if !(matches!(msg.w,70|122|27)&&(msg.l&(1isize<<30))!=0){a.key(msg.w as u32);}return true}}false})}else{false};
 if !handled{TranslateMessage(&msg);DispatchMessageW(&msg);}
 // Only apply window transitions once the originating input handler returns.
 let mode=MODE_PENDING.with(|p|p.take());
 let layout=LAYOUT_PENDING.with(|p|p.replace(false));
 APP.with(|s|{if let Ok(mut slot)=s.try_borrow_mut(){if let Some(a)=slot.as_mut(){
  if let Some(cmd)=mode{a.change_mode(cmd);}
  let extra_layout=LAYOUT_PENDING.with(|p|p.replace(false));
  if layout||extra_layout{
   if mode.is_some(){mode_log("resize video host begin");}
   a.resize();
   if mode.is_some(){let target=a.layout().body;let actual=client(a.video);mode_log(&format!("resize video host complete; target={}x{} actual={}x{}",target.w(),target.h(),actual.w(),actual.h()));}
  }
 }}});
 }APP.with(|s|{drop(s.borrow_mut().take());});}

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn video_host_fills_normal_and_maximized_content() {
        for (w,h,dpi) in [(1100,680,96),(1920,1080,96),(2560,1440,144),(3840,2160,192)] {
            let l=Layout::new(Rect::new(0,0,w,h),dpi,false,false,false);
            assert_eq!(l.body.left,0);
            assert_eq!(l.body.right,w);
            assert_eq!(l.body.top,l.top.bottom);
            assert_eq!(l.body.bottom,l.bar.top);
            assert!(l.body.w()>0 && l.body.h()>0);
        }
    }
    #[test]
    fn mode_toggle_and_restore_rules() {
        use ModeCommand::*;
        assert!(!mode_exits(Full,false,false));
        assert!(mode_exits(Full,true,false));
        assert!(!mode_exits(Full,false,true));
        assert!(mode_exits(Mini,false,true));
        assert!(!mode_exits(Mini,true,false));
        assert!(mode_exits(Restore,true,false));
        assert!(mode_exits(Restore,false,true));
    }
    #[test]
    fn fullscreen_button_stays_clickable() {
        for (w,h,dpi,full) in [(1100,680,96,false),(1920,1080,96,true),(3840,2160,192,true)] {
            let l=Layout::new(Rect::new(0,0,w,h),dpi,full,false,false);
            let b=l.buttons.iter().find(|b|b.action==Action::Full).unwrap();
            let x=(b.r.left+b.r.right)/2;let y=(b.r.top+b.r.bottom)/2;
            assert_eq!(l.hit(x,y),Some(Action::Full));
            assert!(l.bar.contains(x,y));
            assert!(!l.body.contains(x,y));
        }
    }
    #[test]
    fn hidden_fullscreen_uses_entire_canvas_and_has_no_hit_targets() {
        for (w,h,dpi) in [(1920,1080,96),(3840,2160,192)] {
            let hidden=Layout::new(Rect::new(0,0,w,h),dpi,true,false,true);
            let visible=Layout::new(Rect::new(0,0,w,h),dpi,true,false,false);
            assert!(hidden.body==Rect::new(0,0,w,h));
            assert_eq!(hidden.bar.h(),0);
            assert!(hidden.buttons.is_empty());
            assert_eq!(hidden.hit(w/2,h-30),None);
            assert!(visible.bar.h()>0);
            assert!(visible.buttons.iter().any(|b|b.action==Action::Full));
        }
    }
    #[test]
    fn hidden_flag_does_not_remove_normal_or_mini_controls() {
        for mini in [false,true] {
            let l=Layout::new(Rect::new(0,0,1100,680),96,false,mini,true);
            assert!(l.bar.h()>0);
            assert!(!l.buttons.is_empty());
        }
    }
    #[test]
    fn fullscreen_and_mini_remove_top_bar() {
        for (w,h,full,mini) in [(1920,1080,true,false),(440,300,false,true)] {
            let l=Layout::new(Rect::new(0,0,w,h),96,full,mini,false);
            assert_eq!(l.body.top,0);
            assert_eq!(l.body.w(),w);
            assert_eq!(l.body.bottom,l.bar.top);
            assert!(l.body.h()>0);
        }
    }
}
