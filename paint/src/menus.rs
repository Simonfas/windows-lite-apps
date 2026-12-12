// Native TrackPopupMenu with owner-drawn rows. Windows retains keyboard navigation,
// popup placement, capture and dismissal. Drawing is independent of APP's modal borrow.
#[repr(C)]struct MenuInfo {size:u32,mask:u32,style:u32,max_height:u32,background:H,context_help:u32,data:usize}
#[repr(C)]struct MenuMeasure {kind:u32,control_id:u32,item_id:u32,width:u32,height:u32,data:usize}
#[repr(C)]struct MenuDraw {kind:u32,control_id:u32,item_id:u32,action:u32,state:u32,hwnd:H,dc:H,rect:R,data:usize}
struct MenuEntry {label:String,shortcut:String,flags:u32,separator:bool,dark:bool,font:H,width:u32}
unsafe fn show_menu(hwnd:H,at:Pt,items:&[(u32,&str,u32)],dark:bool,font:H)->u32 {
    let menu=CreatePopupMenu();if menu==0{return 0}
    let theme=Theme::new(dark);
    let brush=CreateSolidBrush(color(theme.ribbon));
    let info=MenuInfo{size:size_of::<MenuInfo>()as u32,mask:2,style:0,max_height:0,background:brush,context_help:0,data:0};
    SetMenuInfo(menu,&info);
    let dc=GetDC(hwnd);let old=if dc!=0{SelectObject(dc,font)}else{0};
    let measure=|s:&str|->i32{let w=wide(s);let mut p=Point::default();if dc!=0{GetTextExtentPoint32W(dc,w.as_ptr(),(w.len()-1)as i32,&mut p);p.x}else{s.chars().count() as i32*8}};
    let width=items.iter().map(|(_,s,_)|{let (a,b)=s.split_once('\t').unwrap_or((*s,""));measure(a)+measure(b)+if b.is_empty(){58}else{88}}).max().unwrap_or(220).clamp(210,570)as u32;
    if dc!=0{SelectObject(dc,old);ReleaseDC(hwnd,dc);}
    let entries:Vec<MenuEntry>=items.iter().map(|(id,s,flags)|{let (label,shortcut)=s.split_once('\t').unwrap_or((*s,""));MenuEntry{label:label.into(),shortcut:shortcut.into(),flags:*flags,separator:*id==0,dark,font,width}}).collect();
    // Entries stay at stable addresses until TrackPopupMenu returns and the HMENU is destroyed.
    for ((id,_,flags),entry) in items.iter().zip(entries.iter()) {
        let flags=0x100|if *id==0{0x3}else{*flags};
        AppendMenuW(menu,flags,*id as W,entry as *const MenuEntry as *const u16);
    }
    let mut p=Point{x:at.x,y:at.y};ClientToScreen(hwnd,&mut p);
    let result=TrackPopupMenu(menu,0x100|0x80|2,p.x,p.y,0,hwnd,null())as u32;
    DestroyMenu(menu);if brush!=0{DeleteObject(brush);}result
}
unsafe fn measure_menu(l:L)->bool {
    let m=&mut *(l as *mut MenuMeasure);if m.kind!=1||m.data==0{return false}
    let e=&*(m.data as *const MenuEntry);m.width=e.width;m.height=if e.separator{9}else{31};true
}
unsafe fn draw_menu(l:L)->bool {
    let d=&*(l as *const MenuDraw);if d.kind!=1||d.data==0{return false}
    let e=&*(d.data as *const MenuEntry);let t=Theme::new(e.dark);let r=d.rect;let dc=d.dc;
    let save=SaveDC(dc);IntersectClipRect(dc,r.left,r.top,r.right,r.bottom);
    let disabled=e.flags&3!=0||d.state&0x6!=0;let selected=d.state&1!=0&&!disabled;
    fill(dc,r,t.ribbon);
    if e.separator{let y=(r.top+r.bottom)/2;line(dc,Pt::new(r.left+10,y),Pt::new(r.right-10,y),t.border,1,0);RestoreDC(dc,save);return true}
    if selected{fill(dc,R::new(r.left+3,r.top+2,r.w()-6,r.h()-4),t.selected)}
    SelectObject(dc,e.font);let fg=if disabled{t.muted}else{t.fg};
    if e.flags&8!=0||d.state&8!=0{let x=r.left+14;let y=(r.top+r.bottom)/2;line(dc,Pt::new(x-5,y),Pt::new(x-1,y+4),t.accent,1,0);line(dc,Pt::new(x-1,y+4),Pt::new(x+6,y-5),t.accent,1,0);}
    let shortcut_width=if e.shortcut.is_empty(){0}else{let w=wide(&e.shortcut);let mut sz=Point::default();GetTextExtentPoint32W(dc,w.as_ptr(),(w.len()-1)as i32,&mut sz);sz.x+20};
    text(dc,R::new(r.left+32,r.top,r.w()-46-shortcut_width,r.h()),&e.label,fg,false);
    if shortcut_width>0{let mut rect=R::new(r.right-shortcut_width,r.top,shortcut_width-12,r.h());let w=wide(&e.shortcut);SetBkMode(dc,1);SetTextColor(dc,color(t.muted));DrawTextW(dc,w.as_ptr(),(w.len()-1)as i32,&mut rect,0x20|4|2|0x800);}
    RestoreDC(dc,save);true
}
