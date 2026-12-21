//! Classic Windows desktop shell using operating-system menus and window chrome.
//! The thin blue document accent and compact status bar are Lite-specific.
use super::*;

#[repr(C)]
struct Paint {
    dc: H, erase: i32, rect: Rect, restore: i32, update: i32, reserved: [u8; 32],
}
#[repr(C)]
struct MinMaxInfo {
    reserved: Point, max_size: Point, max_position: Point, min_track: Point, max_track: Point,
}

#[link(name = "user32")]
extern "system" {
    fn BeginPaint(h: H, p: *mut Paint) -> H;
    fn EndPaint(h: H, p: *const Paint) -> i32;
    fn DrawTextW(dc: H, s: *const u16, n: i32, r: *mut Rect, f: u32) -> i32;
    fn GetDpiForWindow(h: H) -> u32;
    fn SetProcessDpiAwarenessContext(v: H) -> i32;
    fn SetProcessDPIAware() -> i32;
    fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, ht: i32, flags: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn SelectObject(dc: H, o: H) -> H;
    fn SetBkMode(dc: H, mode: i32) -> i32;
}

pub(super) const ACCENT_HEIGHT: i32 = 3;
pub(super) const STATUS_HEIGHT: i32 = 28;
pub(super) const ABOUT: usize = 240;
pub(super) const HELP: usize = 241;
pub(super) const DOCUMENT_FIRST: usize = 1000;
pub(super) const DOCUMENT_LAST: usize = 0xDFFF;

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
    Rect { left, top, right, bottom }
}
unsafe fn client(h: H) -> Rect {
    let mut r = rect(0, 0, 0, 0);
    GetClientRect(h, &mut r);
    r
}
pub(super) unsafe fn scale(h: H, v: i32) -> i32 {
    (v * GetDpiForWindow(h).max(96) as i32 + 48) / 96
}
pub(super) unsafe fn init() {
    // Per-monitor V2 is supported on Windows 10 1703 and later.
    if SetProcessDpiAwarenessContext(-4isize as H) == 0 { SetProcessDPIAware(); }
}
pub(super) unsafe fn invalidate_bottom(h: H) {
    let r = client(h);
    InvalidateRect(h, &rect(0, (r.bottom - scale(h, STATUS_HEIGHT)).max(0), r.right, r.bottom), 0);
}
unsafe fn separator(m: H) { AppendMenuW(m, 0x800, 0, ptr::null()); }
unsafe fn disabled(m: H, s: &str) { AppendMenuW(m, 1, 0, wide(s).as_ptr()); }
fn escaped(s: &str) -> String { s.replace('&', "&&") }

pub(super) unsafe fn rebuild_menu(a: &App) {
    let da = a.da();
    let t = |en, dk| tr(da, en, dk);
    let menu = CreateMenu();
    if menu.is_null() { return; }
    let file = sub(menu, t("&File", "&Filer"));
    for (id, en, dk) in [
        (NEW, "&New document\tCtrl+N", "&Nyt dokument\tCtrl+N"),
        (NEW_WIN, "New &window\tCtrl+Shift+N", "Nyt &vindue\tCtrl+Shift+N"),
        (OPEN, "&Open...\tCtrl+O", "&Åbn...\tCtrl+O"),
    ] { menu_item(file, id, t(en, dk)); }
    let recent = sub(file, t("Recent files", "Seneste filer"));
    if a.s.recent.is_empty() { disabled(recent, t("No recent files", "Ingen seneste filer")); }
    for (i,p) in a.s.recent.iter().take(20).enumerate() {
        menu_item(recent, RECENT+i, &escaped(&p.to_string_lossy()));
    }
    separator(file);
    for (id,en,dk) in [
        (SAVE, "&Save\tCtrl+S", "&Gem\tCtrl+S"),
        (SAVE_AS, "Save &as...\tCtrl+Shift+S", "Gem &som...\tCtrl+Shift+S"),
        (SAVE_ALL, "Save all\tCtrl+Alt+S", "Gem alle\tCtrl+Alt+S"),
    ] { menu_item(file,id,t(en,dk)); }
    separator(file);
    menu_item(file,PAGE,t("Page setup...", "Sideopsætning..."));
    menu_item(file,PRINT,t("&Print...\tCtrl+P", "&Udskriv...\tCtrl+P"));
    separator(file);
    menu_item(file,EXIT,t("E&xit\tAlt+F4", "&Afslut\tAlt+F4"));

    let edit = sub(menu,t("&Edit","&Rediger"));
    for (id,en,dk) in [
        (UNDO,"&Undo\tCtrl+Z","&Fortryd\tCtrl+Z"),
        (REDO,"&Redo\tCtrl+Y","&Gentag\tCtrl+Y"),
        (CUT,"Cu&t\tCtrl+X","&Klip\tCtrl+X"),
        (COPY,"&Copy\tCtrl+C","K&opiér\tCtrl+C"),
        (PASTE,"&Paste\tCtrl+V","&Sæt ind\tCtrl+V"),
        (DELETE,"&Delete","Sl&et"),
        (FIND,"&Find...\tCtrl+F","F&ind...\tCtrl+F"),
        (NEXT,"Find next\tF3","Find næste\tF3"),
        (PREV,"Find previous\tShift+F3","Find forrige\tShift+F3"),
        (REPLACE,"R&eplace...\tCtrl+H","E&rstat...\tCtrl+H"),
        (GO,"&Go to line...\tCtrl+G","Gå til linje...\tCtrl+G"),
        (SELECT_ALL,"Select &all\tCtrl+A","Markér &alle\tCtrl+A"),
        (DATE,"Time/date\tF5","Tid/dato\tF5"),
        (BING,"Search selected text\tCtrl+E","Søg efter markeret tekst\tCtrl+E"),
    ] {
        if matches!(id,CUT|FIND|SELECT_ALL) { separator(edit); }
        menu_item(edit,id,t(en,dk));
    }

    let format = sub(menu,t("F&ormat","F&ormater"));
    check_item(format,WRAP,t("&Word wrap","&Tekstombrydning"),a.s.settings.wrap);
    check_item(format,MONO,t("Monospace font","Fastbredde-skrift"),a.s.settings.mono);
    let size = sub(format,t("Font size","Skriftstørrelse"));
    menu_item(size,ZOOM_IN,t("Increase\tCtrl++","Forøg\tCtrl++"));
    menu_item(size,ZOOM_OUT,t("Decrease\tCtrl+-","Formindsk\tCtrl+-"));
    menu_item(size,ZOOM_RESET,t("Reset\tCtrl+0","Nulstil\tCtrl+0"));
    separator(format);
    let encoding = sub(format,t("Encoding","Kodning"));
    for (i,e) in [Encoding::Utf8,Encoding::Utf8Bom,Encoding::Utf16Le,Encoding::Utf16Be,Encoding::Windows1252].into_iter().enumerate() {
        check_item(encoding,ENCODING+i,e.label(),a.doc().encoding==e);
    }
    let endings = sub(format,t("Line endings","Linjeskift"));
    for (i,e) in [Eol::CrLf,Eol::Lf,Eol::Cr].into_iter().enumerate() {
        check_item(endings,EOL+i,e.label(),a.doc().eol==e);
    }
    let md = sub(format,"Markdown");
    check_item(md,MD,t("Markdown source","Markdown-kilde"),a.doc().markdown);
    menu_item(md,NEW_MD,t("New Markdown document","Nyt Markdown-dokument"));
    separator(md);
    for (id,en,dk) in [
        (BOLD,"Bold","Fed"),(ITALIC,"Italic","Kursiv"),(STRIKE,"Strikethrough","Gennemstreget"),
        (LINK,"Insert link...","Indsæt link..."),(TABLE,"Insert table...","Indsæt tabel..."),
        (BULLET,"Bulleted list","Punktliste"),(NUMBERED,"Numbered list","Nummereret liste"),
        (INDENT,"Increase indent","Forøg indrykning"),(OUTDENT,"Decrease indent","Formindsk indrykning"),
        (CLEAR,"Clear formatting","Ryd formatering"),
    ] { menu_item(md,id,t(en,dk)); }
    let headings=sub(md,t("Headings","Overskrifter"));
    for i in 0..6 { menu_item(headings,H1+i,&format!("{} {}",t("Heading","Overskrift"),i+1)); }
    menu_item(headings,H1+6,t("Body","Brødtekst"));

    let view=sub(menu,t("&View","&Vis"));
    let zoom=sub(view,"Zoom");
    menu_item(zoom,ZOOM_IN,t("Zoom in\tCtrl++","Zoom ind\tCtrl++"));
    menu_item(zoom,ZOOM_OUT,t("Zoom out\tCtrl+-","Zoom ud\tCtrl+-"));
    menu_item(zoom,ZOOM_RESET,t("Reset zoom\tCtrl+0","Nulstil zoom\tCtrl+0"));
    check_item(view,STATUS,t("&Status bar","&Statuslinje"),a.s.settings.status);
    check_item(view,DARK,t("&Dark editor","&Mørk editor"),a.s.settings.dark);
    check_item(view,LANG,t("Danish interface / Dansk","Dansk brugerflade / English"),da);
    if a.persistent {
        check_item(view,RESTORE,t("Restore documents on startup","Gendan dokumenter ved opstart"),a.s.settings.restore);
    }

    let docs=sub(menu,t("&Documents","&Dokumenter"));
    menu_item(docs,CLOSE,t("Close active document\tCtrl+W","Luk aktivt dokument\tCtrl+W"));
    separator(docs);
    for (i,d) in a.s.docs.iter().take(DOCUMENT_LAST-DOCUMENT_FIRST+1).enumerate() {
        check_item(docs,DOCUMENT_FIRST+i,&format!("{}. {}",i+1,escaped(&d.name(da))),i==a.s.active);
    }
    let help=sub(menu,t("&Help","&Hjælp"));
    menu_item(help,HELP,t("Keyboard shortcuts\tF1","Tastaturgenveje\tF1"));
    menu_item(help,ABOUT,t("About Notepad Lite 10","Om Notepad Lite 10"));
    let old = GetMenu(a.h);
    if SetMenu(a.h,menu) != 0 {
        if !old.is_null() { DestroyMenu(old); }
        DrawMenuBar(a.h);
    } else { DestroyMenu(menu); }
}

unsafe fn fill(dc: H, r: Rect, color: u32) {
    if r.right<=r.left || r.bottom<=r.top { return; }
    let brush=CreateSolidBrush(color);
    if !brush.is_null() { FillRect(dc,&r,brush); DeleteObject(brush); }
}
unsafe fn label(dc:H, s:&str, mut r:Rect) {
    if r.right<=r.left || r.bottom<=r.top { return; }
    let w=wide(s);
    // Single line, vertical centre, ellipsis, no ampersand processing.
    DrawTextW(dc,w.as_ptr(),(w.len()-1) as i32,&mut r,0x20|0x4|0x8000|0x800);
}
fn status_widths(w:i32,dpi:i32)->Vec<i32>{
    let w=w.max(0);
    let z=|v:i32|(v*dpi.max(96)+48)/96;
    if w>=z(620) {
        vec![z(152),w-z(152)-z(60)-z(145)-z(126),z(60),z(145),z(126)]
    } else {
        let a=w*34/100;let b=w*14/100;let c=w*29/100;
        vec![a,b,c,w-a-b-c]
    }
}
pub(super) unsafe fn paint(a:&App) {
    let mut p:Paint=std::mem::zeroed();
    let dc=BeginPaint(a.h,&mut p);
    if !dc.is_null() {
        let r=client(a.h);
        let z=|v|scale(a.h,v);
        let dark=a.s.settings.dark;
        let (body,bar,fg,line,accent)=if dark {
            (rgb(40,40,40),rgb(33,43,52),rgb(235,240,245),rgb(70,84,96),rgb(74,180,232))
        } else {
            (rgb(255,255,255),rgb(237,244,249),rgb(33,48,60),rgb(211,224,233),rgb(27,139,193))
        };
        fill(dc,p.rect,body);
        fill(dc,rect(0,0,r.right,z(ACCENT_HEIGHT)),accent);
        if a.s.settings.status {
            let y=(r.bottom-z(STATUS_HEIGHT)).max(0);
            fill(dc,rect(0,y,r.right,r.bottom),bar);
            fill(dc,rect(0,y,r.right,y+1),line);
            let font=CreateFontW(-z(12),0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
            let previous=SelectObject(dc,if font.is_null(){GetStockObject(17)}else{font});
            SetBkMode(dc,1);
            SetTextColor(dc,fg);
            let (_,pos)=a.selection();
            let row=send(a.editor,0x436,0,pos as L).max(0) as usize; // EM_EXLINEFROMCHAR
            let start=send(a.editor,0xbb,row,0).max(0) as usize;
            let position=format!("{} {}, {} {}",tr(a.da(),"Ln","Linje"),row+1,tr(a.da(),"Col","Kol."),pos.saturating_sub(start)+1);
            let doc_type=if a.doc().binary_preview {tr(a.da(),"Read-only","Skrivebeskyttet")}
                else if a.doc().markdown {"Markdown"} else {tr(a.da(),"Text","Tekst")};
            let doc_info=format!("{}  ·  {}/{}",doc_type,a.s.active+1,a.s.docs.len());
            let zoom=format!("{}%",a.s.settings.font*100/16);
            let w=r.right.max(0);
            let widths=status_widths(w,GetDpiForWindow(a.h) as i32);
            let labels=if widths.len()==5 {
                vec![position,doc_info,zoom,a.doc().eol.label().into(),a.doc().encoding.label().into()]
            } else {
                vec![position,zoom,a.doc().eol.label().into(),a.doc().encoding.label().into()]
            };
            let fields=widths.into_iter().zip(labels);
            let mut x=0;
            for (width,s) in fields {
                if width<=0 { continue; }
                if x>0 {fill(dc,rect(x,y+z(6),x+1,r.bottom-z(6)),line);}
                label(dc,&s,rect(x+z(8),y+1,x+width-z(6),r.bottom));
                x+=width;
            }
            SelectObject(dc,previous);
            if !font.is_null() { DeleteObject(font); }
        }
    }
    EndPaint(a.h,&p);
}
pub(super) unsafe fn min_size(h:H,l:L) {
    if l!=0 {
        let m=&mut *(l as *mut MinMaxInfo);
        m.min_track.x=scale(h,460);
        m.min_track.y=scale(h,280);
    }
}
pub(super) unsafe fn dpi_changed(h:H,l:L) {
    if l!=0 {
        let r=&*(l as *const Rect);
        SetWindowPos(h,NIL,r.left,r.top,r.right-r.left,r.bottom-r.top,0x14);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_fits_window_at_multiple_scales() {
        for dpi in [96,120,144,192] {
            for w in [0,1,320,460,620,960,1920,3840] {
                let parts=status_widths(w,dpi);
                assert!(parts.iter().all(|v|*v>=0));
                assert_eq!(parts.iter().sum::<i32>(),w);
            }
        }
        assert_eq!(status_widths(460,96).len(),4);
        assert_eq!(status_widths(960,96).len(),5);
    }
    #[test]
    fn menu_paths_preserve_ampersands() {
        assert_eq!(escaped("a&b.txt"),"a&&b.txt");
    }
}
