//! Native Win32 UI. No GPU context, polling, timers or worker threads.
use crate::math::{evaluate, fmt};
use crate::model::*;
use crate::settings::{Language, Settings};
use std::{cell::RefCell, ffi::c_void, mem::{size_of, zeroed}, ptr::{null, null_mut}};

type Handle = *mut c_void;
type Hwnd = Handle;
type Hdc = Handle;
type Wparam = usize;
type Lparam = isize;
type Lresult = isize;
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x:i32,y:i32 }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Rect { l:i32,t:i32,r:i32,b:i32 }
impl Rect {
    fn new(x:i32,y:i32,w:i32,h:i32)->Self { Self{l:x,t:y,r:x+w.max(0),b:y+h.max(0)} }
    fn w(self)->i32 {self.r-self.l} fn h(self)->i32 {self.b-self.t}
    fn contains(self,p:Point)->bool {p.x>=self.l&&p.x<self.r&&p.y>=self.t&&p.y<self.b}
    fn inset(self,n:i32)->Self{Self::new(self.l+n,self.t+n,self.w()-2*n,self.h()-2*n)}
}
#[repr(C)] struct WndClassEx {size:u32,style:u32,proc:Option<unsafe extern "system" fn(Hwnd,u32,Wparam,Lparam)->Lresult>,cls_extra:i32,wnd_extra:i32,instance:Handle,icon:Handle,cursor:Handle,background:Handle,menu:*const u16,class:*const u16,icon_small:Handle}
#[repr(C)] struct Msg { hwnd:Hwnd,message:u32,wparam:Wparam,lparam:Lparam,time:u32,pt:Point,private:u32 }
#[repr(C)] struct Paint {dc:Hdc,erase:i32,paint:Rect,restore:i32,inc_update:i32,reserved:[u8;32]}
#[repr(C)] struct MinMax {reserved:Point,max_size:Point,max_pos:Point,min_track:Point,max_track:Point}
#[repr(C)] #[derive(Default)] struct SystemTime {year:u16,month:u16,day_of_week:u16,day:u16,hour:u16,minute:u16,second:u16,millis:u16}
#[link(name="user32")] extern "system" {
    fn RegisterClassExW(class:*const WndClassEx)->u16;
    fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Hwnd,menu:Handle,instance:Handle,param:*mut c_void)->Hwnd;
    fn DefWindowProcW(hwnd:Hwnd,msg:u32,wp:Wparam,lp:Lparam)->Lresult;
    fn ShowWindow(hwnd:Hwnd,cmd:i32)->i32; fn UpdateWindow(hwnd:Hwnd)->i32;
    fn GetMessageW(msg:*mut Msg,hwnd:Hwnd,min:u32,max:u32)->i32;
    fn TranslateMessage(msg:*const Msg)->i32; fn DispatchMessageW(msg:*const Msg)->Lresult;
    fn PostQuitMessage(code:i32); fn GetClientRect(hwnd:Hwnd,r:*mut Rect)->i32;
    fn BeginPaint(hwnd:Hwnd,p:*mut Paint)->Hdc; fn EndPaint(hwnd:Hwnd,p:*const Paint)->i32;
    fn InvalidateRect(hwnd:Hwnd,r:*const Rect,erase:i32)->i32;
    fn FillRect(dc:Hdc,r:*const Rect,brush:Handle)->i32;
    fn DrawTextW(dc:Hdc,text:*const u16,len:i32,r:*mut Rect,flags:u32)->i32;
    fn LoadIconW(instance:Handle,name:*const u16)->Handle;
    fn LoadCursorW(instance:Handle,name:*const u16)->Handle;
    fn SetProcessDPIAware()->i32; fn SetCapture(hwnd:Hwnd)->Hwnd; fn ReleaseCapture()->i32;
    fn SetFocus(hwnd:Hwnd)->Hwnd;
    fn CreatePopupMenu()->Handle; fn AppendMenuW(menu:Handle,flags:u32,id:usize,text:*const u16)->i32;
    fn TrackPopupMenu(menu:Handle,flags:u32,x:i32,y:i32,reserved:i32,hwnd:Hwnd,r:*const Rect)->i32;
    fn DestroyMenu(menu:Handle)->i32; fn ClientToScreen(hwnd:Hwnd,p:*mut Point)->i32;
    fn OpenClipboard(hwnd:Hwnd)->i32; fn EmptyClipboard()->i32; fn SetClipboardData(format:u32,mem:Handle)->Handle; fn CloseClipboard()->i32;
    fn GetKeyState(key:i32)->i16;
    fn MessageBoxW(hwnd:Hwnd,text:*const u16,title:*const u16,flags:u32)->i32;
}
#[link(name="gdi32")] extern "system" {
    fn CreateSolidBrush(color:u32)->Handle; fn DeleteObject(obj:Handle)->i32;
    fn CreatePen(style:i32,width:i32,color:u32)->Handle; fn SelectObject(dc:Hdc,obj:Handle)->Handle;
    fn MoveToEx(dc:Hdc,x:i32,y:i32,old:*mut Point)->i32; fn LineTo(dc:Hdc,x:i32,y:i32)->i32;
    fn SetBkMode(dc:Hdc,mode:i32)->i32; fn SetTextColor(dc:Hdc,color:u32)->u32;
    fn CreateFontW(h:i32,w:i32,esc:i32,ori:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->Handle;
    fn CreateCompatibleDC(dc:Hdc)->Hdc; fn CreateCompatibleBitmap(dc:Hdc,w:i32,h:i32)->Handle;
    fn DeleteDC(dc:Hdc)->i32; fn BitBlt(dst:Hdc,x:i32,y:i32,w:i32,h:i32,src:Hdc,sx:i32,sy:i32,rop:u32)->i32;
    fn SaveDC(dc:Hdc)->i32; fn RestoreDC(dc:Hdc,saved:i32)->i32;
    fn IntersectClipRect(dc:Hdc,l:i32,t:i32,r:i32,b:i32)->i32;
}
#[link(name="kernel32")] extern "system" {
    fn GetModuleHandleW(name:*const u16)->Handle; fn GetLocalTime(t:*mut SystemTime);
    fn GlobalAlloc(flags:u32,size:usize)->Handle; fn GlobalLock(mem:Handle)->*mut c_void;
    fn GlobalUnlock(mem:Handle)->i32; fn GlobalFree(mem:Handle)->Handle;
}
#[link(name="dwmapi")] extern "system" {fn DwmSetWindowAttribute(hwnd:Hwnd,attr:u32,value:*const c_void,size:u32)->i32;}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
const fn rgb(r:u8,g:u8,b:u8)->u32 {r as u32|((g as u32)<<8)|((b as u32)<<16)}
const BG:u32=rgb(25,31,37); const PANEL:u32=rgb(40,45,51); const NUM:u32=rgb(53,58,66); const KEY:u32=rgb(44,49,57); const BLUE:u32=rgb(73,190,237); const TEXT:u32=rgb(245,245,245); const MUTED:u32=rgb(167,173,181); const WHITE:u32=rgb(250,250,250); const INK:u32=rgb(58,62,69);
const LEFT:u32=0; const CENTER:u32=1; const RIGHT:u32=2;
struct Canvas {dc:Hdc, settings:Settings}
impl Canvas {
    fn color(&self, c:u32)->u32 {
        if !self.settings.light {return c;}
        match c {
            BG=>rgb(246,247,249), PANEL=>rgb(232,235,239), NUM=>rgb(255,255,255),
            KEY=>rgb(223,227,232), TEXT=>rgb(24,28,33), MUTED=>rgb(86,94,105),
            _=>c,
        }
    }
    fn fill(&self,r:Rect,c:u32){if r.w()<=0||r.h()<=0{return;} unsafe{let b=CreateSolidBrush(self.color(c));if !b.is_null(){FillRect(self.dc,&r,b);DeleteObject(b);}}}
    fn line(&self,a:Point,b:Point,c:u32,w:i32){unsafe{let pen=CreatePen(0,w,self.color(c));if !pen.is_null(){let old=SelectObject(self.dc,pen);MoveToEx(self.dc,a.x,a.y,null_mut());LineTo(self.dc,b.x,b.y);SelectObject(self.dc,old);DeleteObject(pen);}}}
    fn text(&self,mut r:Rect,s:&str,size:i32,c:u32,align:u32){if r.w()<=0||r.h()<=0{return;} unsafe{
        let font=CreateFontW(-size.max(9),0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
        let old=if font.is_null(){null_mut()}else{SelectObject(self.dc,font)}; let text=wide(s);
        SetBkMode(self.dc,1);SetTextColor(self.dc,self.color(c));DrawTextW(self.dc,text.as_ptr(),text.len() as i32-1,&mut r,align|4|32|0x800|0x8000);
        if !font.is_null(){SelectObject(self.dc,old);DeleteObject(font);}
    }}
    fn icon(&self,r:Rect,name:&str,c:u32)->bool {
        let n=18.min(r.w()).min(r.h());let ox=r.l+(r.w()-n)/2;let oy=r.t+(r.h()-n)/2;
        let draw=|pts:&[(i32,i32)]|{for p in pts.windows(2){self.line(Point{x:ox+p[0].0*n/24,y:oy+p[0].1*n/24},Point{x:ox+p[1].0*n/24,y:oy+p[1].1*n/24},c,1);}};
        let boxline=||draw(&[(4,3),(20,3),(20,21),(4,21),(4,3)]);
        match name {
            "menu"|"≡"=>{for y in [6,12,18]{draw(&[(3,y),(21,y)]);}},
            "⌫"=>{draw(&[(2,12),(8,5),(22,5),(22,19),(8,19),(2,12)]);draw(&[(12,9),(18,15)]);draw(&[(18,9),(12,15)]);},
            "icon-standard"|"icon-date"=>{boxline();draw(&[(4,9),(20,9)]);for x in [8,12,16]{for y in [13,17]{draw(&[(x,y),(x+1,y)]);}}},
            "icon-science"=>{draw(&[(9,3),(15,3),(14,10),(21,21),(3,21),(10,10),(10,3)]);draw(&[(7,15),(17,15)]);},
            "icon-graph"=>{draw(&[(3,3),(3,21),(22,21)]);draw(&[(5,17),(10,9),(15,15),(21,5)]);},
            "icon-code"=>{draw(&[(8,5),(2,12),(8,19)]);draw(&[(16,5),(22,12),(16,19)]);draw(&[(10,21),(14,3)]);},
            "icon-volume"=>{draw(&[(12,2),(22,7),(22,18),(12,23),(2,18),(2,7),(12,2),(22,7)]);draw(&[(2,7),(12,12),(22,7)]);draw(&[(12,12),(12,23)]);},
            "icon-length"=>{boxline();for y in [7,11,15,19]{draw(&[(4,y),(10,y)]);}},
            "icon-weight"=>{draw(&[(9,7),(9,3),(15,3),(15,7),(19,7),(22,21),(2,21),(5,7),(9,7)]);},
            "icon-temperature"=>{draw(&[(9,15),(9,3),(15,3),(15,15),(19,19),(16,23),(8,23),(5,19),(9,15)]);draw(&[(12,7),(12,20)]);},
            "icon-energy"|"icon-current"=>draw(&[(13,2),(5,13),(11,13),(8,22),(20,9),(14,9),(13,2)]),
            "icon-area"=>{boxline();for x in [9,15]{draw(&[(x,3),(x,21)]);}for y in [9,15]{draw(&[(4,y),(20,y)]);}},
            "icon-speed"|"icon-pressure"=>{draw(&[(2,18),(2,11),(6,5),(12,2),(18,5),(22,11),(22,18)]);draw(&[(12,17),(18,8)]);},
            "icon-time"=>{draw(&[(12,2),(19,5),(22,12),(19,19),(12,22),(5,19),(2,12),(5,5),(12,2)]);draw(&[(12,6),(12,12),(17,15)]);},
            "icon-data"=>{boxline();draw(&[(7,7),(17,7),(17,17),(7,17),(7,7)]);draw(&[(10,10),(14,14)]);},
            "icon-angle"=>{draw(&[(3,21),(21,21),(21,3),(3,21)]);draw(&[(15,21),(15,15),(21,15)]);},
            "icon-settings"=>{draw(&[(9,3),(15,3),(16,6),(20,6),(22,11),(19,14),(20,18),(15,21),(12,19),(9,21),(4,18),(5,14),(2,11),(4,6),(8,6),(9,3)]);draw(&[(9,9),(15,9),(16,12),(15,15),(9,15),(8,12),(9,9)]);},
            "icon-currency"=>{draw(&[(6,2),(12,5),(12,11),(6,14),(1,11),(1,5),(6,2)]);draw(&[(17,10),(23,13),(23,19),(17,22),(11,19),(11,13),(17,10)]);},
            _=>return false,
        } true
    }
}
#[derive(Clone,Copy,PartialEq,Eq)] enum Field {Graph,FromDate,ToDate,Days,Rate}
#[derive(Clone)] enum Action {Nav,Settings,Back,Language(Language),Theme(bool),Mode(usize),Key(&'static str),Base(u32),History(usize),Tab(bool),ClearHistory,Field(Field),Select(bool),Swap,DateAdd,Today,Zoom(i32),ToggleDegrees,Memory(&'static str),GraphFn,ProgFn}
#[derive(Clone)] struct Hit {rect:Rect,action:Action}
struct App {
    settings:Settings, settings_return:usize, save_failed:bool,
    mode:usize, nav:bool, nav_offset:usize, history:bool, memory_tab:bool, calc:Calc, degrees:bool, program:Program,
    memory:Option<f64>, graph:String, zoom:f64, pan:Point, graph_rect:Rect, drag:Option<Point>,
    from_date:String,to_date:String,date_add:String,rate:String, currency:ConverterState, converters:[ConverterState;12],
    focus:Option<Field>, replace:bool, hits:Vec<Hit>,
}
fn today()->String {unsafe{let mut t=SystemTime::default();GetLocalTime(&mut t);format!("{:04}-{:02}-{:02}",t.year,t.month,t.day)}}
impl App {
    fn new()->Self{let t=today();Self{settings:Settings::load(),settings_return:0,save_failed:false,mode:0,nav:false,nav_offset:0,history:false,memory_tab:false,calc:Calc::default(),degrees:true,program:Program::default(),memory:None,graph:String::new(),zoom:1.,pan:Point::default(),graph_rect:Rect::default(),drag:None,from_date:t.clone(),to_date:t,date_add:"0".into(),rate:String::new(),currency:ConverterState{amount:"0".into(),from_idx:2,to_idx:1},converters:std::array::from_fn(|_|ConverterState::default()),focus:None,replace:false,hits:Vec::with_capacity(150)}}
    fn title(&self)->&str{self.settings.language.text(if self.mode==18{"Indstillinger"}else if self.mode<5{PRIMARY_MODES[self.mode].0}else{CONVERTER_MODES[self.mode-5].0})}
    fn hit(&mut self,r:Rect,a:Action){if r.w()>0&&r.h()>0{self.hits.push(Hit{rect:r,action:a});}}
    fn button(&mut self,c:&Canvas,r:Rect,s:&str,a:Action,fill:u32,fg:u32,size:i32){c.fill(r,fill);if !c.icon(r,s,fg){c.text(r.inset(2),if s==","&&self.settings.language==Language::English{"."}else{self.settings.language.text(s)},size,fg,CENTER);}self.hit(r,a);}
    fn field_text(&self,f:Field)->&str{match f{Field::Graph=>&self.graph,Field::FromDate=>&self.from_date,Field::ToDate=>&self.to_date,Field::Days=>&self.date_add,Field::Rate=>&self.rate}}
    fn field_mut(&mut self,f:Field)->&mut String{match f{Field::Graph=>&mut self.graph,Field::FromDate=>&mut self.from_date,Field::ToDate=>&mut self.to_date,Field::Days=>&mut self.date_add,Field::Rate=>&mut self.rate}}
    fn field(&mut self,c:&Canvas,r:Rect,f:Field,hint:&str){c.fill(r,if self.focus==Some(f){NUM}else{KEY});let s=self.field_text(f);let shown=if s.is_empty(){std::borrow::Cow::Borrowed(self.settings.language.text(hint))}else if f==Field::Rate||f==Field::Graph{self.settings.language.numeric(s)}else{std::borrow::Cow::Borrowed(s)};c.text(r.inset(6),&shown,18,if s.is_empty(){MUTED}else{TEXT},LEFT);if self.focus==Some(f){c.fill(Rect::new(r.l,r.b-2,r.w(),2),BLUE);}self.hit(r,Action::Field(f));}
    fn paint(&mut self,c:&Canvas,w:i32,h:i32){self.hits.clear();self.graph_rect=Rect::default();c.fill(Rect::new(0,0,w,h),BG);
        self.button(c,Rect::new(4,4,36,35),"menu",Action::Nav,BG,TEXT,17);c.text(Rect::new(48,3,(w-95).max(0),37),self.title(),22,TEXT,LEFT);
        let side=(self.mode<2||self.mode==3)&&(w>=720||self.history);if self.mode<2||self.mode==3{self.button(c,Rect::new(w-43,4,39,35),"≡",Action::Tab(false),BG,TEXT,22);}
        let width=if side&&w>=720{w-230}else{w};let body=Rect::new(4,44,width-8,h-48);
        match self.mode{0|1=>self.calc_ui(c,body),2=>self.graph_ui(c,body),3=>self.program_ui(c,body),4=>self.date_ui(c,body),18=>self.settings_ui(c,body),_=>self.converter_ui(c,body)}
        if side{let sr=if w>=720{Rect::new(w-226,44,222,h-48)}else{Rect::new(4,44,w-8,h-48)};self.history_ui(c,sr);}
        if self.nav{self.nav_ui(c,w,h);}
    }
    fn nav_ui(&mut self,c:&Canvas,w:i32,h:i32){let nw=w.min(248);let r=Rect::new(0,0,nw,h);self.hits.retain(|v|v.rect.l>=nw);c.fill(r,PANEL);self.button(c,Rect::new(4,4,36,34),"menu",Action::Nav,PANEL,TEXT,16);
        let rows=(h-86).max(0)/34;let list:Vec<(Option<usize>,&str,&str)>=std::iter::once((None,"Lommeregner","")).chain(PRIMARY_MODES.iter().enumerate().map(|(i,(n,k))|(Some(i),*n,*k))).chain(std::iter::once((None,"Konverteringsprogram",""))).chain(CONVERTER_MODES.iter().enumerate().map(|(i,(n,k))|(Some(i+5),*n,*k))).collect();
        let max_offset=list.len().saturating_sub(rows as usize);self.nav_offset=self.nav_offset.min(max_offset);let mut y=44;
        for (index,name,icon) in list.into_iter().skip(self.nav_offset).take(rows as usize){let rr=Rect::new(4,y,nw-8,32);if let Some(i)=index{if self.mode==i{c.fill(rr,NUM);c.fill(Rect::new(3,y+8,3,16),BLUE);}c.icon(Rect::new(12,y,25,32),icon,TEXT);c.text(Rect::new(45,y,nw-50,32),self.settings.language.text(name),15,TEXT,LEFT);self.hit(rr,Action::Mode(i));}else{c.text(rr.inset(6),self.settings.language.text(name),15,MUTED,LEFT);}y+=34;}
        if max_offset>0{c.text(Rect::new(45,4,nw-50,34),self.settings.language.text("Rul for flere"),13,MUTED,LEFT);}
        let sr=Rect::new(4,h-38,nw-8,34); if self.mode==18{c.fill(sr,NUM);c.fill(Rect::new(3,h-30,3,16),BLUE);}c.icon(Rect::new(12,h-38,25,34),"icon-settings",TEXT);c.text(Rect::new(45,h-38,nw-50,34),self.settings.language.text("Indstillinger"),15,TEXT,LEFT);self.hit(sr,Action::Settings);
    }
    fn settings_ui(&mut self,c:&Canvas,r:Rect){
        let w=(r.w()-20).clamp(1,460);let x=r.l+10;let y=r.t+8;
        let half=(w-6)/2;
        self.button(c,Rect::new(x,y,100,30),"Tilbage",Action::Back,KEY,TEXT,15);
        c.text(Rect::new(x,y+47,w,26),self.settings.language.text("Sprog"),20,TEXT,LEFT);
        c.text(Rect::new(x,y+75,w,22),self.settings.language.text("Vælg dit foretrukne sprog."),14,MUTED,LEFT);
        for (i,(name,lang)) in [("English",Language::English),("Dansk",Language::Danish)].iter().enumerate(){
            let rr=Rect::new(x+i as i32*(half+6),y+105,half,44);let selected=self.settings.language==*lang;
            self.button(c,rr,name,Action::Language(*lang),if selected{BLUE}else{KEY},if selected{INK}else{TEXT},16);
        }
        c.text(Rect::new(x,y+170,w,26),self.settings.language.text("Udseende"),20,TEXT,LEFT);
        c.text(Rect::new(x,y+198,w,22),self.settings.language.text("Vælg programmets farvetema."),14,MUTED,LEFT);
        for (i,(name,light)) in [("Mørkt",false),("Lyst",true)].iter().enumerate(){
            let rr=Rect::new(x+i as i32*(half+6),y+228,half,44);let selected=self.settings.light==*light;
            self.button(c,rr,name,Action::Theme(*light),if selected{BLUE}else{KEY},if selected{INK}else{TEXT},16);
        }
        c.text(Rect::new(x,y+290,w,30),self.settings.language.text(if self.save_failed{"Indstillingerne kunne ikke gemmes."}else{"Ændringer gemmes automatisk."}),14,MUTED,LEFT);
        c.text(Rect::new(x,y+324,w,25),"Calculator 2.1.0",13,MUTED,LEFT);
    }
    fn save_settings(&mut self){self.save_failed=self.settings.save().is_err();}
    fn display(&self,c:&Canvas,r:Rect,s:&str,sub:&str){c.text(Rect::new(r.l,r.t,r.w(),25),&self.settings.language.error(sub),15,MUTED,RIGHT);let n=s.chars().count().max(1) as i32;let size=((r.w()-8)*17/(n*10)).clamp(16,54);c.text(Rect::new(r.l,r.t+25,r.w()-8,r.h()-25),&self.settings.language.numeric(if s.is_empty(){"0"}else{s}),size,TEXT,RIGHT);}
    fn grid<const R:usize,const C:usize>(&mut self,c:&Canvas,r:Rect,rows:&[[&'static str;C];R]){for (y,row) in rows.iter().enumerate(){for (x,&k) in row.iter().enumerate(){let l=r.l+r.w()*x as i32/C as i32;let t=r.t+r.h()*y as i32/R as i32;let rr=Rect::new(l,t,r.l+r.w()*(x+1) as i32/C as i32-l-2,r.t+r.h()*(y+1) as i32/R as i32-t-2);let digit=k.len()==1&&k.as_bytes()[0].is_ascii_hexdigit()&&(k!="C"||self.mode==3);let allowed=self.mode!=3||k.len()!=1||!k.as_bytes()[0].is_ascii_hexdigit()||k.chars().next().and_then(|v|v.to_digit(self.program.base)).is_some();let fill=if k=="="||k=="⏎"{BLUE}else if digit{NUM}else{KEY};if allowed{self.button(c,rr,k,Action::Key(k),fill,if fill==BLUE{INK}else{TEXT},if r.w()<400{18}else{22});}else{c.fill(rr,KEY);c.text(rr,k,18,MUTED,CENTER);}}}}
    fn calc_ui(&mut self,c:&Canvas,r:Rect){let sci=self.mode==1;let dh=(r.h()*23/100).clamp(76,190);self.display(c,Rect::new(r.l,r.t,r.w(),dh),&self.calc.input,&self.calc.error);let mut y=r.t+dh;
        if sci{self.button(c,Rect::new(r.l,y,65,29),if self.degrees{"DEG"}else{"RAD"},Action::ToggleDegrees,BG,TEXT,14);self.button(c,Rect::new(r.l+70,y,135,29),"Funktioner",Action::GraphFn,BG,TEXT,14);y+=30;}
        let keys=["MC","MR","M+","M−","MS","M∨"];for (i,&k) in keys.iter().enumerate(){let width=r.w().min(360);let rr=Rect::new(r.l+i as i32*width/6,y,width/6,30);self.button(c,rr,k,Action::Memory(k),BG,TEXT,14);}y+=32;
        let grid=Rect::new(r.l,y,r.w(),r.b-y);if sci{self.grid(c,grid,&SCI_ROWS);}else{self.grid(c,grid,&STD_ROWS);}}
    fn history_ui(&mut self,c:&Canvas,r:Rect){c.fill(r,BG);self.button(c,Rect::new(r.l,r.t,r.w()/2,32),"Oversigt",Action::Tab(false),if !self.memory_tab{KEY}else{BG},TEXT,15);self.button(c,Rect::new(r.l+r.w()/2,r.t,r.w()/2,32),"Hukommelse",Action::Tab(true),if self.memory_tab{KEY}else{BG},TEXT,15);
        if self.memory_tab{let s=self.memory.map(fmt).unwrap_or_else(||self.settings.language.text("Ingen gemte tal").into());c.text(Rect::new(r.l+10,r.t+45,r.w()-20,44),&self.settings.language.numeric(&s),20,TEXT,RIGHT);}else if self.calc.history.is_empty(){c.text(Rect::new(r.l+8,r.t+42,r.w()-16,32),self.settings.language.text("Der er ingen historik endnu."),14,TEXT,LEFT);}else{let entries:Vec<_>=self.calc.history.iter().enumerate().rev().take(((r.h()-80).max(0)/58) as usize).map(|(i,(a,b))|(i,a.clone(),b.clone())).collect();let mut y=r.t+38;for (i,a,b) in entries{c.text(Rect::new(r.l+8,y,r.w()-16,22),&self.settings.language.numeric(&a),14,MUTED,RIGHT);let shown=self.settings.language.numeric(&b);self.button(c,Rect::new(r.l+4,y+22,r.w()-8,32),&shown,Action::History(i),KEY,TEXT,22);y+=58;}self.button(c,Rect::new(r.l+4,r.b-35,r.w()-8,30),"Ryd historik",Action::ClearHistory,KEY,TEXT,14);}}
    fn program_ui(&mut self,c:&Canvas,r:Rect){let dh=(r.h()*17/100).clamp(65,150);self.display(c,Rect::new(r.l,r.t,r.w(),dh),&self.program.input,&self.program.error);let mut y=r.t+dh;for (name,base) in [("HEX",16),("DEC",10),("OCT",8),("BIN",2)]{let rr=Rect::new(r.l,y,r.w(),24);if self.program.base==base{c.fill(Rect::new(rr.l,rr.t+3,3,18),BLUE);}c.text(Rect::new(rr.l+8,y,42,24),name,14,TEXT,LEFT);c.text(Rect::new(rr.l+52,y,rr.w()-58,24),&Program::repr(self.program.value,base),14,TEXT,LEFT);self.hit(rr,Action::Base(base));y+=25;}self.button(c,Rect::new(r.l,y,120,28),"Bitvis / NOT",Action::ProgFn,BG,TEXT,14);y+=30;self.grid(c,Rect::new(r.l,y,r.w(),r.b-y),&PROG_ROWS);}
    fn graph_ui(&mut self,c:&Canvas,r:Rect){let wide_layout=r.w()>=680;let (plot,pad)=if wide_layout{let pw=(r.w()/3).clamp(260,380);(Rect::new(r.l,r.t,r.w()-pw-3,r.h()),Rect::new(r.r-pw,r.t,pw,r.h()))}else{let ph=r.h()/2;(Rect::new(r.l,r.t,r.w(),ph),Rect::new(r.l,r.t+ph+3,r.w(),r.h()-ph-3))};self.graph_rect=plot;c.fill(plot,WHITE);let ox=plot.l+plot.w()/2+self.pan.x;let oy=plot.t+plot.h()/2+self.pan.y;let scale=(plot.w().min(plot.h()) as f64/12.).max(1.)*self.zoom;let step=10f64.powf((50./scale).log10().round());let sp=(scale*step).max(8.);unsafe{let saved=SaveDC(c.dc);if saved!=0{IntersectClipRect(c.dc,plot.l,plot.t,plot.r,plot.b);for i in -1..=(plot.w() as f64/sp) as i32+1{let x=plot.l+((ox-plot.l) as f64).rem_euclid(sp) as i32+(i as f64*sp) as i32;c.line(Point{x,y:plot.t},Point{x,y:plot.b},rgb(220,224,228),1);}for i in -1..=(plot.h() as f64/sp) as i32+1{let y=plot.t+((oy-plot.t) as f64).rem_euclid(sp) as i32+(i as f64*sp) as i32;c.line(Point{x:plot.l,y},Point{x:plot.r,y},rgb(220,224,228),1);}c.line(Point{x:ox,y:plot.t},Point{x:ox,y:plot.b},INK,1);c.line(Point{x:plot.l,y:oy},Point{x:plot.r,y:oy},INK,1);
        let expr=self.graph.trim().strip_prefix("y=").unwrap_or(self.graph.trim());if !expr.is_empty(){let mut prev:Option<Point>=None;let samples=plot.w().clamp(100,700);for i in 0..=samples{let x=plot.l+plot.w()*i/samples;let val=evaluate(expr,(x-ox) as f64/scale,false).ok();if let Some(v)=val.filter(|v|v.abs()*scale<1e7){let q=Point{x,y:oy-(v*scale) as i32};if let Some(p)=prev{if (p.y-q.y).abs()<plot.h()*2{c.line(p,q,rgb(0,116,188),2);}}prev=Some(q);}else{prev=None;}}}RestoreDC(c.dc,saved);}}
        for (i,(k,n)) in [("+",1),("−",-1),("1:1",0)].iter().enumerate(){self.button(c,Rect::new(plot.r-38,plot.b-108+i as i32*34,34,32),k,Action::Zoom(*n),PANEL,TEXT,17);}
        self.field(c,Rect::new(pad.l+3,pad.t+3,pad.w()-6,35),Field::Graph,"Angiv et udtryk f(x)");self.button(c,Rect::new(pad.l+3,pad.t+40,pad.w()-6,28),"Trigonometri / funktioner",Action::GraphFn,BG,TEXT,14);let y=if wide_layout{(pad.b-340).max(pad.t+72)}else{pad.t+72};self.grid(c,Rect::new(pad.l,y,pad.w(),pad.b-y),&GRAPH_ROWS);}
    fn date_ui(&mut self,c:&Canvas,r:Rect){let w=r.w().min(330);c.text(Rect::new(r.l+10,r.t+8,w,28),self.settings.language.text("Forskel mellem datoer"),18,TEXT,LEFT);c.text(Rect::new(r.l+10,r.t+48,w,20),self.settings.language.text("Fra (ÅÅÅÅ-MM-DD)"),14,MUTED,LEFT);self.field(c,Rect::new(r.l+10,r.t+72,w-10,35),Field::FromDate,"");c.text(Rect::new(r.l+10,r.t+120,w,20),self.settings.language.text("Til (ÅÅÅÅ-MM-DD)"),14,MUTED,LEFT);self.field(c,Rect::new(r.l+10,r.t+144,w-10,35),Field::ToDate,"");let diff=match (days_from_date(&self.from_date),days_from_date(&self.to_date)){(Some(a),Some(b))=>{let d=(b-a).abs();if self.settings.language==Language::English{format!("{d} days ({} weeks, {} days)",d/7,d%7)}else{format!("{d} dage ({} uger, {} dage)",d/7,d%7)}},_=>self.settings.language.text("Ugyldige datoer").into()};c.text(Rect::new(r.l+10,r.t+192,w,32),&diff,18,TEXT,LEFT);self.button(c,Rect::new(r.l+10,r.t+238,120,32),"Byt datoer",Action::Swap,KEY,TEXT,15);self.button(c,Rect::new(r.l+140,r.t+238,120,32),"Fra: i dag",Action::Today,KEY,TEXT,15);c.text(Rect::new(r.l+10,r.t+282,w,24),self.settings.language.text("Læg dage til (kan være negativ)"),15,MUTED,LEFT);self.field(c,Rect::new(r.l+10,r.t+310,120,34),Field::Days,"0");self.button(c,Rect::new(r.l+140,r.t+310,120,34),"Beregn",Action::DateAdd,BLUE,INK,16);}
    fn conv(&self)->&ConverterState{if self.mode==5{&self.currency}else{&self.converters[self.mode-6]}}
    fn conv_mut(&mut self)->&mut ConverterState{if self.mode==5{&mut self.currency}else{&mut self.converters[self.mode-6]}}
    fn converter_ui(&mut self,c:&Canvas,r:Rect){let wide=r.w()>=650;let (left,pad)=if wide{let lw=r.w()/2;(Rect::new(r.l,r.t,lw-6,r.h()),Rect::new(r.l+lw,r.t,r.w()-lw,r.h()))}else{let lh=(r.h()*43/100).max(178);(Rect::new(r.l,r.t,r.w(),lh),Rect::new(r.l,r.t+lh+2,r.w(),r.h()-lh-2))};let state=self.conv();let (an,asym,bn,bsym)=if self.mode==5{let a=CURRENCIES[state.from_idx];let b=CURRENCIES[state.to_idx];(a.0,a.1,b.0,b.1)}else{let a=CONVERTER_UNIT_GROUPS[self.mode-6][state.from_idx];let b=CONVERTER_UNIT_GROUPS[self.mode-6][state.to_idx];(a.0,a.1,b.0,b.1)};let value=number(&state.amount).and_then(|a|if self.mode==5{if state.from_idx==state.to_idx{Some(a)}else{number(&self.rate).filter(|v|*v>0.).map(|v|a*v)}}else{Some(converter_value(self.mode-6,state.from_idx,state.to_idx,a))}).filter(|v|v.is_finite());let a=format!("{} {}",self.settings.language.numeric(&state.amount),asym);let b=format!("{} {}",self.settings.language.numeric(&value.map(format_value).unwrap_or_else(||"—".into())),bsym);let an=self.settings.language.text(an);let bn=self.settings.language.text(bn);let x=left.l+9;let w=left.w()-18;let top=left.t+if wide{left.h()/8}else{0};let dy=if wide{left.h()/3}else{58};let sz=if wide{34}else{23};let ah=if wide{48}else{28};c.text(Rect::new(x,top,w,ah),&a,sz,TEXT,LEFT);self.button(c,Rect::new(x,top+ah,w.min(330),26),&format!("{an}  ▾"),Action::Select(true),BG,TEXT,15);c.text(Rect::new(x,top+dy,w,ah),&b,sz,TEXT,LEFT);self.button(c,Rect::new(x,top+dy+ah,w.min(330),26),&format!("{bn}  ▾"),Action::Select(false),BG,TEXT,15);let foot=if wide{left.b-80}else{left.b-34};self.button(c,Rect::new(x,foot,100,28),"Byt",Action::Swap,KEY,TEXT,14);if self.mode==5{self.field(c,Rect::new(x+105,foot,(w-105).min(210),28),Field::Rate,"Manuel kurs");if wide{c.text(Rect::new(x,foot+30,w,25),self.settings.language.text("Manuel valutakurs – ikke live"),14,MUTED,LEFT);}}else if wide{c.text(Rect::new(x,foot+30,w,25),self.settings.language.text("Omregnes automatisk · offline"),14,MUTED,LEFT);}
        let ph=pad.h()/5;let cw=pad.w()/3;self.button(c,Rect::new(pad.l+cw,pad.t,cw-2,ph-2),"CE",Action::Key("CE"),KEY,TEXT,22);self.button(c,Rect::new(pad.l+2*cw,pad.t,pad.w()-2*cw-2,ph-2),"⌫",Action::Key("⌫"),KEY,TEXT,22);self.grid(c,Rect::new(pad.l,pad.t+ph,pad.w(),pad.h()-ph),&MONEY_ROWS);}
    fn graph_key(&mut self,k:&str){match k{"C"=>self.graph.clear(),"⌫"|"↩"=>{self.graph.pop();},"⏎"=>{self.focus=None;},"x²"=>self.graph.push_str("^2"),"xʸ"=>self.graph.push('^'),"1/x"=>self.graph.push_str("1/("),"²√x"=>self.graph.push_str("sqrt("),"|x|"=>self.graph.push_str("abs("),"10ˣ"=>self.graph.push_str("10^"),"sin"|"cos"|"tan"|"ln"|"log"=>{self.graph.push_str(k);self.graph.push('(');},_=>self.graph.push_str(k)}if self.graph.len()>512{self.graph.clear();}}
    fn key(&mut self,k:&'static str){match self.mode{0|1=>self.calc.action(k,self.degrees),2=>self.graph_key(k),3=>self.program.action(k),5..=17=>edit_amount(&mut self.conv_mut().amount,k),_=>{}}}
    fn memory_action(&mut self,k:&str){let v=evaluate(&self.calc.input,0.,self.degrees).ok();match k{"MC"=>self.memory=None,"MR"=>{if let Some(v)=self.memory{self.calc.input=fmt(v);self.calc.done=true;self.calc.error.clear();}},"MS"=>{if v.is_some(){self.memory=v;}},"M+"|"M−"=>{if let Some(v)=v{let next=self.memory.unwrap_or(0.)+if k=="M+"{v}else{-v};if next.is_finite(){self.memory=Some(next);}}},"M∨"=>{self.history=true;self.memory_tab=true;},_=>{}}}
    fn action(&mut self,hwnd:Hwnd,a:Action,r:Rect){if !matches!(&a,Action::Field(_)){self.focus=None;}match a{
        Action::Nav=>{self.nav=!self.nav;},
        Action::Settings=>{if self.mode!=18{self.settings_return=self.mode;}self.mode=18;self.nav=false;self.history=false;},
        Action::Back=>{self.mode=self.settings_return;self.nav=false;},
        Action::Language(language)=>{self.settings.language=language;self.save_settings();},
        Action::Theme(light)=>{self.settings.light=light;apply_theme(hwnd,self.settings);self.save_settings();},
        Action::Mode(m)=>{self.mode=m;self.nav=false;self.history=false;self.memory_tab=false;},Action::Key(k)=>self.key(k),Action::Base(b)=>self.program.change(b),Action::History(i)=>{if let Some((_,v))=self.calc.history.get(i){self.calc.input=v.clone();self.calc.done=true;self.calc.error.clear();self.history=false;}},Action::Tab(m)=>{self.memory_tab=m;let mut rr=Rect::default();unsafe{GetClientRect(hwnd,&mut rr);}if rr.w()<720&&r.t<44{self.history=!self.history;}else{self.history=true;}},Action::ClearHistory=>self.calc.history.clear(),Action::Field(f)=>{self.focus=Some(f);self.replace=true;},Action::ToggleDegrees=>self.degrees=!self.degrees,Action::Memory(k)=>self.memory_action(k),
        Action::Swap=>{if self.mode==4{std::mem::swap(&mut self.from_date,&mut self.to_date);}else if (5..=17).contains(&self.mode){let s=self.conv_mut();std::mem::swap(&mut s.from_idx,&mut s.to_idx);if self.mode==5{if let Some(v)=number(&self.rate).filter(|v|*v>0.){self.rate=format_value(1./v);}}}},Action::DateAdd=>{if let Some(s)=days_from_date(&self.from_date).zip(self.date_add.parse::<i64>().ok()).and_then(|(d,n)|d.checked_add(n)).and_then(date_from_days){self.to_date=s;}},Action::Today=>self.from_date=today(),Action::Zoom(v)=>{if v==0{self.zoom=1.;self.pan=Point::default();}else{self.zoom=(self.zoom*1.25f64.powi(v)).clamp(0.05,100.);}},
        Action::Select(from)=>{if !(5..=17).contains(&self.mode){return;}let selected=if from{self.conv().from_idx}else{self.conv().to_idx};let options:Vec<&str>=if self.mode==5{CURRENCIES.iter().map(|v|v.0).collect()}else{CONVERTER_UNIT_GROUPS[self.mode-6].iter().map(|v|v.0).collect()};let options:Vec<&str>=options.iter().map(|name|self.settings.language.text(name)).collect();if let Some(i)=popup(hwnd,r,&options,Some(selected)){let changed=i!=selected;let s=self.conv_mut();if from{s.from_idx=i;}else{s.to_idx=i;}if self.mode==5&&changed{self.rate.clear();}}},
        Action::GraphFn=>{let options=["sin","cos","tan","ln","log","sqrt","abs","π","e","(",")"];if let Some(i)=popup(hwnd,r,&options,None){let k=options[i];if self.mode==2{if matches!(k,"sqrt"|"abs"){self.graph.push_str(k);self.graph.push('(');}else{self.graph_key(k);}}else if matches!(k,"sqrt"|"abs"){self.calc.push(&format!("{k}("));}else{self.calc.action(k,self.degrees);}}},
        Action::ProgFn=>{let options=["AND","OR","XOR","NOT","≪","≫"];if let Some(i)=popup(hwnd,r,&options,None){self.program.action(options[i]);}}
    }}
    fn copy(&self,hwnd:Hwnd){if self.mode==18{return;}let s=if let Some(f)=self.focus{self.field_text(f)}else{match self.mode{0|1=>&self.calc.input,2=>&self.graph,3=>&self.program.input,5..=17=>&self.conv().amount,_=>&self.to_date}};let shown=if self.mode==3||self.mode==4{std::borrow::Cow::Borrowed(s)}else{self.settings.language.numeric(s)};clipboard(hwnd,&shown);}
    fn character(&mut self,ch:char){if let Some(f)=self.focus{if ch.is_control(){return;}let replace=self.replace;self.replace=false;let value=self.field_mut(f);if replace{value.clear();}if value.len()<512{value.push(ch);}return;}if ch.is_control(){return;}match self.mode{0|1=>{let k=match ch{'*'=>"×".into(),'/'=>"÷".into(),'-'=>"−".into(),'.'=>",".into(),'0'..='9'|'+'|'('|')'|'^'|'%'|'!'|','|'='=>ch.to_string(),_=>return};self.calc.action(&k,self.degrees);},2=>{if self.graph.len()<512{self.graph.push(ch);}},3=>{if ch.is_ascii_hexdigit(){self.program.digit(&ch.to_ascii_uppercase().to_string());}else{match ch{'+' =>self.program.action("+"),'-'=>self.program.action("−"),'*'=>self.program.action("×"),'/'=>self.program.action("÷"),'='=>self.program.action("="),'%'=>self.program.action("%"),_=>{}}}},5..=17=>{if ch=='-'{edit_amount(&mut self.conv_mut().amount,"+/−");}else{edit_amount(&mut self.conv_mut().amount,&ch.to_string());}},_=>{}}}
    fn keydown(&mut self,hwnd:Hwnd,key:usize)->bool{if key==67&&unsafe{GetKeyState(17)}<0{self.copy(hwnd);return true;}if key==65&&unsafe{GetKeyState(17)}<0&&self.focus.is_some(){self.replace=true;return true;}if self.nav&&key==27{self.nav=false;return true;}if self.nav&&matches!(key,38|40){if key==38{self.nav_offset=self.nav_offset.saturating_sub(1);}else{self.nav_offset=(self.nav_offset+1).min(19);}return true;}if self.mode==18{if key==27{self.mode=self.settings_return;return true;}return false;}if let Some(f)=self.focus{match key{8|46=>{let replace=self.replace;self.replace=false;let s=self.field_mut(f);if replace||key==46{s.clear();}else{s.pop();}return true;},13|27=>{self.focus=None;return true;},_=>return false,}}match key{8=>self.key("⌫"),13=>self.key(if self.mode==2{"⏎"}else{"="}),27|46=>{if self.mode==3{self.key("AC");}else if self.mode>=5{self.key("CE");}else{self.key("C");}},_=>return false}true}
}
fn clipboard(hwnd:Hwnd,s:&str){let w=wide(s);unsafe{if OpenClipboard(hwnd)==0{return;}let mem=GlobalAlloc(2,w.len()*2);if !mem.is_null(){let p=GlobalLock(mem) as *mut u16;if !p.is_null(){std::ptr::copy_nonoverlapping(w.as_ptr(),p,w.len());GlobalUnlock(mem);EmptyClipboard();if SetClipboardData(13,mem).is_null(){GlobalFree(mem);}}else{GlobalFree(mem);}}CloseClipboard();}}
fn popup(hwnd:Hwnd,r:Rect,names:&[&str],selected:Option<usize>)->Option<usize>{unsafe{let menu=CreatePopupMenu();if menu.is_null(){return None;}for (i,name) in names.iter().enumerate(){AppendMenuW(menu,if selected==Some(i){8}else{0},i+1,wide(name).as_ptr());}let mut p=Point{x:r.l,y:r.b};ClientToScreen(hwnd,&mut p);let result=TrackPopupMenu(menu,0x0100|0x0080|0x0002,p.x,p.y,0,hwnd,null());DestroyMenu(menu);if result>0&&(result as usize)<=names.len(){Some(result as usize-1)}else{None}}}
thread_local! {static STATE: RefCell<Option<App>> = const { RefCell::new(None) };}
fn with_app<R>(f:impl FnOnce(&mut App)->R)->Option<R>{STATE.with(|s|s.try_borrow_mut().ok().and_then(|mut slot|slot.as_mut().map(f)))}
fn mouse(lp:Lparam)->Point {Point{x:lp as u16 as i16 as i32,y:(lp>>16) as u16 as i16 as i32}}
fn invalidate(hwnd:Hwnd){unsafe{InvalidateRect(hwnd,null(),0);}}
unsafe extern "system" fn wndproc(hwnd:Hwnd,msg:u32,wp:Wparam,lp:Lparam)->Lresult{
    match msg{
        0x0002=>{PostQuitMessage(0);0}, // WM_DESTROY
        0x0014=>1, // WM_ERASEBKGND: WM_PAINT fills entire client area
        0x0024=>{if lp!=0{let m=&mut *(lp as *mut MinMax);m.min_track=Point{x:330,y:500};}0},
        0x0005=>{invalidate(hwnd);0}, // WM_SIZE
        0x000F=>{let mut p:Paint=zeroed();let dc=BeginPaint(hwnd,&mut p);if !dc.is_null(){let mut r=Rect::default();GetClientRect(hwnd,&mut r);if r.w()>0&&r.h()>0{let temp=CreateCompatibleDC(dc);let bmp=if temp.is_null() || i64::from(r.w())*i64::from(r.h())>2_500_000{null_mut()}else{CreateCompatibleBitmap(dc,r.w(),r.h())};if !temp.is_null()&&!bmp.is_null(){let old=SelectObject(temp,bmp);if with_app(|a|a.paint(&Canvas{dc:temp,settings:a.settings},r.w(),r.h())).is_some(){BitBlt(dc,0,0,r.w(),r.h(),temp,0,0,0x00CC0020);}SelectObject(temp,old);DeleteObject(bmp);DeleteDC(temp);}else{if !temp.is_null(){DeleteDC(temp);}let _=with_app(|a|a.paint(&Canvas{dc,settings:a.settings},r.w(),r.h()));}}}EndPaint(hwnd,&p);0},
        0x0201=>{SetFocus(hwnd);let pos=mouse(lp);let _=with_app(|a|{if let Some(hit)=a.hits.iter().rev().find(|h|h.rect.contains(pos)).cloned(){a.action(hwnd,hit.action,hit.rect);}else if a.nav{a.nav=false;}else if a.mode==2&&a.graph_rect.contains(pos){a.drag=Some(pos);SetCapture(hwnd);}else{a.focus=None;}});invalidate(hwnd);0},
        0x0200=>{let pos=mouse(lp);if with_app(|a|{if let Some(old)=a.drag{a.pan.x=(a.pan.x+pos.x-old.x).clamp(-100000,100000);a.pan.y=(a.pan.y+pos.y-old.y).clamp(-100000,100000);a.drag=Some(pos);true}else{false}})==Some(true){invalidate(hwnd);}0},
        0x0202=>{if with_app(|a|a.drag.take().is_some())==Some(true){ReleaseCapture();}0},0x0215=>{let _=with_app(|a|a.drag=None);0},
        0x020A=>{let delta=(wp>>16) as u16 as i16;if with_app(|a|{if a.nav{if delta<0{a.nav_offset=(a.nav_offset+3).min(19);}else{a.nav_offset=a.nav_offset.saturating_sub(3);}true}else if a.mode==2{a.zoom=(a.zoom*1.15f64.powf(delta as f64/120.)).clamp(0.05,100.);true}else{false}})==Some(true){invalidate(hwnd);}0},
        0x0100=>{if with_app(|a|a.keydown(hwnd,wp))==Some(true){invalidate(hwnd);0}else{DefWindowProcW(hwnd,msg,wp,lp)}},
        0x0102=>{if let Some(ch)=char::from_u32(wp as u32){if !ch.is_control(){let _=with_app(|a|a.character(ch));invalidate(hwnd);}}0},
        _=>DefWindowProcW(hwnd,msg,wp,lp),
    }
}
fn apply_theme(hwnd:Hwnd,settings:Settings){unsafe{let dark:i32=if settings.light{0}else{1};let p=&dark as *const i32 as *const c_void;if DwmSetWindowAttribute(hwnd,20,p,4)<0{DwmSetWindowAttribute(hwnd,19,p,4);}}}
pub fn run(){unsafe{
    SetProcessDPIAware();let instance=GetModuleHandleW(null());let name=wide("Calculator.Native.Window");let title=wide("Calculator");let icon=LoadIconW(instance,1usize as *const u16);let cursor=LoadCursorW(null_mut(),32512usize as *const u16);let class=WndClassEx{size:size_of::<WndClassEx>() as u32,style:3,proc:Some(wndproc),cls_extra:0,wnd_extra:0,instance,icon,cursor,background:null_mut(),menu:null(),class:name.as_ptr(),icon_small:icon};if RegisterClassExW(&class)==0{MessageBoxW(null_mut(),wide(Settings::load().language.text("Kunne ikke registrere vinduet.")).as_ptr(),title.as_ptr(),16);return;}
    STATE.with(|s|*s.borrow_mut()=Some(App::new()));let hwnd=CreateWindowExW(0,name.as_ptr(),title.as_ptr(),0x00CF0000,i32::MIN,i32::MIN,380,590,null_mut(),null_mut(),instance,null_mut());if hwnd.is_null(){MessageBoxW(null_mut(),wide(Settings::load().language.text("Kunne ikke oprette vinduet.")).as_ptr(),title.as_ptr(),16);return;}let _=with_app(|a|apply_theme(hwnd,a.settings));ShowWindow(hwnd,5);UpdateWindow(hwnd);let mut msg:Msg=zeroed();while GetMessageW(&mut msg,null_mut(),0,0)>0{TranslateMessage(&msg);DispatchMessageW(&msg);}
}}
