use crate::{core::{Store, COLORS, MAX_FILE, note_menu_hit, SETTINGS_ROWS, SETTINGS_HEIGHT, settings_action_at, toolbar_bounds, toolbar_hit},icons::{self, Icon},win::*};
use std::{cell::RefCell, collections::HashMap, ffi::c_void, fs, path::{Path,PathBuf}, os::windows::ffi::OsStrExt, ptr::{null,null_mut}};
const SAVE:usize=1;
const EM_SETCHARFORMAT:u32=0x444; const EM_GETCHARFORMAT:u32=0x43a; const EM_SETPARAFORMAT:u32=0x447; const EM_GETPARAFORMAT:u32=0x43d; const EM_STREAMIN:u32=0x449; const EM_STREAMOUT:u32=0x44a; const EM_EXGETSEL:u32=0x434; const EM_EXSETSEL:u32=0x437;
const SF_RTF:usize=2; const SFF_SELECTION:usize=0x8000;
#[derive(Clone,Copy,Default)] struct Window{ id:Option<u64>, edit:H, font:H, bold:H, small:H, brush:H, scroll:i32, loading:bool, changed:bool, dragging:bool, drag_y:i32, drag_scroll:i32, menu_open:bool, settings_open:bool, settings_scroll:i32 }
struct App { store:Store, windows:HashMap<H,Window>, list:H, path:PathBuf, dirty:bool, warned:bool, startup:bool }
thread_local!{static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
fn read<T>(f:impl FnOnce(&App)->T)->T{APP.with(|a|f(a.borrow().as_ref().unwrap()))}
fn edit<T>(f:impl FnOnce(&mut App)->T)->T{APP.with(|a|f(a.borrow_mut().as_mut().unwrap()))}
fn window(h:H)->Option<Window>{read(|a|a.windows.get(&h).copied())}
fn tr(en:&'static str,da:&'static str)->&'static str{if read(|a|a.store.danish){da}else{en}}
fn palette()->(u32,u32,u32,u32,u32){if read(|a|a.store.dark){(0x202020,0x303030,0xeeeeee,0xb6b6b6,0x404040)}else{(0xf4f4f4,0xffffff,0x242424,0x606060,0xe5e5e5)}}
unsafe fn stamp()->String{let mut t=Time::default();GetLocalTime(&mut t);format!("{:04}-{:02}-{:02} {:02}:{:02}",t.year,t.month,t.day,t.hour,t.minute)}
fn display_stamp(s:&str,now:&str)->String{if s.len()==16 && s.is_ascii(){if s[..10]==now[..10]{return s[11..].to_string();}if read(|a|a.store.danish){return format!("{}-{}-{}",&s[8..10],&s[5..7],&s[..4]);}}s.get(..10).unwrap_or(s).to_string()}
fn path_w(p:&Path)->Vec<u16>{p.as_os_str().encode_wide().chain(Some(0)).collect()}
unsafe fn invalidate(h:H){if h!=0{InvalidateRect(h,null(),0);}}
unsafe fn dirty(){let list=edit(|a|{a.dirty=true;a.list});if list!=0{SetTimer(list,SAVE,750,0);}}
unsafe fn save(){let list=read(|a|a.list);if list!=0{KillTimer(list,SAVE);}let hs=read(|a|a.windows.iter().filter(|(_,w)|w.changed).map(|(h,_)|*h).collect::<Vec<_>>());for h in hs{capture(h);}if !read(|a|a.dirty||a.windows.values().any(|w|w.changed)){return;}let result=read(|a|->std::io::Result<()>{if a.windows.values().any(|w|w.changed){return Err(std::io::Error::new(std::io::ErrorKind::Other,"RichEdit could not serialize a note"));}let bytes=a.store.encode()?;let tmp=a.path.with_extension("tmp");fs::create_dir_all(a.path.parent().unwrap())?;{use std::io::Write;let mut f=fs::File::create(&tmp)?;f.write_all(&bytes)?;f.sync_all()?;}if MoveFileExW(path_w(&tmp).as_ptr(),path_w(&a.path).as_ptr(),9)==0{return Err(std::io::Error::last_os_error());}Ok(())});match result{Ok(())=>edit(|a|{a.dirty=false;a.warned=false;}),Err(e)=>{let show=edit(|a|{let v=!a.warned;a.warned=true;v});if show{MessageBoxW(list,wide(&format!("{}\n{}",tr("Could not save your notes. Your data remains in memory.","Kunne ikke gemme dine noter. De ligger stadig i hukommelsen."),e)).as_ptr(),wide("Sticky Notes").as_ptr(),0x30);}if list!=0{SetTimer(list,SAVE,5000,0);}}}}
unsafe extern "system" fn write_stream(cookie:usize,buf:*mut u8,len:i32,done:*mut i32)->u32{let v=&mut *(cookie as *mut Vec<u8>);if len<0||v.len().saturating_add(len as usize)>MAX_FILE{*done=0;return 1;}v.extend_from_slice(std::slice::from_raw_parts(buf,len as usize));*done=len;0}
struct Input<'a>{bytes:&'a [u8],pos:usize}
unsafe extern "system" fn read_stream(cookie:usize,buf:*mut u8,len:i32,done:*mut i32)->u32{let v=&mut *(cookie as *mut Input<'_>);let n=(len.max(0) as usize).min(v.bytes.len()-v.pos);std::ptr::copy_nonoverlapping(v.bytes.as_ptr().add(v.pos),buf,n);v.pos+=n;*done=n as i32;0}
unsafe fn stream_in(h:H,b:&[u8],flags:usize)->bool{let mut i=Input{bytes:b,pos:0};let mut s=Stream{cookie:&mut i as *mut _ as usize,error:0,callback:Some(read_stream)};SendMessageW(h,EM_STREAMIN,flags,&mut s as *mut _ as L);let err=s.error;err==0}
unsafe fn stream_out(h:H)->Option<Vec<u8>>{let mut b=Vec::new();let mut s=Stream{cookie:&mut b as *mut _ as usize,error:0,callback:Some(write_stream)};SendMessageW(h,EM_STREAMOUT,SF_RTF,&mut s as *mut _ as L);let err=s.error;if err==0{Some(b)}else{None}}
unsafe fn capture(h:H){let Some(w)=window(h) else{return;};let Some(id)=w.id else{return;};if !w.changed||w.edit==0{return;}let Some(rtf)=stream_out(w.edit) else{return;};let text=window_text(w.edit);let time=stamp();edit(|a|{if let Some(n)=a.store.get_mut(id){n.rtf=rtf;n.text=text;n.stamp=time;}a.store.touch(id);if let Some(w)=a.windows.get_mut(&h){w.changed=false;}a.dirty=true;});invalidate(read(|a|a.list));}
unsafe fn changed(h:H){if let Some(w)=window(h){if w.loading||w.id.is_none(){return;}edit(|a|{if let Some(w)=a.windows.get_mut(&h){w.changed=true;}});dirty();invalidate(h);}}
unsafe fn font(h:H,size:i32,bold:bool)->H{let dpi=GetDpiForWindow(h).max(96) as i32;CreateFontW(-(size*dpi/96),0,0,0,if bold{700}else{400},0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr())}
unsafe fn scale(h:H,x:i32)->i32{x*GetDpiForWindow(h).max(96) as i32/96}
unsafe fn setup_fonts(h:H){let Some(w)=window(h)else{return;};let f=font(h,14,false);let b=font(h,20,true);let s=font(h,11,false);let (_,bg,_,_,edge)=palette();let brush=CreateSolidBrush(rgb(if w.id.is_some(){bg}else{edge}));edit(|a|{if let Some(v)=a.windows.get_mut(&h){v.font=f;v.bold=b;v.small=s;v.brush=brush;}});if w.edit!=0{SendMessageW(w.edit,0x30,f as W,1);}for obj in [w.font,w.bold,w.small,w.brush]{if obj!=0{DeleteObject(obj);}}}
unsafe fn color_editor(h:H,all:bool){let Some(w)=window(h)else{return;};if w.id.is_none()||w.edit==0{return;}let (_,bg,fg,_,_)=palette();SendMessageW(w.edit,0x443,0,rgb(bg) as L);let mut cf:CharFormat=std::mem::zeroed();cf.size=std::mem::size_of::<CharFormat>() as u32;cf.mask=0x40000000;cf.color=rgb(fg);let mut range=Range{min:0,max:0};if all{SendMessageW(w.edit,EM_EXGETSEL,0,&mut range as *mut _ as L);let mut all=Range{min:0,max:-1};SendMessageW(w.edit,EM_EXSETSEL,0,&mut all as *mut _ as L);SendMessageW(w.edit,EM_SETCHARFORMAT,1,&cf as *const _ as L);SendMessageW(w.edit,EM_EXSETSEL,0,&mut range as *mut _ as L);}SendMessageW(w.edit,EM_SETCHARFORMAT,0,&cf as *const _ as L);}
unsafe fn layout(h:H){let Some(w)=window(h)else{return;};if w.edit==0{return;}let r=client(h);let s=|x|scale(h,x);if w.id.is_some(){let top=if w.menu_open{s(50)*3+s(5)}else{s(42)};MoveWindow(w.edit,s(11),top,(r.right-s(22)).max(1),(r.bottom-s(42)-top).max(1),1);ShowWindow(w.edit,5);}else if w.settings_open{ShowWindow(w.edit,0);MoveWindow(w.edit,0,0,0,0,0);}else{ShowWindow(w.edit,5);MoveWindow(w.edit,s(20),s(79),(r.right-s(55)).max(1),s(23),1);}invalidate(h);}
unsafe fn setup(h:H){let w=window(h).unwrap();let inst=GetModuleHandleW(null());let cls=wide(if w.id.is_some(){"RICHEDIT50W"}else{"EDIT"});let styles=WS_CHILD|WS_VISIBLE|WS_TABSTOP|if w.id.is_some(){0x0004|0x0040|0x1000|WS_VSCROLL}else{0x0080};let e=CreateWindowExW(0,cls.as_ptr(),wide("").as_ptr(),styles,0,0,1,1,h,101,inst,null_mut());if e==0{return;}edit(|a|{a.windows.get_mut(&h).unwrap().edit=e;});setup_fonts(h);if let Some(id)=w.id{SetWindowSubclass(e,Some(editor_proc),1,h as usize);SendMessageW(e,0x435,0,16*1024*1024);SendMessageW(e,0x445,0,1);color_editor(h,false);let note=read(|a|a.store.get(id).cloned()).unwrap();if !note.rtf.is_empty(){if !stream_in(e,&note.rtf,SF_RTF){SetWindowTextW(e,wide(&note.text).as_ptr());}}else{SetWindowTextW(e,wide(&note.text).as_ptr());}color_editor(h,true);SendMessageW(e,0x445,0,1);}else{SendMessageW(e,0x1501,0,wide(tr("Search...","Søg...")).as_ptr() as L);}edit(|a|{let w=a.windows.get_mut(&h).unwrap();w.loading=false;w.changed=false;});layout(h);}
// Preserve native sizing and the DWM shadow, but suppress the system border.
unsafe fn apply_frame(h:H){
    let dark=read(|a|a.store.dark) as i32;
    DwmSetWindowAttribute(h,20,&dark as *const _ as *const c_void,4);
    let border=DWMWA_COLOR_NONE;
    DwmSetWindowAttribute(h,DWMWA_BORDER_COLOR,&border as *const _ as *const c_void,4);
}
unsafe fn create(id:Option<u64>,mut r:[i32;4])->H{r[2]=r[2].clamp(240,3000);r[3]=r[3].clamp(200,3000);let rr=rect(r[0].clamp(-100000,100000),r[1].clamp(-100000,100000),r[2],r[3]);let mon=MonitorFromRect(&rr,2);let mut mi=MonitorInfo{size:std::mem::size_of::<MonitorInfo>() as u32,monitor:Rect::default(),work:Rect::default(),flags:0};if mon!=0&&GetMonitorInfoW(mon,&mut mi)!=0{r[2]=r[2].min((mi.work.right-mi.work.left).max(240));r[3]=r[3].min((mi.work.bottom-mi.work.top).max(200));r[0]=r[0].clamp(mi.work.left,(mi.work.right-r[2]).max(mi.work.left));r[1]=r[1].clamp(mi.work.top,(mi.work.bottom-r[3]).max(mi.work.top));}let inst=GetModuleHandleW(null());let p=id.unwrap_or(0) as usize as *mut c_void;let h=CreateWindowExW(WS_EX_APPWINDOW,wide("StickyNotesLite.Window").as_ptr(),wide("StickyNotesLite").as_ptr(),WS_POPUP|WS_THICKFRAME|WS_SYSMENU|WS_MINIMIZEBOX,r[0],r[1],r[2].clamp(240,3000),r[3].clamp(200,3000),0,0,inst,p);if h!=0{let corner=2i32;DwmSetWindowAttribute(h,33,&corner as *const _ as *const c_void,4);apply_frame(h);
        // Force Windows to recalculate the full-client custom frame before showing it.
        SetWindowPos(h,0,0,0,0,0,SWP_FRAMECHANGED|SWP_NOMOVE|SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE);
        ShowWindow(h,5);}h}
unsafe fn open_note(id:u64){if let Some(h)=read(|a|a.windows.iter().find(|(_,w)|w.id==Some(id)).map(|(h,_)|*h)){ShowWindow(h,9);SetForegroundWindow(h);if let Some(w)=window(h){SetFocus(w.edit);}return;}let Some(r)=read(|a|a.store.get(id).map(|n|n.rect))else{return;};let h=create(Some(id),r);if h!=0{edit(|a|a.store.get_mut(id).unwrap().open=true);dirty();SetForegroundWindow(h);if let Some(w)=window(h){SetFocus(w.edit);}}}
unsafe fn new_note(h:H){let mut r=Rect::default();GetWindowRect(h,&mut r);let x=if window(h).and_then(|w|w.id).is_some(){r.left+24}else{r.right+18};let y=r.top+4;let id=edit(|a|a.store.add(stamp(),[x,y,304,312]));open_note(id);invalidate(read(|a|a.list));dirty();}
unsafe fn geometry(h:H){let Some(w)=window(h)else{return;};if read(|a|a.startup)||w.loading{return;}let mut r=Rect::default();GetWindowRect(h,&mut r);let a=[r.left,r.top,r.right-r.left,r.bottom-r.top];if a[2]<100||a[3]<100||a[0]< -20000||a[1]< -20000{return;}let changed=edit(|s|{let target=if let Some(id)=w.id{if let Some(n)=s.store.get_mut(id){&mut n.rect}else{return false;}}else{&mut s.store.list_rect};if *target==a{false}else{*target=a;true}});if changed{dirty();}}
unsafe fn list_ids(h:H)->Vec<u64>{let q=window(h).map(|w|window_text(w.edit)).unwrap_or_default();read(|a|a.store.matching(&q))}
fn card_height(h:H,text:&str)->i32{let lines=text.lines().count().clamp(1,5) as i32;unsafe{scale(h,if text.is_empty(){57}else{(46+lines*19).clamp(78,133)})}}
unsafe fn list_cards(h:H)->Vec<(u64,i32,i32)>{let ids=list_ids(h);let mut y=0;read(|a|ids.into_iter().filter_map(|id|a.store.get(id).map(|n|{let height=card_height(h,&n.text);let r=(id,y,height);y+=height+scale(h,8);r})).collect())}
unsafe fn max_scroll(h:H)->i32{let r=client(h);let cards=list_cards(h);let total=cards.last().map(|(_,y,he)|y+he).unwrap_or(0);(total-(r.bottom-scale(h,130))).max(0)}
unsafe fn scroll(h:H,delta:i32){let max=max_scroll(h);edit(|a|{if let Some(w)=a.windows.get_mut(&h){w.scroll=(w.scroll+delta).clamp(0,max);}});invalidate(h);}
unsafe fn hit_card(h:H,p:Point)->Option<u64>{let w=window(h)?;if w.settings_open{return None;}let r=client(h);if p.y<scale(h,122)||p.x<scale(h,12)||p.x>r.right-scale(h,12){return None;}let y=p.y-scale(h,122)+w.scroll;list_cards(h).into_iter().find(|(_,top,he)|y>=*top&&y<*top+*he).map(|(id,_,_)|id)}
unsafe fn centered(dc:H,f:H,t:&str,r:Rect,c:u32){text(dc,f,t,r,c,DT_CENTER|DT_VCENTER|DT_SINGLELINE);}
// Keep the settings header fixed while the content scrolls on small windows.
unsafe fn settings_max_scroll(h: H) -> i32 {
    (scale(h, SETTINGS_HEIGHT) - (client(h).bottom - scale(h, 80)).max(1)).max(0)
}
unsafe fn settings_offset(h: H, w: Window) -> i32 {
    w.settings_scroll.clamp(0, settings_max_scroll(h))
}
unsafe fn settings_hit(h: H, p: Point) -> Option<usize> {
    let s = |n| scale(h, n);
    let r = client(h);
    if p.y < s(40) {
        if p.x < s(40) { return Some(100); }
        if p.x >= r.right - s(40) { return Some(101); }
        return None;
    }
    let w = window(h)?;
    if p.x < s(16) || p.x >= r.right - s(16) || p.y < s(80) || p.y >= r.bottom { return None; }
    settings_action_at(p.y - s(80) + settings_offset(h, w), s)
}
unsafe fn draw_settings(h: H, dc: H, w: Window) {
    let r = client(h);
    let s = |n| scale(h, n);
    let (_, bg, fg, muted, edge) = palette();
    let (dark, danish, confirm) = read(|a| (a.store.dark, a.store.danish, a.store.confirm));
    let accent = if dark { 0xe6b800 } else { 0x8a6700 };
    let pad = s(16);
    let width = r.right - 2 * pad;
    icons::draw(dc,h,Icon::Back,s(20), s(20), muted);
    icons::draw(dc,h,Icon::Close,r.right - s(20), s(20), muted);
    text(dc, w.bold, tr("Settings", "Indstillinger"), rect(pad, s(43), width, s(29)), fg, DT_SINGLELINE);
    if r.bottom <= s(80) || width <= 0 { return; }
    let saved = SaveDC(dc);
    IntersectClipRect(dc, 0, s(80), r.right, r.bottom);
    let offset = settings_offset(h, w);
    let y = |n| s(80) + s(n) - offset;
    // Section labels and grouped, rounded surfaces.
    for (top, label) in [(0, tr("Appearance", "Udseende")), (116, tr("Language", "Sprog")), (232, tr("Preferences", "Præferencer"))] {
        text(dc, w.font, label, rect(pad, y(top), width, s(24)), muted, DT_SINGLELINE | DT_VCENTER);
    }
    for (top, height) in [(28, 76), (144, 76), (260, 66)] {
        rounded(dc, rect(pad, y(top), width, s(height)), s(8), bg, bg);
    }
    for top in [66, 182] {
        fill(dc, rect(pad + s(12), y(top), width - s(24), s(1)), edge);
    }
    for (id, top, height) in SETTINGS_ROWS {
        let yy = y(top);
        let hh = s(top + height) - s(top);
        if yy + hh <= s(80) || yy >= r.bottom { continue; }
        if id <= 4 {
            let (label, selected) = match id {
                1 => (tr("Dark mode", "Mørkt tema"), dark),
                2 => (tr("Light mode", "Lyst tema"), !dark),
                3 => ("English", !danish),
                _ => ("Dansk", danish),
            };
            let cx = pad + s(21);
            let cy = yy + hh / 2;
            let radius = s(8);
            let outline = if selected { accent } else { muted };
            rounded(dc, rect(cx-radius, cy-radius, radius*2, radius*2), radius*2, bg, outline);
            if selected {
                let dot = s(4);
                rounded(dc, rect(cx-dot, cy-dot, dot*2, dot*2), dot*2, accent, accent);
            }
            text(dc, w.font, label, rect(pad+s(40), yy, width-s(52), hh), fg, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        } else if id == 5 {
            let sw = s(38);
            let sh = s(20);
            let sx = r.right - pad - s(12) - sw;
            let sy = yy + s(11);
            let track = if confirm { accent } else { edge };
            let knob = if confirm { if dark { 0x303030 } else { 0xffffff } } else { muted };
            rounded(dc, rect(sx, sy, sw, sh), sh, track, if confirm { accent } else { muted });
            let d = s(12);
            let kx = if confirm { sx + sw - s(4) - d } else { sx + s(4) };
            rounded(dc, rect(kx, sy+(sh-d)/2, d, d), d, knob, knob);
            text(dc, w.font, tr("Confirm deletion", "Bekræft sletning"), rect(pad+s(12), yy+s(6), sx-pad-s(20), s(28)), fg, DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
            text(dc, w.small, tr("Ask before deleting a note.", "Spørg, før en note slettes."), rect(pad+s(12), yy+s(36), width-s(24), s(18)), muted, DT_SINGLELINE | DT_END_ELLIPSIS);
        } else {
            rounded(dc, rect(pad, yy, width, hh), s(8), bg, edge);
            centered(dc, w.font, tr("Exit Sticky Notes", "Afslut Sticky Notes"), rect(pad+s(6), yy, width-s(12), hh), fg);
        }
    }
    centered(dc, w.small, concat!("StickyNotesLite ", env!("CARGO_PKG_VERSION")), rect(pad, y(402), width, s(22)), muted);
    RestoreDC(dc, saved);
    let max = settings_max_scroll(h);
    if max > 0 {
        let view = (r.bottom - s(80)).max(1);
        let thumb = (view * view / (view + max)).max(s(14)).min(view);
        let yy = s(80) + (view - thumb) * offset / max;
        fill(dc, rect(r.right-s(7), yy, s(3), thumb), muted);
    }
}
unsafe fn apply_settings_action(cmd:usize){match cmd{1..=5=>{edit(|a|match cmd{1=>a.store.dark=true,2=>a.store.dark=false,3=>a.store.danish=false,4=>a.store.danish=true,5=>a.store.confirm=!a.store.confirm,_=>{}});let hs=read(|a|a.windows.keys().copied().collect::<Vec<_>>());for h in hs{if cmd<=2{if let Some(w)=window(h){if w.id.is_some(){edit(|a|a.windows.get_mut(&h).unwrap().loading=true);color_editor(h,true);edit(|a|{let v=a.windows.get_mut(&h).unwrap();v.loading=false;v.changed=true;});}setup_fonts(h);apply_frame(h);}}if let Some(w)=window(h){if w.id.is_none(){SendMessageW(w.edit,0x1501,0,wide(tr("Search...","Søg...")).as_ptr() as L);}else{invalidate(w.edit);}}invalidate(h);}dirty();},6=>exit_app(),_=>{}}}
unsafe fn set_settings_page(h:H,open:bool,focus_search:bool){let Some(w)=window(h)else{return;};if w.id.is_some()||w.settings_open==open{return;}edit(|a|{let v=a.windows.get_mut(&h).unwrap();v.settings_open=open;if open{v.settings_scroll=0;}});layout(h);invalidate(h);if open{SetFocus(h);}else if focus_search{SetFocus(w.edit);}}

unsafe fn draw_note_menu(h:H,dc:H,w:Window,width:i32,color:usize){
    let s=|n|scale(h,n);let row=s(50);let dark=read(|a|a.store.dark);
    let (panel,fg,shadow)=if dark{(0x383838,0xeeeeee,0x292929)}else{(0xf5f5f5,0x242424,0xd4d4d4)};
    fill(dc,rect(0,0,width,row*3),panel);
    for (i,&c) in COLORS.iter().enumerate(){
        let x=width*i as i32/7;let end=width*(i as i32+1)/7;
        fill(dc,rect(x,0,end-x,row),c);
        if i==color {
            let ink=if i==6{0xf2f2f2}else{0x282828};
            icons::draw(dc,h,Icon::Check,(x+end)/2,row/2,ink);
        }
    }
    let x=s(24);
    icons::draw(dc,h,Icon::Notes,x,row+row/2,fg);
    text(dc,w.font,tr("Notes list","Noteliste"),rect(s(48),row,width-s(52),row),fg,DT_SINGLELINE|DT_VCENTER);
    icons::draw(dc,h,Icon::Trash,x,row*2+row/2,fg);
    text(dc,w.font,tr("Delete note","Slet noten"),rect(s(48),row*2,width-s(52),row),fg,DT_SINGLELINE|DT_VCENTER);
    fill(dc,rect(0,row*3,width,s(2)),shadow);
}
unsafe fn paint(h:H,dc:H){let Some(w)=window(h)else{return;};let r=client(h);let s=|n|scale(h,n);let (base,bg,fg,muted,edge)=palette();fill(dc,r,base);if let Some(id)=w.id{let color_index=read(|a|a.store.get(id).map(|n|n.color).unwrap_or(0));let color=COLORS[color_index];let header_ink=if color_index==6{0xeeeeee}else{0x242424};fill(dc,rect(0,0,r.right,s(32)),color);fill(dc,rect(0,s(32),r.right,r.bottom-s(32)),bg);icons::draw(dc,h,Icon::Add,s(16),s(16),header_ink);icons::draw(dc,h,Icon::More,r.right-s(48),s(16),header_ink);icons::draw(dc,h,Icon::Close,r.right-s(16),s(16),header_ink);let muted=if w.menu_open{if read(|a|a.store.dark){0x777777}else{0xa0a0a0}}else{muted};let top=r.bottom-s(38);fill(dc,rect(0,top,r.right,s(1)),edge);for (i,kind) in icons::TOOLBAR.iter().copied().enumerate(){
        let (left,right)=toolbar_bounds(r.right,s(42),i);
        icons::draw(dc,h,kind,(left+right)/2,top+s(19),muted);
    }if w.menu_open{draw_note_menu(h,dc,w,r.right,color_index);}} else if w.settings_open { draw_settings(h, dc, w); }else{icons::draw(dc,h,Icon::Add,s(20),s(20),muted);icons::draw(dc,h,Icon::Settings,r.right-s(61),s(20),muted);icons::draw(dc,h,Icon::Close,r.right-s(20),s(20),muted);text(dc,w.bold,"Sticky Notes",rect(s(12),s(44),r.right-s(24),s(29)),fg,DT_SINGLELINE);fill(dc,rect(s(12),s(76),r.right-s(24),s(32)),edge);icons::draw(dc,h,Icon::Search,r.right-s(28),s(92),muted);let max=max_scroll(h);let offset=w.scroll.clamp(0,max);let saved=SaveDC(dc);IntersectClipRect(dc,s(10),s(122),r.right-s(8),r.bottom);let now=stamp();let cards=list_cards(h);let entries=read(|a|cards.iter().filter_map(|(id,y,he)|{let y=s(122)+*y-offset;if y+he<s(122)||y>r.bottom{return None;}a.store.get(*id).map(|n|(y,*he,n.color,n.stamp.clone(),n.text.chars().take(400).collect::<String>()))}).collect::<Vec<_>>());for (y,he,c,time,t) in entries{let x=s(12);let width=r.right-s(24);let accent=COLORS[c];let date_ink=if c==6{muted}else{accent};fill(dc,rect(x,y,width,he),bg);fill(dc,rect(x,y,width,s(3)),accent);text(dc,w.small,&display_stamp(&time,&now),rect(x+s(8),y+s(8),width-s(16),s(15)),date_ink,DT_RIGHT|DT_SINGLELINE);let content=if t.is_empty(){tr("Take a note...","Tag en note...")}else{&t};text(dc,w.font,content,rect(x+s(15),y+s(25),width-s(30),(he-s(32)).max(1)),if t.is_empty(){muted}else{fg},DT_WORDBREAK|DT_END_ELLIPSIS);}RestoreDC(dc,saved);if max>0{let view=(r.bottom-s(122)).max(1);let thumb=(view*view/(view+max)).max(s(20));let y=s(122)+(view-thumb)*offset/max;fill(dc,rect(r.right-s(5),y,s(3),thumb),muted);}}}
unsafe fn draw(h:H){let mut ps:Paint=std::mem::zeroed();let dc=BeginPaint(h,&mut ps);let r=client(h);if r.right>0&&r.bottom>0{let mem=CreateCompatibleDC(dc);let bmp=CreateCompatibleBitmap(dc,r.right,r.bottom);if mem!=0&&bmp!=0{let old=SelectObject(mem,bmp);paint(h,mem);BitBlt(dc,0,0,r.right,r.bottom,mem,0,0,0x00cc0020);SelectObject(mem,old);}else{paint(h,dc);}if bmp!=0{DeleteObject(bmp);}if mem!=0{DeleteDC(mem);}}EndPaint(h,&ps);}
unsafe fn menu(h:H,p:Point,items:&[(usize,&str,u32)])->u32{let m=CreatePopupMenu();if m==0{return 0;}for (id,t,flags) in items{AppendMenuW(m,*flags,*id,if *flags==0x800{null()}else{wide(t).as_ptr()});}let mut p=p;ClientToScreen(h,&mut p);let cmd=TrackPopupMenu(m,0x0102,p.x,p.y,0,h,null());DestroyMenu(m);cmd}
unsafe fn delete_note(h:H,id:u64){if read(|a|a.store.confirm)&&MessageBoxW(h,wide(tr("Delete this note? This cannot be undone.","Slet denne note? Dette kan ikke fortrydes.")).as_ptr(),wide("Sticky Notes").as_ptr(),0x34)!=6{return;}let note_h=read(|a|a.windows.iter().find(|(_,w)|w.id==Some(id)).map(|(h,_)|*h));edit(|a|{a.store.notes.retain(|n|n.id!=id);if let Some(h)=note_h{if let Some(w)=a.windows.get_mut(&h){w.changed=false;}}});if let Some(h)=note_h{DestroyWindow(h);}let list=read(|a|a.list);ShowWindow(list,5);scroll(list,0);dirty();save();}
unsafe fn show_list(){let l=read(|a|a.list);set_settings_page(l,false,false);ShowWindow(l,9);SetForegroundWindow(l);invalidate(l);}
unsafe fn set_note_menu(h:H,open:bool,focus_editor:bool){
    let Some(w)=window(h)else{return;};if w.id.is_none()||w.menu_open==open{return;}
    edit(|a|a.windows.get_mut(&h).unwrap().menu_open=open);
    layout(h);
    if open{SetFocus(h);}else if focus_editor{SetFocus(w.edit);}
}
unsafe fn set_note_color(id:u64,color:usize){
    if color>=COLORS.len(){return;}
    edit(|a|{if let Some(n)=a.store.get_mut(id){n.color=color;}});
    let hs=read(|a|a.windows.iter().filter(|(_,w)|w.id==Some(id)||w.id.is_none()).map(|(h,_)|*h).collect::<Vec<_>>());
    for h in hs{invalidate(h);}dirty();
}
unsafe fn inline_menu_click(h:H,id:u64,p:Point){
    let row=scale(h,50);let action=note_menu_hit(client(h).right,row,p.x,p.y);
    match action{
        Some(color @ 0..=6)=>{set_note_color(id,color);set_note_menu(h,false,true);},
        Some(7)=>{set_note_menu(h,false,false);show_list();},
        Some(8)=>{set_note_menu(h,false,false);delete_note(h,id);},
        _=>set_note_menu(h,false,true),
    }
}
unsafe fn note_menu(h:H,id:u64,p:Point){let names=[tr("Yellow","Gul"),tr("Green","Grøn"),tr("Pink","Pink"),tr("Purple","Lilla"),tr("Blue","Blå"),tr("Gray","Grå"),tr("Charcoal","Mørkegrå")];let current=read(|a|a.store.get(id).map(|n|n.color).unwrap_or(0));let mut items=names.iter().enumerate().map(|(i,n)|(100+i,*n,if i==current{8}else{0})).collect::<Vec<_>>();items.extend([(0,"",0x800),(1,tr("Notes list","Noteliste"),0),(2,tr("Delete note","Slet note"),0)]);match menu(h,p,&items){1=>show_list(),2=>delete_note(h,id),n @ 100..=106=>set_note_color(id,(n-100) as usize),_=>{}}}
unsafe fn settings(h:H,_p:Point){set_settings_page(h,true,false);} 
unsafe fn format(h:H,index:usize){let Some(w)=window(h)else{return;};if w.id.is_none(){return;}SetFocus(w.edit);if index<4{let bit=1u32<<index;let mut cf:CharFormat=std::mem::zeroed();cf.size=std::mem::size_of::<CharFormat>() as u32;SendMessageW(w.edit,EM_GETCHARFORMAT,1,&mut cf as *mut _ as L);let on=cf.mask&bit!=0&&cf.effects&bit!=0;cf.mask=bit;cf.effects=if on{0}else{bit};SendMessageW(w.edit,EM_SETCHARFORMAT,1,&cf as *const _ as L);}else if index==4{let mut pf:ParaFormat=std::mem::zeroed();pf.size=std::mem::size_of::<ParaFormat>() as u32;SendMessageW(w.edit,EM_GETPARAFORMAT,0,&mut pf as *mut _ as L);let on=pf.numbering==1;pf.mask=0x20|0x4;pf.numbering=if on{0}else{1};pf.offset=if on{0}else{240};SendMessageW(w.edit,EM_SETPARAFORMAT,0,&pf as *const _ as L);}else{insert_image(h,w.edit);}changed(h);}
fn dimensions(b:&[u8])->Option<(&'static str,u32,u32)>{if b.len()>=24&&b.starts_with(b"\x89PNG\r\n\x1a\n"){return Some(("pngblip",u32::from_be_bytes(b[16..20].try_into().ok()?),u32::from_be_bytes(b[20..24].try_into().ok()?)));}if b.starts_with(&[0xff,0xd8]){let mut i=2;while i+4<=b.len(){if b[i]!=0xff{break;}while i<b.len()&&b[i]==0xff{i+=1;}if i>=b.len(){break;}let marker=b[i];i+=1;if marker==0xda||marker==0xd9{break;}if marker==0x01||(0xd0..=0xd7).contains(&marker){continue;}if i+2>b.len(){break;}let len=u16::from_be_bytes([b[i],b[i+1]]) as usize;if len<2||i+len>b.len(){break;}if matches!(marker,0xc0..=0xc3|0xc5..=0xc7|0xc9..=0xcb|0xcd..=0xcf)&&len>=7{return Some(("jpegblip",u16::from_be_bytes([b[i+5],b[i+6]]) as u32,u16::from_be_bytes([b[i+3],b[i+4]]) as u32));}i+=len;}}None}
unsafe fn insert_image(h:H,e:H){let filter=wide("Images (*.png;*.jpg;*.jpeg)\0*.png;*.jpg;*.jpeg\0All files\0*.*\0");let mut path=[0u16;32768];let mut f:OpenFile=std::mem::zeroed();f.size=std::mem::size_of::<OpenFile>() as u32;f.owner=h;f.filter=filter.as_ptr();f.file=path.as_mut_ptr();f.max_file=path.len() as u32;f.flags=0x1000|0x800|0x80000|0x8;if GetOpenFileNameW(&mut f)==0{return;}let len=path.iter().position(|&x|x==0).unwrap_or(path.len());use std::os::windows::ffi::OsStringExt;let path=PathBuf::from(std::ffi::OsString::from_wide(&path[..len]));let result=(||{if fs::metadata(&path).ok()?.len()>8*1024*1024{return None;}let b=fs::read(path).ok()?;let (kind,w,he)=dimensions(&b)?;if w==0||he==0||w>12000||he>12000{return None;}let view=(client(e).right-10).max(80) as u32;let tw=w.min(view);let th=(he as u64*tw as u64/w as u64).max(1);let mut rtf=format!("{{\\rtf1\\ansi {{\\pict\\{}\\picw{}\\pich{}\\picwgoal{}\\pichgoal{} ",kind,w,he,tw*15,th*15).into_bytes();let hex=b"0123456789abcdef";rtf.reserve(b.len()*2+4);for c in b{rtf.push(hex[(c>>4) as usize]);rtf.push(hex[(c&15) as usize]);}rtf.extend(b"}}");if stream_in(e,&rtf,SF_RTF|SFF_SELECTION){Some(())}else{None}})();if result.is_none(){MessageBoxW(h,wide(tr("Could not insert the image. Select a PNG or JPEG under 8 MB.","Kunne ikke indsætte billedet. Vælg PNG eller JPEG under 8 MB.")).as_ptr(),wide("Sticky Notes").as_ptr(),0x30);}SetFocus(e);}
unsafe fn exit_app(){save();if read(|a|a.dirty){let list=read(|a|a.list);if MessageBoxW(list,wide(tr("Some changes could not be saved. Exit anyway?","Nogle ændringer kunne ikke gemmes. Afslut alligevel?")).as_ptr(),wide("Sticky Notes").as_ptr(),0x34)!=6{return;}}PostQuitMessage(0);}
unsafe fn close(h:H){let Some(w)=window(h)else{return;};if let Some(id)=w.id{capture(h);if window(h).map(|w|w.changed).unwrap_or(false){MessageBoxW(h,wide("Could not capture note content.").as_ptr(),wide("Sticky Notes").as_ptr(),0x30);return;}edit(|a|{if let Some(n)=a.store.get_mut(id){n.open=false;}});dirty();save();if read(|a|a.dirty){edit(|a|{if let Some(n)=a.store.get_mut(id){n.open=true;}});return;}DestroyWindow(h);let list=read(|a|a.list);if IsWindowVisible(list)==0&&!read(|a|a.windows.values().any(|w|w.id.is_some())){exit_app();}}else{save();if read(|a|a.windows.values().any(|w|w.id.is_some())){ShowWindow(h,0);}else{exit_app();}}}
unsafe extern "system" fn proc(h:H,m:u32,w:W,l:L)->R{match m{
 WM_NCCREATE=>{let c=&*(l as *const Create);let id=c.param as usize as u64;edit(|a|{a.windows.insert(h,Window{id:if id==0{None}else{Some(id)},loading:true,..Window::default()});if id==0{a.list=h;}});return 1;},
 // The entire window is our client area, including the native sizing margins.
 WM_NCCALCSIZE=>return 0,
 WM_NCPAINT=>return 0,
 // Keep standard activation semantics but prevent DefWindowProc from repainting
 // the old non-client frame when focus switches between windows.
 WM_NCACTIVATE=>return DefWindowProcW(h,m,w,-1),
 WM_CREATE=>{setup(h);if window(h).map(|w|w.edit==0).unwrap_or(true){return -1;}return 0;},
 WM_GETMINMAXINFO=>{let p=&mut *(l as *mut MinMax);p.min_track=Point{x:scale(h,250),y:scale(h,210)};return 0;},
 WM_NCHITTEST=>{let mut p=xy(l);ScreenToClient(h,&mut p);let r=client(h);let b=scale(h,5);let left=p.x<b;let right=p.x>=r.right-b;let top=p.y<b;let bottom=p.y>=r.bottom-b;return if top&&left{13}else if top&&right{14}else if bottom&&left{16}else if bottom&&right{17}else if left{10}else if right{11}else if top{12}else if bottom{15}else if let Some(win)=window(h){let bar=scale(h,if win.id.is_some(){32}else{40});if !win.menu_open&&p.y<bar&&p.x>=scale(h,if win.id.is_some(){36}else if win.settings_open{40}else{42})&&p.x<r.right-scale(h,if win.id.is_some(){68}else if win.settings_open{40}else{84}){2}else{1}}else{1};},
 WM_ERASEBKGND=>return 1,
 WM_PAINT=>{draw(h);return 0;},
 WM_SIZE=>{if w!=1{layout(h);geometry(h);}return 0;},
 WM_MOVE=>{geometry(h);return 0;},
 WM_DPICHANGED=>{let r=*(l as *const Rect);SetWindowPos(h,0,r.left,r.top,r.right-r.left,r.bottom-r.top,0x14);setup_fonts(h);layout(h);return 0;},
 WM_SETFOCUS=>{if let Some(v)=window(h){if v.id.is_some()&&!v.menu_open{SetFocus(v.edit);}else if v.id.is_none()&&!v.settings_open{SetFocus(v.edit);}}return 0;},
 WM_ACTIVATE=>{if w&0xffff==0&&window(h).map(|v|v.menu_open).unwrap_or(false){set_note_menu(h,false,false);}},
 WM_CTLCOLOREDIT=>{if let Some(v)=window(h){let (_,bg,fg,_,edge)=palette();SetTextColor(w as H,rgb(fg));SetBkColor(w as H,rgb(if v.id.is_some(){bg}else{edge}));return v.brush;}},
 WM_COMMAND=>{if (w&0xffff)==101&&(w>>16)&0xffff==0x300{if let Some(v)=window(h){if v.id.is_some(){changed(h);}else{edit(|a|a.windows.get_mut(&h).unwrap().scroll=0);invalidate(h);}}return 0;}},
 WM_TIMER=>{if w==SAVE{save();return 0;}},
 WM_LBUTTONDOWN=>{let Some(v)=window(h)else{return 0;};let p=xy(l);let r=client(h);let s=|n|scale(h,n);if let Some(id)=v.id{if v.menu_open{inline_menu_click(h,id,p);return 0;}if p.y<s(32){if p.x<s(36){new_note(h);}else if p.x>=r.right-s(35){close(h);}else if p.x>=r.right-s(68){set_note_menu(h,true,false);}}else if p.y>=r.bottom-s(38){if let Some(i)=toolbar_hit(r.right,s(42),p.x){format(h,i);}}else{SetFocus(v.edit);}}else if v.settings_open{match settings_hit(h,p){Some(100)=>set_settings_page(h,false,true),Some(101)=>close(h),Some(cmd @ 1..=6)=>apply_settings_action(cmd),_=>{}}}else if p.y<s(40){if p.x<s(42){new_note(h);}else if p.x>=r.right-s(40){close(h);}else if p.x>=r.right-s(84){settings(h,Point{x:r.right-s(170),y:s(40)});}}else if p.y>=s(76)&&p.y<s(108){SetFocus(v.edit);}else if p.x>=r.right-s(10)&&p.y>=s(122){edit(|a|{let v=a.windows.get_mut(&h).unwrap();v.dragging=true;v.drag_y=p.y;v.drag_scroll=v.scroll;});SetCapture(h);}else if let Some(id)=hit_card(h,p){open_note(id);}return 0;},
 WM_MOUSEMOVE=>{if let Some(v)=window(h){if v.dragging&&!v.settings_open{let max=max_scroll(h);let view=(client(h).bottom-scale(h,122)).max(1);let thumb=(view*view/(view+max)).max(scale(h,20));let delta=xy(l).y-v.drag_y;let pos=(v.drag_scroll+delta*max/(view-thumb).max(1)).clamp(0,max);edit(|a|a.windows.get_mut(&h).unwrap().scroll=pos);invalidate(h);}}return 0;},
 WM_LBUTTONUP|WM_CAPTURECHANGED=>{if window(h).map(|v|v.dragging).unwrap_or(false){edit(|a|a.windows.get_mut(&h).unwrap().dragging=false);if GetCapture()==h{ReleaseCapture();}}return 0;},
 WM_RBUTTONUP=>{let p=xy(l);if let Some(v)=window(h){if v.id.is_some(){set_note_menu(h,!v.menu_open,true);}else if let Some(id)=hit_card(h,p){let cmd=menu(h,p,&[(1,tr("Open note","Åbn note"),0),(2,tr("Delete note","Slet note"),0),(3,tr("Change color","Skift farve"),0)]);match cmd{1=>open_note(id),2=>delete_note(h,id),3=>note_menu(h,id,p),_=>{}}}}return 0;},
 WM_MOUSEWHEEL=>{if let Some(v)=window(h){if v.id.is_none(){let delta=((w>>16) as u16 as i16) as i32;let step=-delta*scale(h,48)/120;if v.settings_open{let pos=(settings_offset(h,v)+step).clamp(0,settings_max_scroll(h));edit(|a|a.windows.get_mut(&h).unwrap().settings_scroll=pos);invalidate(h);}else{scroll(h,step);}return 0;}}},
 WM_CLOSE=>{close(h);return 0;},
 WM_DESTROY=>{return 0;},
 WM_NCDESTROY=>{if let Some(v)=edit(|a|a.windows.remove(&h)){for obj in [v.font,v.bold,v.small,v.brush]{if obj!=0{DeleteObject(obj);}}}},
 _=>{}
 }DefWindowProcW(h,m,w,l)}
unsafe fn shortcuts(m:&Msg)->bool{if m.message!=WM_KEYDOWN{return false;}let h=if window(m.hwnd).is_some(){m.hwnd}else{GetParent(m.hwnd)};let Some(v)=window(h)else{return false;};if v.menu_open{if m.w==0x1b{set_note_menu(h,false,true);}return true;}if v.settings_open{match m.w as u32{0x1b=>{set_settings_page(h,false,true);return true;},0x57 if GetKeyState(0x11)<0=>{close(h);return true;},_=>{}}}let ctrl=GetKeyState(0x11)<0;if !ctrl{return false;}match m.w as u32{0x4e=>new_note(h),0x46=>{show_list();let list=read(|a|a.list);if let Some(w)=window(list){set_settings_page(list,false,false);SetFocus(w.edit);}},0x57=>close(h),0x53=>save(),0x42 if v.id.is_some()=>format(h,0),0x49 if v.id.is_some()=>format(h,1),0x55 if v.id.is_some()=>format(h,2),0x54 if v.id.is_some()=>format(h,3),0x4c if v.id.is_some()=>format(h,4),_=>return false}true}
pub unsafe fn run(){SetProcessDpiAwarenessContext(-4);
    // Stable shell identity before creating any top-level windows.
    let _=SetCurrentProcessExplicitAppUserModelID(wide("Simonfas.StickyNotesLite").as_ptr());let _=OleInitialize(null_mut());let mutex=CreateMutexW(null(),0,wide("Local\\StickyNotesLite.SingleInstance.v1").as_ptr());if mutex!=0&&GetLastError()==183{MessageBoxW(0,wide("Sticky Notes is already running.").as_ptr(),wide("Sticky Notes").as_ptr(),0x40);CloseHandle(mutex);return;}if LoadLibraryW(wide("Msftedit.dll").as_ptr())==0{MessageBoxW(0,wide("Windows RichEdit could not be loaded.").as_ptr(),wide("Sticky Notes").as_ptr(),0x10);return;}let root=std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("StickyNotesLite");let path=root.join("notes.dat");let store=if path.exists(){match fs::metadata(&path).and_then(|m|if m.len()>MAX_FILE as u64{Err(std::io::Error::new(std::io::ErrorKind::InvalidData,"File too large"))}else{fs::read(&path)}).and_then(|b|Store::decode(&b)){Ok(s)=>s,Err(e)=>{MessageBoxW(0,wide(&format!("Could not read the notes database. It has not been overwritten.\n{}\n{}",path.display(),e)).as_ptr(),wide("Sticky Notes").as_ptr(),0x10);return;}}}else{Store::default()};let first=!path.exists();let list_rect=store.list_rect;APP.with(|a|*a.borrow_mut()=Some(App{store,windows:HashMap::new(),list:0,path,dirty:false,warned:false,startup:true}));let cls_name=wide("StickyNotesLite.Window");let inst=GetModuleHandleW(null());let cls=Class{size:std::mem::size_of::<Class>() as u32,style:0x0008,proc:Some(proc),cls_extra:0,wnd_extra:0,instance:inst,icon:{let i=LoadIconW(inst,101 as *const u16);if i!=0{i}else{LoadIconW(0,32512 as *const u16)}},cursor:LoadCursorW(0,32512 as *const u16),background:0,menu:null(),name:cls_name.as_ptr(),small_icon:0};if RegisterClassExW(&cls)==0{return;}let h=create(None,list_rect);if h==0{return;}let ids=read(|a|a.store.notes.iter().filter(|n|n.open).map(|n|n.id).collect::<Vec<_>>());for id in ids.into_iter().rev(){open_note(id);}edit(|a|a.startup=false);if first{new_note(h);}let mut msg:Msg=std::mem::zeroed();while GetMessageW(&mut msg,0,0,0)>0{if !shortcuts(&msg){TranslateMessage(&msg);DispatchMessageW(&msg);}}if mutex!=0{CloseHandle(mutex);}OleUninitialize();}

unsafe extern "system" fn editor_proc(e:H,m:u32,w:W,l:L,sub:usize,parent:usize)->R{if m==WM_NCDESTROY{RemoveWindowSubclass(e,Some(editor_proc),sub);return DefSubclassProc(e,m,w,l);}if m==WM_LBUTTONDOWN&&window(parent as H).map(|v|v.menu_open).unwrap_or(false){set_note_menu(parent as H,false,true);return 0;}let result=DefSubclassProc(e,m,w,l);if m==WM_PAINT&&GetWindowTextLengthW(e)==0{if let Some(v)=window(parent as H){let dc=GetDC(e);if dc!=0{let (_,_,_,muted,_)=palette();let r=client(e);let pad=scale(parent as H,1);text(dc,v.font,tr("Take a note...","Tag en note..."),rect(pad,pad,r.right-pad,scale(parent as H,24)),muted,DT_SINGLELINE);ReleaseDC(e,dc);}}}result}
