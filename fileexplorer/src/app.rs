use crate::{frame,theme,scrollbar,drives,win::*,shell::{self,Browser},model::{Place,Tab,search_uri}};
use std::{cell::{Cell,RefCell},ptr::{null,null_mut},path::{Path,PathBuf},mem::{zeroed,size_of}};
const UPDATE:u32=0x8003;
const LAYOUT:u32=0x8004;
// The selected-column tint is a visual effect, not file selection or sort order.
const LVM_SETSELECTEDCOLUMN:u32=0x1000+140;
const LVM_GETHEADER:u32=0x1000+31;
const LVM_SETEXTENDEDLISTVIEWSTYLE:u32=0x1000+54;
const LVM_GETEXTENDEDLISTVIEWSTYLE:u32=0x1000+55;
const LVS_EX_FULLROWSELECT:usize=0x20;
const LVS_EX_DOUBLEBUFFER:usize=0x10000;
const LVS_EX_GRIDLINES:usize=1;
const LVM_ISGROUPVIEWENABLED:u32=0x10af;

// A group header can arrive with CDDS_PREPAINT too. Never treat it as
// the beginning of a whole-list paint. Grouped owner-data views can use
// group-relative indices: let the native control render their file rows.
#[derive(Debug,PartialEq,Eq)]
enum DrawPass{Group,Start,End,Item,Other}
fn draw_pass(stage:u32,item_type:u32,grouped:bool)->DrawPass{
 if grouped&&item_type==1{return DrawPass::Group}
 match stage{1=>DrawPass::Start,2=>DrawPass::End,0x10001=>DrawPass::Item,_=>DrawPass::Other}
}
fn own_details_rows(dark:bool,details:bool,grouped:bool)->bool{dark&&details&&!grouped}
#[test] fn group_prepaint_is_not_list_prepaint(){
 assert_eq!(draw_pass(1,1,true),DrawPass::Group);
 assert_eq!(draw_pass(0x10001,1,true),DrawPass::Group);
 assert_eq!(draw_pass(2,1,true),DrawPass::Group);
 assert_eq!(draw_pass(1,0,true),DrawPass::Start);
 assert_eq!(draw_pass(2,0,false),DrawPass::End);
 assert_eq!(draw_pass(0x10001,0,true),DrawPass::Item);
 assert!(!own_details_rows(true,true,true));
 assert!(own_details_rows(true,true,false));
 assert!(!own_details_rows(false,true,false));
}
const LVN_ITEMCHANGED:i32=-101;
const LVN_ODSTATECHANGED:i32=-115;
const LVN_MARQUEEBEGIN:i32=-156;
const LVIS_FOCUSED:u32=1;
const LVIS_SELECTED:u32=2;
fn selection_visual_changed(old:u32,new:u32)->bool{(old^new)&(LVIS_FOCUSED|LVIS_SELECTED)!=0}
fn details_styles(mask:usize,style:isize)->(usize,isize){
 // A zero mask replaces all extended styles. Preserve that special case.
 (if mask==0{0}else{mask|LVS_EX_FULLROWSELECT},style|LVS_EX_FULLROWSELECT as isize)
}
fn without_gridlines(mask:usize,style:isize)->(usize,isize){
 (if mask==0{0}else{mask|LVS_EX_GRIDLINES},style&!(LVS_EX_GRIDLINES as isize))
}
unsafe fn ensure_no_gridlines(h:H){
 if SendMessageW(h,LVM_GETEXTENDEDLISTVIEWSTYLE,0,0)&LVS_EX_GRIDLINES as isize!=0{
  SendMessageW(h,LVM_SETEXTENDEDLISTVIEWSTYLE,LVS_EX_GRIDLINES,0);
 }
}
#[test] fn gridline_mask_preserves_other_bits(){
 assert_eq!(without_gridlines(0,0x10021),(0,0x10020));
 assert_eq!(without_gridlines(0x20,0x21),(0x21,0x20));
 assert_eq!(without_gridlines(0x10000,0x10000),(0x10001,0x10000));
}
// Do not suppress the empty-tail paint simply because a button is held.
// A real native marquee still owns its rectangle and capture.
fn tail_paint_allowed(marquee:bool)->bool{!marquee}
#[test] fn tail_only_skips_native_marquee(){
 assert!(tail_paint_allowed(false));assert!(!tail_paint_allowed(true));
}
#[test]
fn selection_state_transitions(){
 assert!(selection_visual_changed(0,LVIS_SELECTED));
 assert!(selection_visual_changed(LVIS_SELECTED,0));
 assert!(selection_visual_changed(LVIS_FOCUSED,0));
 assert!(!selection_visual_changed(LVIS_SELECTED,LVIS_SELECTED));
 assert!(!selection_visual_changed(0,0x100));
}
#[test]
fn full_row_style_preserves_other_style_bits(){
 assert_eq!(details_styles(0,0x10000),(0,0x10020));
 assert_eq!(details_styles(0x20,0),(0x20,0x20));
 assert_eq!(details_styles(0x10000,0x10000),(0x10020,0x10020));
}
fn row_damage(bounds:Rect,client:Rect)->Option<Rect>{
 let r=Rect::new(client.l,bounds.t.max(client.t),client.r,bounds.b.min(client.b));
 (r.r>r.l&&r.b>r.t).then_some(r)
}
#[test]
fn damage_covers_all_columns_and_clips_to_viewport(){
 let client=Rect::new(0,0,800,400);
 let r=row_damage(Rect::new(20,30,125,50),client).unwrap();
 assert_eq!((r.l,r.t,r.r,r.b),(0,30,800,50));
 let r=row_damage(Rect::new(20,-10,125,12),client).unwrap();
 assert_eq!((r.l,r.t,r.r,r.b),(0,0,800,12));
 assert!(row_damage(Rect::new(20,410,125,430),client).is_none());
}
unsafe fn is_details(h:H)->bool{SendMessageW(h,0x108f,0,0)==1}
// The native control may invalidate just the label, while our dark renderer
// paints all columns. Widen damage to the full visible row, asynchronously.
unsafe fn invalidate_row(h:H,index:i32){
 if index<0{return}
 if !is_details(h){SendMessageW(h,0x1015,index as usize,index as isize);return}
 if SendMessageW(h,LVM_ISGROUPVIEWENABLED,0,0)!=0{return} // native grouped selection/hover invalidation
 let mut bounds=Rect::default();let mut client=Rect::default();
 if SendMessageW(h,0x100e,index as usize,&mut bounds as *mut Rect as isize)==0{return}
 GetClientRect(h,&mut client);
 if let Some(r)=row_damage(bounds,client){InvalidateRect(h,&r,0);}
}
unsafe fn invalidate_selection(h:H){if is_details(h)&&SendMessageW(h,LVM_ISGROUPVIEWENABLED,0,0)==0{InvalidateRect(h,null(),0);}}

const CDDS_ITEMPREPAINT:u32=0x10001;
const CDDS_ITEMPOSTPAINT:u32=0x10002;
const CDDS_SUBITEMPREPAINT:u32=0x30001;
fn list_colors(dark:bool,selected:bool,hot:bool)->(u32,u32){
 let p=Palette::new(dark);
 let bg=if dark{if selected{rgb(42,65,84)}else if hot{rgb(48,48,48)}else{p.bg}}else{if selected{rgb(204,228,247)}else if hot{rgb(231,240,248)}else{p.bg}};
 (p.fg,bg)
}
#[test]
fn list_palette_normal_and_selected(){
 assert_eq!(list_colors(true,false,false),(rgb(245,245,245),rgb(24,24,24)));
 assert_eq!(list_colors(false,false,false),(rgb(25,25,25),rgb(255,255,255)));
 assert_ne!(list_colors(true,true,false),list_colors(true,false,false));
 assert_ne!(list_colors(true,false,true),list_colors(true,false,false));
}
thread_local!{
 static DETAILS_LAYOUT:RefCell<Option<std::rc::Rc<DetailsLayout>>>=const{RefCell::new(None)};
 static SPECIAL_VIEW:Cell<u8>=const{Cell::new(0)}; // 1=This PC, 2=Network
 static DANISH:Cell<bool>=const{Cell::new(false)};
 static APP:RefCell<Option<App>>=const{RefCell::new(None)};
 static UPDATE_QUEUED:Cell<bool>=const{Cell::new(false)};
 static PAINTED_ROWS:Cell<u64>=const{Cell::new(0)};
 static FALLBACK_ROWS:Cell<u64>=const{Cell::new(0)};
 static PAINTED_GROUPS:Cell<u64>=const{Cell::new(0)};
 static FALLBACK_GROUPS:Cell<u64>=const{Cell::new(0)};
 static HOT_ITEM:Cell<(H,i32)>=const{Cell::new((0,-1))};
 static MARQUEE:Cell<H>=const{Cell::new(0)};
 static TRANSITION_HOST:Cell<H>=const{Cell::new(0)};
 static DEFERRED_NAV:RefCell<Vec<(u32,usize,isize)>>=const{RefCell::new(Vec::new())};
}
// Keep the entire Shell subtree out of sight until it has its final size and
// palette. The parent already paints the content area with Palette::bg.
fn transitioning(host:H)->bool{TRANSITION_HOST.with(|c|c.get()==host)}
unsafe fn set_host_visible(host:H,visible:bool){
 let current=GetWindowLongPtrW(host,-16)&0x10000000!=0;
 if current!=visible{ShowWindow(host,if visible{8}else{0});}
}
pub unsafe fn begin_view_transition(host:H){
 if host==0||IsWindow(host)==0||transitioning(host){return}
 TRANSITION_HOST.with(|c|c.set(host));
 set_host_visible(host,false);
 let parent=GetParent(host);if parent!=0{InvalidateRect(parent,null(),0);}
}
fn end_view_transition(host:H){TRANSITION_HOST.with(|c|{if c.get()==host{c.set(0);}});}
// Do not cancel a native background erase already scheduled by the list.
// Navigation still hides the host until its palette is initialized.
const REDRAW_THEMED:u32=0x0001|0x0080|0x0400; // INVALIDATE | ALLCHILDREN | FRAME
unsafe fn request_status(owner:H){if owner==0{return}UPDATE_QUEUED.with(|q|{if !q.replace(true)&&PostMessageW(owner,UPDATE,0,0)==0{q.set(false);}});}
// Do not consume any native mouse messages. The Shell owns selection,
// capture, autoscroll, Ctrl/Shift ranges and drag/drop.
unsafe extern "system" fn observe_view(h:H,m:u32,w:usize,l:isize,id:usize,owner:usize)->isize{
 if m==0x82{RemoveWindowSubclass(h,Some(observe_view),id);return DefSubclassProc(h,m,w,l)}
 if m==0x14&&theme::dark()&&class_name(h)=="SHELLDLL_DefView"{let mut r=Rect::default();GetClientRect(h,&mut r);fill(w as H,r,theme::background());return 1}
 let changed=match m{
  0x0201|0x0202|0x0203|0x0205|0x0215|0x0101=>true,
  0x0200 if w&1!=0=>true,
  0x004e if l!=0=>{let hdr=&*(l as *const NmHdr);matches!(hdr.code,-101|-102|-103|-104|-115|-121)},
  _=>false
 };
 let r=DefSubclassProc(h,m,w,l);
 if changed{request_status(owner as H);}r
}

// Real ListView hover and custom draw, not a second selection model. The
// Shell still owns item selection, range selection, file drag/drop and capture.
unsafe fn hot_item(h:H)->i32{HOT_ITEM.with(|c|{let (window,item)=c.get();if window==h{item}else{-1}})}
unsafe fn set_hot(h:H,item:i32){
 let old=hot_item(h);if old==item{return}
 HOT_ITEM.with(|c|c.set((h,item)));
 // Hover is visual only. Never set the native hot item or selection state.
 invalidate_row(h,old);invalidate_row(h,item);
}
unsafe extern "system" fn native_list(h:H,m:u32,w:usize,l:isize,id:usize,owner:usize)->isize{
 if scrollbar::is_sync(m){scrollbar::sync(h);return 0}
 if m==0x82{
  scrollbar::detach(h);
  DETAILS_LAYOUT.with(|c|{let mut c=c.borrow_mut();if c.as_ref().is_some_and(|v|v.list==h){c.take();}});
  HOT_ITEM.with(|c|{if c.get().0==h{c.set((0,-1));}});
  MARQUEE.with(|c|{if c.get()==h{c.set(0);}});
  let parent=GetParent(h);if parent!=0&&IsWindow(parent)!=0{RemoveWindowSubclass(parent,Some(native_list_parent),h as usize);}
  RemoveWindowSubclass(h,Some(native_list),id);return DefSubclassProc(h,m,w,l)
 }
 // The native list owns background erasure using LVM_SETBKCOLOR.
 // Never clear the whole viewport from an item/group callback.
 // Keep full-row hit testing aligned with full-row painting. Shell may
 // reapply its own extended styles after navigation or a view-mode change.
 if m==LVM_SETEXTENDEDLISTVIEWSTYLE{
  let (mask,style)=if is_details(h){details_styles(w,l)}else{(w,l)};
  let (mask,style)=without_gridlines(mask,style);
  return DefSubclassProc(h,m,mask,style)
 }
 // Suppress only the legacy sorted-column background, which can use the
 // system light palette even when the list is dark. Keep native sort arrows.
 if theme::dark(){
  match m{
   LVM_SETSELECTEDCOLUMN if is_details(h)=>{
    // Some Shell versions set the sort colour directly through COM rather
    // than via this message. Apply the actual sort-column palette as well.
    let r=DefSubclassProc(h,m,usize::MAX,l);let _=theme::list_visual(h,true);return r
   },
   0x1001=>return DefSubclassProc(h,m,w,theme::background() as isize), // LVM_SETBKCOLOR
   0x1024=>return DefSubclassProc(h,m,w,Palette::new(true).fg as isize), // LVM_SETTEXTCOLOR
   0x1026=>return DefSubclassProc(h,m,w,theme::background() as isize), // explicit dark text background, not CLR_NONE
   _=>{}
  }
 }
 // The header sends custom-draw notifications to its ListView parent.
 if m==0x4e&&l!=0&&theme::dark(){
  let hdr=&*(l as *const NmHdr);
  if hdr.code == -12&&hdr.hwnd==SendMessageW(h,LVM_GETHEADER,0,0)&&hdr.hwnd!=0{
   let cd=&*(l as *const NmCustomDraw);
   if cd.stage==1{return 0x20} // CDRF_NOTIFYITEMDRAW
   if cd.stage==CDDS_ITEMPREPAINT&&draw_dark_header(cd){return 4} // CDRF_SKIPDEFAULT for header item only
  }
 }
 // Clear hover before entering the native modal marquee / drag loop.
 // Do not change focus or selection before the native mouse handler.
 if matches!(m,0x201|0x204|0x1f){set_hot(h,-1);}
 // Shell can change styles directly through COM, bypassing the message hook.
 // Check before the native mouse loop starts and before an actual paint.
 if matches!(m,0x000f|0x0201|0x0204|0x031a|0x0015)&&is_details(h){ensure_no_gridlines(h);}
 if m==0x000f&&theme::dark()&&is_details(h){theme::keep_dark_sort_column(h);}
 let result=DefSubclassProc(h,m,w,l);
 if IsWindow(h)==0{return result}
 if m==0x031a||m==0x0015{ensure_no_gridlines(h);let _=theme::list_visual(h,theme::dark());}
 if scrollbar::repaint_after(m){scrollbar::queue(h);}
 if m==0x21&&result==2{return 1} // MA_ACTIVATE rather than MA_ACTIVATEANDEAT
 match m{
  0x200=>{
   if w&1==0&&SendMessageW(h,LVM_ISGROUPVIEWENABLED,0,0)==0{
    let mut hit=LvHitTest{pt:frame::point(l),flags:0,item:-1,subitem:0,group:0};
    let details=is_details(h);
    let item=SendMessageW(h,if details{0x1039}else{0x1012},0,&mut hit as *mut LvHitTest as isize) as i32;
    let item=if item>=0&&(hit.flags&0x0e!=0||details&&hit.subitem>0){item}else{-1};
    if item!=hot_item(h){set_hot(h,item);if item>=0{let mut track=TrackMouse{size:size_of::<TrackMouse>()as u32,flags:2,hwnd:h,hover:0};TrackMouseEvent(&mut track);}}
   }else{set_hot(h,-1);if w&1!=0{request_status(owner as H);}}
  },
  0x2a3=>set_hot(h,-1),
  // Native selection may use a nested message loop, so ensure stale
  // hover/focus/selection pixels are removed when the gesture ends.
  0x202|0x205|0x215|0x1f=>{MARQUEE.with(|c|{if c.get()==h{c.set(0);}});set_hot(h,-1);invalidate_selection(h);request_status(owner as H);},
  0x7|0x8|0x128=>{invalidate_selection(h);}, // focus or keyboard cue change
  0x201=>{
   // Some common-control versions consume button-up in a modal loop.
   // If the native marquee started and returned, clear any residual paint.
   if MARQUEE.with(|c|c.get()==h)&&GetKeyState(1)>=0{
    MARQUEE.with(|c|c.set(0));invalidate_selection(h);
   }
   request_status(owner as H);
  },
  0x203|0x101=>request_status(owner as H),
  // Clear stale indices after view changes or items are removed.
  0x1008|0x1009|0x102f=>{set_hot(h,-1);request_status(owner as H);},
  _=>{}
 }
 result
}
// Draw only standard text headers; uncommon owner-drawn/image headers retain
// their native painting. Native header hit testing, drag and sorting stay intact.
unsafe fn draw_dark_header(cd:&NmCustomDraw)->bool{
 let mut buf=[0u16;512];
 let mut item:HeaderItem=zeroed();
 item.mask=0x0002|0x0004; // HDI_TEXT | HDI_FORMAT
 item.text=buf.as_mut_ptr();item.text_max=buf.len() as i32;
 if SendMessageW(cd.hdr.hwnd,0x120b,cd.item,&mut item as *mut HeaderItem as isize)==0{return false}
 // HDF_STRING is 0x4000; bitmap/image/owner-draw headers use native fallback.
 if item.format&0x4000==0||item.format&(0x8000|0x0800|0x2000)!=0{return false}
 let p=Palette::new(true);let r=cd.rect;
 let bg=if cd.state&1!=0{rgb(54,54,54)}else if cd.state&0x40!=0{rgb(42,42,42)}else{p.bg};
 fill(cd.dc,r,bg);fill(cd.dc,Rect::new(r.r-1,r.t,r.r,r.b),p.edge);
 let dpi=GetDpiForWindow(cd.hdr.hwnd).max(96) as i32;
 let pad=(8*dpi/96).max(4);let mut tr=Rect::new(r.l+pad,r.t,r.r-pad,r.b);
 let sort=item.format&0x0600;
 if sort!=0{
  let arrow=if sort&0x0400!=0{"⌃"}else{"⌄"};let aw=pad*2;
  let mut ar=Rect::new(r.r-aw,r.t,r.r,r.b);tr.r-=aw;
  SetBkMode(cd.dc,1);SetTextColor(cd.dc,p.muted);let w=wide(arrow);
  DrawTextW(cd.dc,w.as_ptr(),-1,&mut ar,0x20|0x4|1|0x800);
 }
 let align=match item.format&3{1=>2,2=>1,_=>0};
 SetBkMode(cd.dc,1);SetTextColor(cd.dc,p.fg);
 if !item.text.is_null(){DrawTextW(cd.dc,item.text,-1,&mut tr,0x20|0x4|0x8000|0x800|align);}
 true
}
// Paint the entire details row, including column zero, rather than asking
// the Shell theme to honor clrTextBk. Selection and hit testing remain native.
struct DetailsLayout{list:H,client:Rect,pad:i32,cells:Vec<(i32,Rect,i32)>,font:H,images:H,iw:i32,ih:i32}
unsafe fn capture_details_layout(list:H)->Option<std::rc::Rc<DetailsLayout>>{
 let header=SendMessageW(list,LVM_GETHEADER,0,0);if header==0{return None}
 let count=SendMessageW(header,0x1200,0,0);if count<=0||count>128{return None}
 let mut client=Rect::default();GetClientRect(list,&mut client);
 let pad=(6*GetDpiForWindow(list).max(96) as i32/96).max(3);
 let mut cells=Vec::with_capacity(count as usize);
 for col in 0..count{let mut r=Rect::default();if SendMessageW(header,0x1207,col as usize,&mut r as *mut Rect as isize)==0{return None}
  MapWindowPoints(header,list,(&mut r as *mut Rect).cast::<Point>(),2);
  if r.r<=r.l||r.r<=client.l||r.l>=client.r{continue}
  let mut hi:HeaderItem=zeroed();hi.mask=4;SendMessageW(header,0x120b,col as usize,&mut hi as *mut HeaderItem as isize);cells.push((col as i32,r,hi.format));
 }
 if cells.is_empty(){return None}
 let font=SendMessageW(list,0x31,0,0);let images=SendMessageW(list,0x1002,1,0);let(mut iw,mut ih)=(0,0);if images!=0{ImageList_GetIconSize(images,&mut iw,&mut ih);}
 Some(std::rc::Rc::new(DetailsLayout{list,client,pad,cells,font,images,iw,ih}))
}
unsafe fn draw_details_row(list:H,cd:&NmCustomDraw)->bool{
 let index=cd.item as i32;if index<0||cd.dc==0{return false}
 let cached=DETAILS_LAYOUT.with(|c|c.borrow().as_ref().filter(|v|v.list==list).cloned());
 let Some(layout)=cached.or_else(||capture_details_layout(list))else{return false};
 let mut bounds=Rect::default();if SendMessageW(list,0x100e,index as usize,&mut bounds as *mut Rect as isize)==0||bounds.b<=bounds.t{return false}
 let client=layout.client;let pad=layout.pad;
 let state=SendMessageW(list,0x102c,index as usize,0xffff) as u32;
 let (fg,bg)=list_colors(true,state&2!=0,hot_item(list)==index);
 // Collect displayed cell data before painting; if a Shell provider does
 // not expose a cell, leave the original renderer in charge of this row.
 let mut data=Vec::with_capacity(layout.cells.len());
 for &(col,mut r,format) in &layout.cells{
  r.t=bounds.t;r.b=bounds.b;
  let mut buf=[0u16;2048];let mut item:LvItem=zeroed();
  item.mask=1|if col==0{2}else{0};item.item=index;item.subitem=col;
  item.text=buf.as_mut_ptr();item.text_max=buf.len() as i32;item.image=-1;
  let got=SendMessageW(list,0x104b,0,&mut item as *mut LvItem as isize);
  if got==0||item.text.is_null()||item.text as isize == -1{
   if col==0{return false} // preserve native file name if provider cannot supply it
   item.text=buf.as_mut_ptr();item.text_max=buf.len() as i32;buf.fill(0);
   SendMessageW(list,0x1073,index as usize,&mut item as *mut LvItem as isize);
   if item.text.is_null()||item.text as isize == -1{item.text=buf.as_mut_ptr();}
  }
  let mut len=0;while len<buf.len()-1&&*item.text.add(len)!=0{len+=1;}
  let text=std::slice::from_raw_parts(item.text,len).to_vec();
  data.push((col,r,format,text,item.image));
 }
 let saved=SaveDC(cd.dc);if saved==0{return false}
 let mut row=Rect::new(client.r,bounds.t,client.l,bounds.b);
 for (_,r,_,_,_) in &data{row.l=row.l.min(r.l);row.r=row.r.max(r.r);}
 row.l=row.l.max(client.l);row.r=row.r.min(client.r);
 IntersectClipRect(cd.dc,client.l,client.t,client.r,client.b);
 fill(cd.dc,row,bg);
 let font=layout.font;if font!=0{SelectObject(cd.dc,font);}
 SetBkMode(cd.dc,1);SetTextColor(cd.dc,fg);
 for (col,r,format,text,image) in data{
  let clip=SaveDC(cd.dc);if clip==0{continue}
  IntersectClipRect(cd.dc,r.l,r.t,r.r,r.b);
  let mut tr=Rect::new(r.l+pad,r.t,r.r-pad,r.b);
  if col==0{
   let (images,iw,ih)=(layout.images,layout.iw,layout.ih);
   if images!=0&&iw>0&&ih>0{
    let mut ir=Rect::new(1,0,0,0); // LVIR_ICON
    let x=if SendMessageW(list,0x100e,index as usize,&mut ir as *mut Rect as isize)!=0{ir.l.max(r.l+2)}else{r.l+pad};
    if image>=0{ImageList_Draw(images,image,cd.dc,x,r.t+(r.b-r.t-ih)/2,1|(state&0x0f00));}
    tr.l=x+iw+pad;
   }
  }
  if tr.r>tr.l&&!text.is_empty(){let align=if col==0{0}else{match format&3{1=>2,2=>1,_=>0}};DrawTextW(cd.dc,text.as_ptr(),text.len() as i32,&mut tr,0x20|0x4|0x8000|0x800|align);}
  RestoreDC(cd.dc,clip);
 }
 // Focus alone is not selection. Keep the keyboard focus cue separate,
 // and never draw a selection-like outline on a merely focused row.
 if state&LVIS_SELECTED!=0||hot_item(list)==index{
  let border=if state&LVIS_SELECTED!=0{rgb(100,155,192)}else{rgb(90,90,90)};
  let brush=CreateSolidBrush(border);if brush!=0{FrameRect(cd.dc,&row,brush);DeleteObject(brush);}
 }
 if state&LVIS_FOCUSED!=0&&GetFocus()==list&&SendMessageW(list,0x129,0,0)&1==0{
  // WM_QUERYUISTATE: only draw the keyboard focus cue when requested.
  DrawFocusRect(cd.dc,&row);
 }
 RestoreDC(cd.dc,saved);
 PAINTED_ROWS.with(|n|n.set(n.get().saturating_add(1)));
 true
}
// Paint a group HEADER only. LVM_GETGROUPRECT with LVGGR_HEADER gives
// the header bounds, never the entire group (which contains file rows).
// Native grouping, sorting, expansion and hit testing remain enabled.
fn clipped_group_header(r:Rect,client:Rect,max_height:i32)->Option<Rect>{
 if r.b<=r.t||r.b.saturating_sub(r.t)>max_height{return None}
 let r=Rect::new(r.l.max(client.l),r.t.max(client.t),r.r.min(client.r),r.b.min(client.b));
 (r.r>r.l&&r.b>r.t).then_some(r)
}
#[test] fn group_header_cannot_erase_a_group_of_rows(){
 let client=Rect::new(0,0,1200,800);
 assert!(clipped_group_header(Rect::new(0,40,1200,600),client,80).is_none());
 let r=clipped_group_header(Rect::new(0,40,1200,66),client,80).unwrap();
 assert_eq!((r.t,r.b),(40,66));
}
unsafe fn draw_dark_group(list:H,cd:&NmCustomDraw)->bool{
 if cd.dc==0{return false}
 let id=cd.item as i32;
 let mut label=[0u16;512];let mut g:LvGroup=zeroed();
 g.size=size_of::<LvGroup>() as u32;g.mask=0x1|0x4; // LVGF_HEADER | LVGF_STATE
 g.header=label.as_mut_ptr();g.header_max=label.len() as i32;g.state_mask=0xffff;
 if SendMessageW(list,0x1095,id as usize,&mut g as *mut LvGroup as isize)==-1||label[0]==0{return false}
 let mut client=Rect::default();GetClientRect(list,&mut client);
 let dpi=GetDpiForWindow(list).max(96) as i32;let scale=|v:i32|(v*dpi/96).max(1);
 let mut bounds=Rect::new(0,1,0,0); // LVGGR_HEADER in top
 if SendMessageW(list,0x1062,id as usize,&mut bounds as *mut Rect as isize)==0{return false}
 let Some(r)=clipped_group_header(bounds,client,scale(96))else{return false};
 let header=SendMessageW(list,LVM_GETHEADER,0,0);
 let mut header_rect=Rect::default();
 if header!=0&&IsWindowVisible(header)!=0{GetWindowRect(header,&mut header_rect);MapWindowPoints(0,list,(&mut header_rect as *mut Rect).cast::<Point>(),2);}
 let r=Rect::new(r.l,r.t.max(header_rect.b),r.r,r.b);
 if r.b<=r.t{return false}
 let saved=SaveDC(cd.dc);if saved==0{return false}
 IntersectClipRect(cd.dc,r.l,r.t,r.r,r.b);
 let p=Palette::new(true);fill(cd.dc,r,p.bg);
 let font=SendMessageW(list,0x31,0,0);if font!=0{SelectObject(cd.dc,font);}
 SetBkMode(cd.dc,1);SetTextColor(cd.dc,p.fg);
 let right=r.r-scale(28);let mut text_rect=Rect::new(r.l+scale(8),r.t,right.max(r.l+scale(8)),r.b-scale(2));
 let len=label.iter().position(|&x|x==0).unwrap_or(label.len());
 if len>0{DrawTextW(cd.dc,label.as_ptr(),len as i32,&mut text_rect,0x20|0x4|0x8000|0x800);}
 fill(cd.dc,Rect::new(r.l+scale(4),r.b-1,r.r-scale(4),r.b),p.edge);
 // The native group still receives clicks on its collapse button.
 if g.state&0x8!=0{let mark=wide(if g.state&1!=0{"+"}else{"−"});let mut ar=Rect::new(right,r.t,r.r-scale(4),r.b);SetTextColor(cd.dc,p.muted);DrawTextW(cd.dc,mark.as_ptr(),-1,&mut ar,0x20|0x4|1|0x800);}
 RestoreDC(cd.dc,saved);true
}
// Preserve the Shell tile's native hit test, icon and selection. Only
// draw capacity when Windows has returned an actual mounted drive's data.
unsafe fn draw_drive_tile(list:H,cd:&NmCustomDraw)->bool{
 if SPECIAL_VIEW.with(|v|v.get())!=1||SendMessageW(list,0x108f,0,0)!=4{return false}
 let index=cd.item as i32;if index<0{return false}
 let Some((label,image))=drives::item_label(list,index)else{return false};
 let Some(cap)=drives::capacity(&label)else{return false};
 let mut r=Rect::default();if SendMessageW(list,0x100e,index as usize,&mut r as *mut Rect as isize)==0{return false}
 let dpi=GetDpiForWindow(list).max(96) as i32;let scale=|v:i32|v*dpi/96;
 if r.r-r.l<scale(160)||r.b-r.t<scale(48){return false}
 let dark=theme::dark();let state=SendMessageW(list,0x102c,index as usize,0xffff)as u32;
 let (fg,bg)=list_colors(dark,state&2!=0,hot_item(list)==index);let palette=Palette::new(dark);
 let saved=SaveDC(cd.dc);if saved==0{return false}IntersectClipRect(cd.dc,r.l,r.t,r.r,r.b);fill(cd.dc,r,bg);
 let images=SendMessageW(list,0x1002,0,0);let(mut iw,mut ih)=(0,0);let mut left=r.l+scale(8);
 if images!=0&&ImageList_GetIconSize(images,&mut iw,&mut ih)!=0&&image>=0{ImageList_Draw(images,image,cd.dc,left,r.t+(r.b-r.t-ih)/2,1|(state&0xf00));left+=iw+scale(9);}
 let right=r.r-scale(8);let center=r.t+(r.b-r.t)/2;let font=SendMessageW(list,0x31,0,0);
 if right>left{let title=wide(&label);let mut tr=Rect::new(left,center-scale(27),right,center-scale(9));if font!=0{SelectObject(cd.dc,font);}SetBkMode(cd.dc,1);SetTextColor(cd.dc,fg);DrawTextW(cd.dc,title.as_ptr(),-1,&mut tr,0x20|0x4|0x8000|0x800);
  let track=Rect::new(left,center-scale(6),right,center+scale(6));fill(cd.dc,track,if dark{rgb(65,65,65)}else{rgb(220,220,220)});
  let ratio=crate::model::capacity_ratio(cap.free,cap.total);let used=((right-left)as f64*ratio).round()as i32;
  if used>0{fill(cd.dc,Rect::new(left,track.t,left+used,track.b),if ratio>=0.9{rgb(196,43,28)}else{rgb(0,120,212)});}
  let da=DANISH.with(|v|v.get());let free=drives::format_bytes(cap.free.min(cap.total),da);let total=drives::format_bytes(cap.total,da);let caption=wide(&if da{format!("{free} ledig af {total}")}else{format!("{free} free of {total}")});
  let mut tr=Rect::new(left,center+scale(8),right,center+scale(26));SetTextColor(cd.dc,palette.muted);DrawTextW(cd.dc,caption.as_ptr(),-1,&mut tr,0x20|0x4|0x8000|0x800);
 }
 if state&LVIS_SELECTED!=0{let b=CreateSolidBrush(palette.accent);if b!=0{FrameRect(cd.dc,&r,b);DeleteObject(b);}}
 if state&LVIS_FOCUSED!=0&&GetFocus()==list&&SendMessageW(list,0x129,0,0)&1==0{DrawFocusRect(cd.dc,&r);}
 RestoreDC(cd.dc,saved);true
}
// A last-resort fill for the unused part of a flat details list. It runs
// after native row drawing, never intersects a row or header, and skips
// native drag selection while the marquee is active.
fn empty_tail(client:Rect,header_bottom:i32,last_bottom:Option<i32>)->Option<Rect>{
 let top=last_bottom.unwrap_or(header_bottom).max(header_bottom).max(client.t);
 (top<client.b&&client.l<client.r).then_some(Rect::new(client.l,top,client.r,client.b))
}
unsafe fn paint_empty_tail(list:H,dc:H){
 if dc==0||!tail_paint_allowed(MARQUEE.with(|c|c.get()==list)){return}
 let mut client=Rect::default();GetClientRect(list,&mut client);
 let header=SendMessageW(list,LVM_GETHEADER,0,0);let mut header_bottom=client.t;
 if header!=0&&IsWindowVisible(header)!=0{let mut r=Rect::default();if GetWindowRect(header,&mut r)==0{return}MapWindowPoints(0,list,(&mut r as *mut Rect).cast::<Point>(),2);header_bottom=r.b;}
 let count=SendMessageW(list,0x1004,0,0) as i32;
 if count<0{return}
 let last=if count==0{None}else{
  // Only clear unused space if the last item actually intersects the visible
  // body; a logical index outside the viewport is not a safe paint boundary.
  let mut r=Rect::default();if SendMessageW(list,0x100e,(count-1)as usize,&mut r as *mut Rect as isize)==0||r.b<=r.t||r.b<=header_bottom||r.t>=client.b{return}
  let top=SendMessageW(list,0x1027,0,0) as i32; // LVM_GETTOPINDEX
  let page=SendMessageW(list,0x1028,0,0) as i32; // LVM_GETCOUNTPERPAGE
  if top<0||page<0||top.saturating_add(page).saturating_add(1)<count{return}
  Some(r.b)
 };
 if let Some(r)=empty_tail(client,header_bottom,last){fill(dc,r,theme::background());}
}
#[test] fn tail_only_covers_unused_pixels(){
 let c=Rect::new(0,0,1000,700);
 assert_eq!(empty_tail(c,24,None).unwrap().t,24);
 assert_eq!(empty_tail(c,24,Some(300)).unwrap().t,300);
 assert!(empty_tail(c,24,Some(800)).is_none());
}
unsafe extern "system" fn native_list_parent(h:H,m:u32,w:usize,l:isize,id:usize,owner:usize)->isize{
 if m==0x82{RemoveWindowSubclass(h,Some(native_list_parent),id);return DefSubclassProc(h,m,w,l)}
 let result=DefSubclassProc(h,m,w,l);
 if m!=0x4e||l==0{return result}
 let hdr=&*(l as *const NmHdr);let list=id as H;
 if hdr.hwnd!=list||IsWindow(list)==0{return result}
 // LVN_ITEMCHANGED covers ordinary rows; owner-data lists can report
 // a whole changed range via LVN_ODSTATECHANGED instead. Repaint on both
 // select AND deselect, including focus changes. No shadow selection set.
 match hdr.code{
  LVN_ITEMCHANGED=>{
   let n=&*(l as *const NmListView);
   if n.changed&8!=0&&selection_visual_changed(n.old_state,n.new_state){
    if n.item<0{invalidate_selection(list);}else{invalidate_row(list,n.item);}
    request_status(owner as H);
   }
  },
  LVN_ODSTATECHANGED=>{
   let n=&*(l as *const NmLvOdStateChange);
   if selection_visual_changed(n.old_state,n.new_state){
    // Grouped views use native selection painting; the flat custom
    // renderer needs its own invalidation when a range changes.
    invalidate_selection(list);request_status(owner as H);
   }
  },
  LVN_MARQUEEBEGIN=>{if result==0{MARQUEE.with(|c|c.set(list));set_hot(list,-1);}},
  -102|-103|-104|-121=>request_status(owner as H),
  _=>{}
 }
 if hdr.code != -12{return result} // NM_CUSTOMDRAW.
 let cd=&mut *(l as *mut NmLvCustomDraw);
 let dark=theme::dark();let details=is_details(list);
 let grouped=SendMessageW(list,LVM_ISGROUPVIEWENABLED,0,0)!=0;
 let own_rows=own_details_rows(dark,details,grouped);
 // CDDS_PREPAINT is also used for individual group headers. Dispatch
 // group notifications BEFORE handling the whole-control paint stages.
 // No callback here clears the viewport or a range of unpainted rows.
 match draw_pass(cd.draw.stage,cd.item_type,grouped){
  DrawPass::Group=>{
   if !dark{return result}
   let p=Palette::new(true);cd.text=p.fg;cd.background=p.bg;cd.face=p.bg;
   if matches!(cd.draw.stage,1|CDDS_ITEMPREPAINT){
    if draw_dark_group(list,&cd.draw){PAINTED_GROUPS.with(|n|n.set(n.get().saturating_add(1)));return 4}
    FALLBACK_GROUPS.with(|n|n.set(n.get().saturating_add(1)));
   }
   return result
  },
  DrawPass::Start=>{
   if own_rows{let layout=capture_details_layout(list);DETAILS_LAYOUT.with(|c|*c.borrow_mut()=layout);return (result&!4)|0x20|0x10}
   return (result&!4)|0x20|if dark&&details&&!grouped{0x10}else{0}
  },
  DrawPass::End=>{if dark&&details&&!grouped{paint_empty_tail(list,cd.draw.dc);}DETAILS_LAYOUT.with(|c|{let mut c=c.borrow_mut();if c.as_ref().is_some_and(|v|v.list==list){c.take();}});return result},
  _=>{}
 }
 if cd.draw.stage==CDDS_ITEMPREPAINT&&cd.item_type==0&&draw_drive_tile(list,&cd.draw){return 4}
 if own_rows&&cd.draw.stage==CDDS_ITEMPREPAINT&&cd.item_type==0{
  if draw_details_row(list,&cd.draw){return 4}
  FALLBACK_ROWS.with(|n|n.set(n.get().saturating_add(1)));
 }
 if result&4!=0&&!grouped{return result}
 if !matches!(cd.draw.stage,CDDS_ITEMPREPAINT|CDDS_ITEMPOSTPAINT|CDDS_SUBITEMPREPAINT)||cd.item_type!=0{return result}
 let index=cd.draw.item as i32;if index<0{return result}
 // Group-relative custom-draw state is not a reliable global item index.
 // Do not turn CDIS_SELECTED into a painted background for grouped rows;
 // the control itself renders native selection for those rows.
 if grouped{
  if !dark||result&4!=0{return result}
  if matches!(cd.draw.stage,CDDS_ITEMPREPAINT|CDDS_SUBITEMPREPAINT){
   let p=Palette::new(true);cd.text=p.fg;cd.background=p.bg;cd.face=p.bg;
   if cd.draw.stage==CDDS_ITEMPREPAINT{return (result&!4)|0x20}
  }
  return result
 }
 let selected=SendMessageW(list,0x102c,index as usize,2)&2!=0;
 let hot=hot_item(list)==index;
 if matches!(cd.draw.stage,CDDS_ITEMPREPAINT|CDDS_SUBITEMPREPAINT){
  let (fg,bg)=list_colors(dark,selected,hot);
  cd.text=fg;cd.background=bg;cd.face=bg;
  SetTextColor(cd.draw.dc,fg);SetBkColor(cd.draw.dc,bg);
  if cd.draw.stage==CDDS_ITEMPREPAINT{return result|0x20|if selected||hot{0x10}else{0}};
  return result;
 }
 if !selected&&!hot{return result}
 // An outline remains visible even if the Windows theme ignores clrTextBk.
 let mut r=Rect::new(0,0,0,0); // LVIR_BOUNDS
 if SendMessageW(list,0x100e,index as usize,&mut r as *mut Rect as isize)!=0{
  let mut client=Rect::default();GetClientRect(list,&mut client);
  r.l=r.l.max(client.l);r.t=r.t.max(client.t);r.r=r.r.min(client.r);r.b=r.b.min(client.b);
  if r.r>r.l&&r.b>r.t{
   let color=if dark{if selected{rgb(100,155,192)}else{rgb(90,90,90)}}else{if selected{rgb(76,144,199)}else{rgb(166,198,222)}};
   let brush=CreateSolidBrush(color);if brush!=0{FrameRect(cd.draw.dc,&r,brush);DeleteObject(brush);}
  }
 }
 result
}

#[derive(Clone)] enum Act{Go(Place),Tab(usize),Close(usize),NewTab,Back,Forward,Up,Refresh,New,Verb(&'static str,bool),Sort,View,Filter,More,Details,Pin,Favorite,Recent,Minimize,Maximize,Exit}
struct Hit{r:Rect,a:Act}
struct Shortcut{name:String,path:String,icon:H,pinned:bool}
#[derive(Clone,Copy)] enum Way{Push,History(usize),Switch}
struct Pending{place:Option<Place>,tab:usize,way:Way,gallery_attempt:usize}
struct Palette{bg:u32,bar:u32,top:u32,side:u32,field:u32,active:u32,edge:u32,fg:u32,muted:u32,accent:u32}
impl Palette{fn new(dark:bool)->Self{if dark{Self{bg:rgb(24,24,24),bar:rgb(25,25,25),top:rgb(7,18,26),side:rgb(25,25,25),field:rgb(36,43,47),active:rgb(54,54,54),edge:rgb(53,53,53),fg:rgb(245,245,245),muted:rgb(164,172,177),accent:rgb(70,194,249)}}else{Self{bg:rgb(255,255,255),bar:rgb(248,249,250),top:rgb(226,235,243),side:rgb(249,249,249),field:rgb(255,255,255),active:rgb(218,232,245),edge:rgb(215,218,222),fg:rgb(25,25,25),muted:rgb(82,88,94),accent:rgb(0,104,181)}}}}
struct App{hwnd:H,host:H,address:H,search:H,browser:Browser,tabs:Vec<Tab>,active:usize,pending:Option<Pending>,loaded:Option<Place>,shortcuts:Vec<Shortcut>,recent:String,pictures:String,hits:Vec<Hit>,dpi:u32,font:H,bold:H,brush:H,dark:bool,danish:bool,classic:bool,details:bool,favorites:bool,special_grouped:bool,gallery_mode:usize,closing:Option<usize>,sort_asc:bool,sort_pid:u32,count:Option<i32>,selected:i32,status:String,settings:PathBuf,hover:Option<usize>,drag_from:i32}
impl Drop for App{fn drop(&mut self){unsafe{for s in &self.shortcuts{if s.icon!=0{DestroyIcon(s.icon);}}DeleteObject(self.font);DeleteObject(self.bold);DeleteObject(self.brush);}}}
fn settings_path()->PathBuf{PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(||std::env::temp_dir().into_os_string())).join("FileExplorerLite").join("settings.txt")}
impl App{
 unsafe fn new(hwnd:H,initial:Place)->Result<Self,String>{let settings=settings_path();let text=std::fs::read_to_string(&settings).unwrap_or_default();let dark=!text.lines().any(|l|l=="theme=light");let danish=text.lines().any(|l|l=="language=da");let classic=!text.lines().any(|l|l=="fileview=modern");theme::preferred(dark);theme::allow(hwnd,dark);let instance=GetModuleHandleW(null());let child=|class:&str,style:u32,id:H|CreateWindowExW(0,wide(class).as_ptr(),wide("").as_ptr(),style,0,0,1,1,hwnd,id,instance,null_mut());let host=child("FileExplorerLite.Host",0x50000000|0x02000000|0x04000000,100);let address=child("EDIT",0x54010080,101);let search=child("EDIT",0x54010080,102);if host==0||address==0||search==0{return Err("Unable to create native controls".into())}theme::allow(host,dark);let browser=Browser::new(host,hwnd,classic).map_err(|e|format!("Windows Shell browser initialization failed: 0x{:08X}",e as u32))?;let pictures=shell::known(shell::PICTURES,"Pictures");let recent=shell::known(shell::RECENT,"AppData\\Roaming\\Microsoft\\Windows\\Recent");let mut shortcuts=Vec::new();for (n,id) in [("Desktop",shell::DESKTOP),("Downloads",shell::DOWNLOADS),("Documents",shell::DOCUMENTS),("Pictures",shell::PICTURES),("Music",shell::MUSIC),("Videos",shell::VIDEOS)]{let path=shell::known(id,n);let icon=shell::icon(&path);shortcuts.push(Shortcut{name:n.into(),path,icon,pinned:false});}for l in text.lines().filter_map(|l|l.strip_prefix("pin=" )).take(16){if !shortcuts.iter().any(|s|s.path==l){shortcuts.push(Shortcut{name:shell::title(l),path:l.into(),icon:shell::icon(l),pinned:true});}}
 if let Some(path)=std::env::var_os("OneDrive"){let path=path.to_string_lossy().into_owned();shortcuts.push(Shortcut{name:"OneDrive".into(),icon:shell::icon(&path),path,pinned:false});}for (name,path) in [("This PC",shell::THIS_PC),("Network",shell::NETWORK),("Recycle Bin",shell::RECYCLE)]{shortcuts.push(Shortcut{name:name.into(),path:path.into(),icon:shell::icon(path),pinned:false});}
 let mut a=Self{hwnd,host,address,search,browser,tabs:vec![Tab::new(initial)],active:0,pending:None,loaded:None,shortcuts,recent,pictures,hits:Vec::new(),dpi:GetDpiForWindow(hwnd).max(96),font:0,bold:0,brush:0,dark,danish,classic,details:false,favorites:false,special_grouped:false,gallery_mode:0,closing:None,sort_asc:true,sort_pid:10,count:None,selected:0,status:String::new(),settings,hover:None,drag_from:0};a.apply_theme();a.layout();Ok(a)}
 fn tr(&self,en:&str,da:&str)->String{if self.danish{da.into()}else{en.into()}}
 fn s(&self,n:i32)->i32{(n*self.dpi as i32+48)/96}
 fn logical(&self,n:i32)->i32{n*96/self.dpi as i32}
 fn rect(&self,l:i32,t:i32,r:i32,b:i32)->Rect{Rect::new(self.s(l),self.s(t),self.s(r),self.s(b))}
 fn current(&self)->Place{self.tabs[self.active].current().clone()}
 fn title(&self,p:&Place)->String{match p{Place::Home=>self.tr("Home","Start"),Place::Gallery=>self.tr("Gallery","Galleri"),Place::Path(p)=>unsafe{shell::title(p)}}}
 fn actual(&self,p:&Place)->String{match p{Place::Home=>self.recent.clone(),Place::Gallery=>self.pictures.clone(),Place::Path(p)=>p.clone()}}
 fn dimensions(&self)->(i32,i32){let mut r=Rect::default();unsafe{GetClientRect(self.hwnd,&mut r);} (self.logical(r.r),self.logical(r.b))}
 fn side(&self)->i32{176}
 fn home_cards(&self)->Vec<usize>{self.shortcuts.iter().enumerate().filter(|(i,s)|if self.favorites{s.pinned}else{*i<6||s.pinned}).map(|(i,_)|i).collect()}
 fn cols(&self,w:i32)->i32{((w-self.side()-28-if self.details{232}else{0})/200).clamp(1,6)}
 fn content_top(&self,w:i32)->i32{match self.current(){Place::Home=>{let rows=(self.home_cards().len() as i32+self.cols(w)-1)/self.cols(w);151+rows*58+38},Place::Gallery=>154,Place::Path(ref p) if (p==shell::THIS_PC||p==shell::NETWORK)&&!self.special_grouped=>154,_=>120}}
 unsafe fn apply_theme(&mut self){DANISH.with(|v|v.set(self.danish));theme::preferred(self.dark);theme::allow(self.hwnd,self.dark);theme::allow(self.host,self.dark);let p=Palette::new(self.dark);let brush=CreateSolidBrush(p.field);if self.brush!=0{DeleteObject(self.brush);}self.brush=brush;let font_height=-self.s(14);let font=|weight|CreateFontW(font_height,0,0,0,weight,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());let old=(self.font,self.bold);self.font=font(400);self.bold=font(600);for h in [self.address,self.search]{SendMessageW(h,0x30,self.font as usize,0);theme::apply(h,self.dark,if self.dark{"DarkMode_Explorer"}else{"Explorer"});}if old.0!=0{DeleteObject(old.0);}if old.1!=0{DeleteObject(old.1);}DwmSetWindowAttribute(self.hwnd,20,&(self.dark as i32),4);DwmSetWindowAttribute(self.hwnd,34,&(p.edge as i32),4);self.theme_view();RedrawWindow(self.hwnd,null(),0,REDRAW_THEMED&!0x0400);}
 unsafe fn theme_view(&self){theme::allow(self.host,self.dark);EnumChildWindows(self.host,Some(theme_child),self.dark as isize);RedrawWindow(self.host,null(),0,REDRAW_THEMED);}
 unsafe fn layout(&mut self){
 if IsIconic(self.hwnd)!=0{return}
 let (w,h)=self.dimensions();let left=self.side();let right=(w-if self.details{232}else{0}).max(left+1);let top=self.content_top(w);let search_w=(w/4).clamp(140,310);
 let addr_w=(w-search_w-172).max(90);
 let place=|window:H,x:i32,y:i32,ww:i32,hh:i32|{
  let (x,y,w,h)=(self.s(x),self.s(y),self.s(ww.max(1)),self.s(hh.max(1)));
  let mut old=Rect::default();GetWindowRect(window,&mut old);
  MapWindowPoints(0,self.hwnd,(&mut old as *mut Rect).cast::<Point>(),2);
  if (old.l,old.t,old.r-old.l,old.b-old.t)!=(x,y,w,h){SetWindowPos(window,0,x,y,w,h,0x0004|0x0010|0x0008);}
 };
 let mut old=Rect::default();GetClientRect(self.host,&mut old);
 place(self.address,157,46,addr_w-14,22);place(self.search,w-search_w+12,46,search_w-36,22);place(self.host,left+1,top,right-left-1,h-top-24);
 let mut r=Rect::default();GetClientRect(self.host,&mut r);if r.r!=old.r||r.b!=old.b{self.browser.resize(r.r,r.b);}
 self.sync_host_visibility();
 // Invalidate all children after geometry changes; never synchronously repaint
 // the parent while App is mutably borrowed by a resize callback.
 RedrawWindow(self.hwnd,null(),0,REDRAW_THEMED&!0x0400);
 }
 unsafe fn sync_host_visibility(&self){
  set_host_visible(self.host,!transitioning(self.host)&&!(self.current()==Place::Home&&self.favorites));
 }
 unsafe fn reveal_view(&self){
  // Theme first, show second. Both success and failure use this path.
  self.theme_view();end_view_transition(self.host);self.sync_host_visibility();
  EnumChildWindows(self.host,Some(sync_scrollbars),0);
  RedrawWindow(self.host,null(),0,REDRAW_THEMED|0x0004); // invalidate/erase only the prepared subtree
  InvalidateRect(self.hwnd,null(),0);
 }
 unsafe fn navigation_failed(&mut self,message:&str){
  if self.pending.is_none()&&!transitioning(self.host){return}
  if let Some(p)=self.pending.take(){
   if p.place.as_ref()==Some(&Place::Gallery)&&p.gallery_attempt<1{
    self.start_pending(Pending{gallery_attempt:p.gallery_attempt+1,..p});return
   }
  }
  self.closing=None;self.reveal_view();self.fields();self.error(message);
 }
 unsafe fn start_pending(&mut self,p:Pending){
  let path=match p.place.as_ref(){
   Some(Place::Gallery)=>self.pictures.clone(),
   Some(place)=>self.actual(place),None=>return,
  };
  let gallery_search=p.place.as_ref()==Some(&Place::Gallery);
  let pictures_only=gallery_search&&p.gallery_attempt>0;
  let gallery_query=match p.place.as_ref(){Some(Place::Path(uri))=>crate::model::gallery_filter(uri),_=>None};
  self.pending=Some(p);self.status=self.tr("Loading…","Indlæser…");begin_view_transition(self.host);
  let hr=if gallery_search||gallery_query.is_some(){
   let roots=if pictures_only{vec![self.pictures.clone()]}else{shell::gallery_roots(&self.pictures)};
   self.browser.browse_gallery(&roots,gallery_query.as_deref())
  }else{self.browser.browse(&path)};if hr<0{self.navigation_failed(&format!("{} (0x{:08X})",self.tr("Could not open location","Kunne ikke åbne placering"),hr as u32));}
  InvalidateRect(self.hwnd,null(),0);
 }
 fn finish_close(&mut self){if let Some(i)=self.closing.take(){if i<self.tabs.len()&&i!=self.active{self.tabs.remove(i);self.active=crate::model::after_tab_removal(self.active,i);}}}

 unsafe fn fields(&self){let place=self.current();let name=match &place{Place::Path(p)=>if p==shell::THIS_PC||p==shell::NETWORK||p==shell::RECYCLE{self.title(&place)}else{p.clone()},_=>self.title(&place)};SetWindowTextW(self.address,wide(&name).as_ptr());SetWindowTextW(self.search,wide("").as_ptr());let hint=format!("{} {}",self.tr("Search","Søg i"),self.title(&place));SendMessageW(self.search,0x1501,1,wide(&hint).as_ptr() as isize);SetWindowTextW(self.hwnd,wide(&format!("{} — File Explorer Lite",self.title(&place))).as_ptr());}
 unsafe fn error(&mut self,t:&str){self.status=t.into();InvalidateRect(self.hwnd,null(),0);}
 unsafe fn navigate(&mut self,place:Place,tab:usize,way:Way){
 if self.pending.is_some()||transitioning(self.host){return}
 // New/closed tabs at the already-loaded location do not rebuild the Shell.
 if self.loaded.as_ref()==Some(&place){
  self.active=tab;match way{Way::Push=>self.tabs[tab].push(place),Way::History(i)=>self.tabs[tab].cursor=i,Way::Switch=>{}}
  self.finish_close();self.status.clear();self.fields();self.layout();self.sync_host_visibility();InvalidateRect(self.hwnd,null(),0);return
 }
 if matches!(&place,Place::Path(p) if p==shell::THIS_PC){drives::refresh(self.hwnd);}
 self.start_pending(Pending{place:Some(place),tab,way,gallery_attempt:0});
 }
 unsafe fn complete(&mut self,path:String){let pending=self.pending.take();let gallery_attempt=pending.as_ref().map_or(0,|p|p.gallery_attempt);let (place,tab,way)=if let Some(p)=pending{let actual=match p.place{Some(Place::Home)=>Place::Home,Some(Place::Gallery)=>Place::Gallery,Some(Place::Path(requested))=>if requested.starts_with("search-ms:")||requested==shell::THIS_PC||requested==shell::NETWORK||requested==shell::RECYCLE||path.is_empty(){Place::Path(requested)}else{Place::Path(path)},None=>Place::Path(path)};(actual,p.tab,p.way)}else{(Place::Path(path),self.active,Way::Push)};if tab>=self.tabs.len(){self.reveal_view();return}self.active=tab;self.loaded=Some(place.clone());if place==Place::Gallery{self.gallery_mode=gallery_attempt;}match way{Way::Push=>self.tabs[tab].push(place.clone()),Way::History(i)=>{self.tabs[tab].cursor=i;},Way::Switch=>{}}self.finish_close();let special=match &place{Place::Path(p) if p==shell::THIS_PC=>1,Place::Path(p) if p==shell::NETWORK=>2,_=>0};SPECIAL_VIEW.with(|v|v.set(special));
 match &place{Place::Gallery=>self.browser.mode_size(1,160),Place::Path(uri) if crate::model::gallery_filter(uri).is_some()=>self.browser.mode_size(1,160),Place::Home=>self.browser.mode(4),_ if special==1=>self.browser.mode_size(6,48),_ if special==2=>{self.browser.mode_size(6,48);if !self.browser.has_grouping()&&!self.browser.group_by("System.Devices.Category"){self.browser.group_by("System.ItemTypeText");}},_=>{}}
 self.special_grouped=false;if special!=0{let mut list=0isize;EnumChildWindows(self.host,Some(find_native_list_any),&mut list as *mut H as isize);if list!=0{self.special_grouped=SendMessageW(list,0x10af,0,0)!=0;if special==1{drives::configure_tiles(list);}}else{self.special_grouped=true;}}self.browser.selection_options();(self.count,self.selected)=self.browser.counts();self.status.clear();self.fields();self.layout();self.reveal_view();if IsWindowVisible(self.host)!=0{self.browser.focus();let mut list=0isize;EnumChildWindows(self.host,Some(find_native_list),&mut list as *mut H as isize);if list!=0{SetFocus(list);}}request_status(self.hwnd);}
 unsafe fn save(&self){if let Some(p)=self.settings.parent(){let _=std::fs::create_dir_all(p);}let mut text=format!("theme={}\nlanguage={}\nfileview={}\n",if self.dark{"dark"}else{"light"},if self.danish{"da"}else{"en"},if self.classic{"classic"}else{"modern"});for s in &self.shortcuts{if s.pinned&&!s.path.contains('\n')&&!s.path.contains('\r'){text.push_str("pin=");text.push_str(&s.path);text.push('\n');}}let _=std::fs::write(&self.settings,text);}
 unsafe fn status_update(&mut self){if transitioning(self.host){return}let mut list=0isize;EnumChildWindows(self.host,Some(find_native_list),&mut list as *mut H as isize);let (count,selected)=if list!=0{(Some(SendMessageW(list,0x1004,0,0) as i32),SendMessageW(list,0x1032,0,0) as i32)}else{self.browser.counts()};let selected=if IsWindowVisible(self.host)!=0{selected}else{0};if (count,selected)==(self.count,self.selected){return}self.count=count;self.selected=selected;let (w,h)=self.dimensions();let r=self.rect(0,h-24,w,h);InvalidateRect(self.hwnd,&r,0);if self.details{let r=self.rect(w-218,200,w-12,226);InvalidateRect(self.hwnd,&r,0);}}
 unsafe fn menu(&self,items:&[(u32,String)])->u32{let m=CreatePopupMenu();if m==0{return 0}for (id,t) in items{AppendMenuW(m,if *id==0{0x800}else{0},*id as usize,wide(t).as_ptr());}let mut pt=Point::default();GetCursorPos(&mut pt);let id=TrackPopupMenu(m,0x100|2,pt.x,pt.y,0,self.hwnd,null());DestroyMenu(m);id as u32}
 unsafe fn go_text(&mut self){let t=edit_text(self.address);let t=t.trim().trim_matches('"');if t.is_empty(){return}let p=match t.to_lowercase().as_str(){"home"|"start"=>Place::Home,"gallery"|"galleri"=>Place::Gallery,"this pc"|"denne pc"=>Place::Path(shell::THIS_PC.into()),"network"|"netværk"=>Place::Path(shell::NETWORK.into()),_=>Place::Path(t.into())};if let Place::Path(ref path)=p{if Path::new(path).is_file(){let v=ShellExecuteW(self.hwnd,wide("open").as_ptr(),wide(path).as_ptr(),null(),null(),1);if v<=32{self.error("Unable to open file");}return}}self.navigate(p,self.active,Way::Push);}
 unsafe fn search_text(&mut self){let q=edit_text(self.search);self.do_search(&q);}
 unsafe fn do_search(&mut self,q:&str){if q.trim().is_empty(){return}let place=self.current();if place==Place::Gallery||matches!(&place,Place::Path(uri) if crate::model::gallery_filter(uri).is_some()){let uri=crate::model::gallery_uri(&shell::gallery_roots(&self.pictures),Some(q));self.navigate(Place::Path(uri),self.active,Way::Push);return}let scope=match place{Place::Home|Place::Gallery=>None,Place::Path(ref p)=>if Path::new(p).is_absolute(){Some(p.as_str())}else{None}};let uri=search_uri(q.trim(),scope);self.navigate(Place::Path(uri),self.active,Way::Push);}
 unsafe fn action(&mut self,a:Act){if (self.pending.is_some()||transitioning(self.host))&&!matches!(a,Act::Details|Act::Minimize|Act::Maximize|Act::Exit){return}match a{
 Act::Minimize=>{PostMessageW(self.hwnd,0x112,0xf020,0);},Act::Maximize=>{PostMessageW(self.hwnd,0x112,if IsZoomed(self.hwnd)!=0{0xf120}else{0xf030},0);},Act::Exit=>{PostMessageW(self.hwnd,0x10,0,0);},
 Act::Go(p)=>self.navigate(p,self.active,Way::Push),Act::Tab(i)=>{if i!=self.active&&i<self.tabs.len(){self.navigate(self.tabs[i].current().clone(),i,Way::Switch);}},Act::Close(i)=>{if self.tabs.len()==1{PostMessageW(self.hwnd,0x10,0,0);return}if i>=self.tabs.len(){return}if i==self.active{let Some(next)=crate::model::close_neighbor(i,self.tabs.len())else{return};self.closing=Some(i);self.navigate(self.tabs[next].current().clone(),next,Way::Switch);}else{self.tabs.remove(i);self.active=crate::model::after_tab_removal(self.active,i);}InvalidateRect(self.hwnd,null(),0);},Act::NewTab=>{if self.tabs.len()>=32{return}self.tabs.push(Tab::new(Place::Home));self.navigate(Place::Home,self.tabs.len()-1,Way::Switch);},Act::Back|Act::Forward=>{let n=if matches!(a,Act::Back){-1}else{1};if let Some((i,p))=self.tabs[self.active].offset(n){self.navigate(p,self.active,Way::History(i));}},Act::Up=>{match self.current(){Place::Home=>{},Place::Gallery=>self.navigate(Place::Home,self.active,Way::Push),Place::Path(_)=>{self.pending=Some(Pending{place:None,tab:self.active,way:Way::Push,gallery_attempt:0});begin_view_transition(self.host);let hr=self.browser.parent();if hr<0{self.navigation_failed("No parent location");}}}},Act::Refresh=>{if self.current()==Place::Gallery{self.start_pending(Pending{place:Some(Place::Gallery),tab:self.active,way:Way::Switch,gallery_attempt:0});return}if matches!(self.current(),Place::Path(ref p) if p==shell::THIS_PC){drives::refresh(self.hwnd);}self.browser.refresh();self.theme_view();request_status(self.hwnd);},Act::New=>{let id=self.menu(&[(1,self.tr("Folder","Mappe")),(2,self.tr("Text document","Tekstdokument"))]);if id>0{let loc=self.current();if let Place::Path(p)=loc{let dir=Path::new(&p);if dir.is_dir(){let base=if id==1{self.tr("New folder","Ny mappe")}else{self.tr("New text document","Nyt tekstdokument")};for i in 1..1000{let name=if i==1{base.clone()}else{format!("{base} ({i})")};let path=dir.join(if id==1{name}else{format!("{name}.txt")});let result=if id==1{std::fs::create_dir(&path)}else{std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map(|_|())};match result{Ok(())=>{self.browser.refresh();break},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>{self.error(&e.to_string());break}}}}else{self.error("Open a writable file-system folder first");}}else{self.error("Open a folder first");}}},Act::Verb(v,bg)=>{if self.browser.verb(self.hwnd,v,bg)<0{self.error(&self.tr("Command unavailable for this selection","Kommandoen er ikke tilgængelig for markeringen"));}self.status_update();},
 Act::Sort=>{let id=self.menu(&[(1,self.tr("Name","Navn")),(2,self.tr("Date modified","Ændringsdato")),(3,self.tr("Type","Type")),(4,self.tr("Size","Størrelse")),(0,String::new()),(5,self.tr("Ascending","Stigende")),(6,self.tr("Descending","Faldende"))]);if id>0{if id==5||id==6{self.sort_asc=id==5;}else{self.sort_pid=[10,14,4,12][(id-1)as usize];}if self.browser.sort(self.sort_pid,self.sort_asc)<0{self.error("Sort unavailable in this view");}}},Act::View=>{let id=self.menu(&[(1,self.tr("Icons","Ikoner")),(2,self.tr("Small icons","Små ikoner")),(3,self.tr("List","Liste")),(4,self.tr("Details","Detaljer")),(5,self.tr("Thumbnails","Miniaturebilleder")),(6,self.tr("Tiles","Felter"))]);if id>0{self.browser.mode(id);self.browser.selection_options();self.theme_view();}},Act::Filter=>{let id=self.menu(&[(1,self.tr("Pictures","Billeder")),(2,self.tr("Videos","Videoer")),(3,self.tr("Music","Musik")),(4,self.tr("Documents","Dokumenter")),(5,self.tr("Custom search","Brugerdefineret søgning"))]);match id{1=>self.do_search("kind:picture"),2=>self.do_search("kind:video"),3=>self.do_search("kind:music"),4=>self.do_search("kind:document"),5=>{SetFocus(self.search);},_=>{}}},Act::More=>{let id=self.menu(&[(1,self.tr("Dark mode","Mørkt tema")),(2,self.tr("Light mode","Lyst tema")),(0,String::new()),(3,"English".into()),(4,"Dansk".into()),(0,String::new()),(5,self.tr("Pin current folder","Fastgør aktuel mappe")),(6,self.tr("Unpin current folder","Frigør aktuel mappe")),(7,self.tr("Open in original Explorer","Åbn i original Stifinder")),(9,if self.classic{self.tr("Use modern file view (restart)","Brug moderne filvisning (genstart)")}else{self.tr("Use compatible file view (restart)","Brug kompatibel filvisning (genstart)")}), (10,self.tr("Selection diagnostics","Markeringsdiagnostik")),(8,self.tr("About File Explorer Lite","Om File Explorer Lite"))]);match id{1|2=>{self.dark=id==1;self.apply_theme();self.save();self.layout();},3|4=>{self.danish=id==4;DANISH.with(|v|v.set(self.danish));self.fields();self.save();InvalidateRect(self.hwnd,null(),0);},5=>self.action(Act::Pin),6=>{if let Place::Path(p)=self.current(){if let Some(i)=self.shortcuts.iter().position(|s|s.pinned&&s.path==p){let s=self.shortcuts.remove(i);if s.icon!=0{DestroyIcon(s.icon);}self.save();self.layout();}}},7=>{let p=if self.current()==Place::Gallery{shell::GALLERY.into()}else{self.actual(&self.current())};ShellExecuteW(self.hwnd,wide("open").as_ptr(),wide("explorer.exe").as_ptr(),wide(&format!("\"{p}\"")).as_ptr(),null(),1);},9=>{self.classic=!self.classic;self.save();let message=self.tr("Close and reopen File Explorer Lite to apply the file view setting.","Luk og åbn File Explorer Lite igen for at anvende filvisningen.");MessageBoxW(self.hwnd,wide(&message).as_ptr(),wide("File Explorer Lite").as_ptr(),0x40);},10=>{let mut kinds=0isize;EnumChildWindows(self.host,Some(view_kind),&mut kinds as *mut isize as isize);let mut list=0isize;EnumChildWindows(self.host,Some(find_native_list),&mut list as *mut H as isize);let (count,selected)=if list!=0{(Some(SendMessageW(list,0x1004,0,0) as i32),SendMessageW(list,0x1032,0,0) as i32)}else{self.browser.counts()};let full_row=if list!=0{if SendMessageW(list,0x1037,0,0)&LVS_EX_FULLROWSELECT as isize!=0{"on"}else{"off"}}else{"n/a"};let text=format!("View: {}\nNative list: {}\nDirectUI: {}\nFull-row selection: {}\nItems: {}\nSelected: {}\nFocus: {}\nCustom-painted rows: {}\nFallback rows: {}\nCustom-painted group headers: {}\nFallback group headers: {}\nNative grouping: {}\nNative sort-column COLORREF: {}\nGallery mode: {}",if self.classic{"compatible requested"}else{"modern requested"},kinds&1!=0,kinds&2!=0,full_row,count.unwrap_or(-1),selected,class_name(GetFocus()),PAINTED_ROWS.with(|n|n.get()),FALLBACK_ROWS.with(|n|n.get()),PAINTED_GROUPS.with(|n|n.get()),FALLBACK_GROUPS.with(|n|n.get()),list!=0&&SendMessageW(list,LVM_ISGROUPVIEWENABLED,0,0)!=0,if list!=0{theme::sort_color(list).map(|c|format!("0x{c:08X}")).unwrap_or_else(||"unavailable".into())}else{"n/a".into()},self.gallery_mode);MessageBoxW(self.hwnd,wide(&text).as_ptr(),wide("Selection diagnostics").as_ptr(),0x40);},8=>{MessageBoxW(self.hwnd,wide("File Explorer Lite 1.0.12\nRust / Win32 / Windows Shell\nOne active native folder view. No web runtime.").as_ptr(),wide("File Explorer Lite").as_ptr(),0x40);},_=>{}}},Act::Details=>{self.details=!self.details;self.status_update();self.layout();},Act::Pin=>{if let Place::Path(p)=self.current(){if Path::new(&p).is_dir()&&!self.shortcuts.iter().any(|s|s.path==p)&&self.shortcuts.iter().filter(|s|s.pinned).count()<16{let name=shell::title(&p);self.shortcuts.insert(6,Shortcut{name,icon:shell::icon(&p),path:p,pinned:true});self.save();self.layout();}}},Act::Favorite=>{self.favorites=true;self.layout();},Act::Recent=>{self.favorites=false;self.layout();}
 } }
}
unsafe fn edit_text(h:H)->String{let n=GetWindowTextLengthW(h).max(0);let mut buf=vec![0u16;n as usize+1];let n=GetWindowTextW(h,buf.as_mut_ptr(),n+1).max(0);String::from_utf16_lossy(&buf[..n as usize])}
unsafe extern "system" fn sync_scrollbars(h:H,_:isize)->i32{if class_name(h)=="SysListView32"{scrollbar::sync(h);}1}
unsafe extern "system" fn find_native_list_any(h:H,l:isize)->i32{if class_name(h)=="SysListView32"{*(l as *mut H)=h;0}else{1}}
unsafe extern "system" fn find_native_list(h:H,l:isize)->i32{
 if IsWindowVisible(h)!=0&&class_name(h)=="SysListView32"{*(l as *mut H)=h;0}else{1}
}
unsafe extern "system" fn view_kind(h:H,l:isize)->i32{
 let bits=&mut *(l as *mut isize);match class_name(h).as_str(){"SysListView32"=>*bits|=1,"DirectUIHWND"=>*bits|=2,_=>{}}1
}
unsafe extern "system" fn theme_child(h:H,l:isize)->i32{
 let dark=l!=0;let c=class_name(h);
 match c.as_str(){
 "SysListView32"=>{
  let style=GetWindowLongPtrW(h,-16);let wanted=(style&!0x4)|0x8; // MULTISELECT + SHOWSELALWAYS
  if style!=wanted{SetWindowLongPtrW(h,-16,wanted);}
  // Only modify the bits we need. Leave native activation and other features
  // intact. Full-row selection matches the painted columns; a marquee
  // can still start below items or to the right of the last column.
  SendMessageW(h,LVM_SETEXTENDEDLISTVIEWSTYLE,LVS_EX_DOUBLEBUFFER|LVS_EX_FULLROWSELECT,(LVS_EX_DOUBLEBUFFER|LVS_EX_FULLROWSELECT) as isize);
  if dark{
   // Retain native themed selection and group rendering. Explicitly set
   // the independent sort-column colour below.
   theme::apply(h,true,"DarkMode_Explorer");
  }else{theme::apply(h,false,"Explorer");}
  let root=GetAncestor(h,2);SetWindowSubclass(h,Some(native_list),1,root as usize);
  let parent=GetParent(h);if parent!=0{SetWindowSubclass(parent,Some(native_list_parent),h as usize,root as usize);}
  let p=Palette::new(dark);SendMessageW(h,0x1001,0,p.bg as isize);SendMessageW(h,0x1024,0,p.fg as isize);SendMessageW(h,0x1026,0,p.bg as isize);
  let _=theme::list_visual(h,dark);
  ensure_no_gridlines(h);
  if dark&&is_details(h){
   SendMessageW(h,LVM_SETSELECTEDCOLUMN,usize::MAX,0);
  }
  if !is_details(h)||SendMessageW(h,LVM_ISGROUPVIEWENABLED,0,0)!=0{let metrics=LvGroupMetrics{size:size_of::<LvGroupMetrics>()as u32,mask:4,header:p.fg,footer:p.muted,..zeroed()};SendMessageW(h,0x109b,0,&metrics as *const LvGroupMetrics as isize);}
  if SPECIAL_VIEW.with(|v|v.get())==1{drives::configure_tiles(h);}
  if dark{scrollbar::attach(h);}else{scrollbar::detach(h);}
  RedrawWindow(h,null(),0,0x0001|0x0004|0x0080|0x0400); // INVALIDATE | ERASE | ALLCHILDREN | FRAME
 },
 "SysHeader32"=>{theme::apply(h,dark,if dark{"DarkMode_ItemsView"}else{"ItemsView"});InvalidateRect(h,null(),0);},
 "DirectUIHWND"|"DUIViewWndClassName"|"SHELLDLL_DefView"=>{
  // Do not call SetWindowTheme on private Shell controls: it can remove
  // the ItemsView resources responsible for hover, marquee and selection.
  if c=="SHELLDLL_DefView"{let style=GetWindowLongPtrW(h,-16);if style&0x02000000==0{SetWindowLongPtrW(h,-16,style|0x02000000);}}
  theme::allow(h,dark);SetWindowSubclass(h,Some(observe_view),1,GetAncestor(h,2) as usize);
 },
 _=>{}
 }
 1
}
unsafe extern "system" fn hostproc(h:H,m:u32,w:usize,l:isize)->isize{
 match m{0x14=>{let mut r=Rect::default();GetClientRect(h,&mut r);fill(w as H,r,theme::background());1},0xf=>{let mut ps:Paint=zeroed();let dc=BeginPaint(h,&mut ps);if dc!=0{fill(dc,ps.rect,theme::background());}EndPaint(h,&ps);0},_=>DefWindowProcW(h,m,w,l)}
}
unsafe fn fill(dc:H,r:Rect,color:u32){let brush=CreateSolidBrush(color);FillRect(dc,&r,brush);DeleteObject(brush);}
unsafe fn rounded(dc:H,r:Rect,color:u32,radius:i32){let brush=CreateSolidBrush(color);let pen=GetStockObject(8);let oldb=SelectObject(dc,brush);let oldp=SelectObject(dc,pen);RoundRect(dc,r.l,r.t,r.r,r.b,radius,radius);SelectObject(dc,oldp);SelectObject(dc,oldb);DeleteObject(brush);}
unsafe fn text(dc:H,r:Rect,t:&str,color:u32,font:H,center:bool){let mut r=r;let w=wide(t);let old=SelectObject(dc,font);SetBkMode(dc,1);SetTextColor(dc,color);DrawTextW(dc,w.as_ptr(),-1,&mut r,0x20|0x4|0x8000|0x800|if center{1}else{0});SelectObject(dc,old);}
impl App{
 unsafe fn hit(&mut self,r:Rect,a:Act){self.hits.push(Hit{r,a});}
 unsafe fn button(&mut self,dc:H,r:Rect,t:&str,a:Act,p:&Palette,active:bool,center:bool){if active{fill(dc,r,p.active);}let rr=if center{r}else{Rect::new(r.l+self.s(9),r.t,r.r-self.s(3),r.b)};text(dc,rr,t,p.fg,self.font,center);self.hit(r,a);}
 unsafe fn navrow(&mut self,dc:H,y:i32,label:&str,icon:H,a:Act,active:bool,p:&Palette){let r=self.rect(4,y,self.side()-4,y+29);if active{fill(dc,r,p.active);}if icon!=0{DrawIconEx(dc,self.s(12),self.s(y+5),icon,self.s(19),self.s(19),0,0,3);}else{text(dc,self.rect(10,y,34,y+29),if matches!(a,Act::Go(Place::Home)){"⌂"}else{"▧"},p.accent,self.bold,true);}text(dc,self.rect(37,y,self.side()-8,y+29),label,p.fg,self.font,false);self.hit(r,a);}
 unsafe fn paint(&mut self,dc:H){let (w,h)=self.dimensions();let p=Palette::new(self.dark);let cur=self.current();self.hits.clear();let mut full=Rect::default();GetClientRect(self.hwnd,&mut full);fill(dc,full,p.bg);fill(dc,self.rect(0,0,w,36),p.top);fill(dc,self.rect(0,36,w,80),p.bar);fill(dc,self.rect(0,80,w,120),p.bar);fill(dc,self.rect(0,120,self.side(),h-24),p.side);fill(dc,self.rect(self.side()-1,120,self.side(),h-24),p.edge);fill(dc,self.rect(0,79,w,80),p.edge);fill(dc,self.rect(0,119,w,120),p.edge);
 let available=(w-frame::RESERVED-104).max(100);let tw=(available/(self.tabs.len()as i32)).clamp(100,220);let visible=(available/tw).max(1)as usize;let start=if self.active>=visible{self.active+1-visible}else{0};let mut x=7;
 for i in start..self.tabs.len().min(start+visible){let r=self.rect(x,4,x+tw-2,36);fill(dc,r,if i==self.active{p.bar}else{p.top});let place=self.tabs[i].current();let title=self.title(place);let icon=match place{Place::Path(path)=>self.shortcuts.iter().find(|s|&s.path==path).map(|s|s.icon).unwrap_or(0),Place::Gallery=>self.shortcuts.get(3).map(|s|s.icon).unwrap_or(0),Place::Home=>0};if icon!=0{DrawIconEx(dc,self.s(x+9),self.s(12),icon,self.s(16),self.s(16),0,0,3);}else{text(dc,self.rect(x+5,4,x+30,36),if *place==Place::Home{"⌂"}else{"▱"},p.accent,self.font,true);}text(dc,self.rect(x+34,4,x+tw-30,36),&title,p.fg,self.font,false);text(dc,self.rect(x+tw-30,4,x+tw-4,36),"×",p.muted,self.font,true);self.hit(self.rect(x,4,x+tw-30,36),Act::Tab(i));self.hit(self.rect(x+tw-30,4,x+tw-2,36),Act::Close(i));x+=tw;}
 self.button(dc,self.rect(x+2,4,x+34,35),"+",Act::NewTab,&p,false,true);self.drag_from=self.s(x+36);
 for (i,act) in [Act::Minimize,Act::Maximize,Act::Exit].into_iter().enumerate(){let l=w-frame::RESERVED+i as i32*frame::BUTTON;let r=self.rect(l,0,l+frame::BUTTON,frame::HEIGHT);let hover=self.hover==Some(i);if hover{fill(dc,r,if i==2{rgb(196,43,28)}else{p.active});}frame::glyph(dc,r,i as i32,IsZoomed(self.hwnd)!=0,if hover&&i==2{rgb(255,255,255)}else{p.fg},self.dpi);self.hit(r,act);}
 for (i,(label,a)) in [("←",Act::Back),("→",Act::Forward),("↑",Act::Up),("⟳",Act::Refresh)].into_iter().enumerate(){let x=4+i as i32*36;self.button(dc,self.rect(x,39,x+34,76),label,a,&p,false,true);}let search_w=(w/4).clamp(140,310);rounded(dc,self.rect(148,41,w-search_w-10,74),p.field,self.s(7));rounded(dc,self.rect(w-search_w,41,w-8,74),p.field,self.s(7));text(dc,self.rect(w-31,41,w-9,74),"⌕",p.muted,self.bold,true);
 let mut x=8;let tool_items=vec![(self.tr("⊕ New ▾","⊕ Ny ▾"),Act::New,90),("✂".into(),Act::Verb("cut",false),42),("▣".into(),Act::Verb("copy",false),42),("▤".into(),Act::Verb("paste",true),42),("A▏".into(),Act::Verb("rename",false),42),("♲".into(),Act::Verb("delete",false),42),(self.tr("↕ Sort ▾","↕ Sortér ▾"),Act::Sort,92),(self.tr("☷ View ▾","☷ Vis ▾"),Act::View,88),(self.tr("▽ Filter ▾","▽ Filter ▾"),Act::Filter,94),("···".into(),Act::More,36)];for (label,a,ww) in tool_items{if x+ww>w-100{if matches!(a,Act::More){self.button(dc,self.rect(w-100,83,w-68,117),&label,a,&p,false,true);}continue}self.button(dc,self.rect(x,83,x+ww,117),&label,a,&p,false,true);x+=ww;}let det=self.tr("▥ Details","▥ Detaljer");self.button(dc,self.rect(w-96,83,w-4,117),&det,Act::Details,&p,self.details,true);
 let mut y=126;let home=self.tr("Home","Start");self.navrow(dc,y,&home,0,Act::Go(Place::Home),cur==Place::Home,&p);y+=29;let gal=self.tr("Gallery","Galleri");self.navrow(dc,y,&gal,0,Act::Go(Place::Gallery),cur==Place::Gallery,&p);y+=36;fill(dc,self.rect(12,y,self.side()-12,y+1),p.edge);y+=8;
 let nav:Vec<_>=self.shortcuts.iter().map(|s|(s.name.clone(),s.path.clone(),s.icon,s.pinned)).collect();for (i,(name,path,icon,pin)) in nav.into_iter().enumerate(){if y+29>h-28{break}if i==6&&!pin{fill(dc,self.rect(12,y,self.side()-12,y+1),p.edge);y+=8;}let name=if self.danish{match name.as_str(){"Desktop"=>"Skrivebord".into(),"Downloads"=>"Overførsler".into(),"Documents"=>"Dokumenter".into(),"Pictures"=>"Billeder".into(),"Music"=>"Musik".into(),"Videos"=>"Videoer".into(),"This PC"=>"Denne pc".into(),"Network"=>"Netværk".into(),"Recycle Bin"=>"Papirkurv".into(),_=>name}}else{name};let place=Place::Path(path);self.navrow(dc,y,&name,icon,Act::Go(place.clone()),cur==place,&p);if pin{text(dc,self.rect(self.side()-20,y,self.side()-6,y+29),"•",p.muted,self.font,true);}y+=29;}
 if cur==Place::Home{let left=self.side()+20;let right=w-if self.details{232}else{0};let cols=self.cols(w);let cards=self.home_cards();let cw=((right-left-12)/cols).max(100);let heading=if self.favorites{self.tr("Favorites","Favoritter")}else{self.tr("Quick access","Hurtig adgang")};text(dc,self.rect(left,122,right,151),&format!("⌄  {heading}"),p.fg,self.bold,false);for (j,i) in cards.iter().enumerate(){let s=&self.shortcuts[*i];let x=left+(j as i32%cols)*cw;let y=151+(j as i32/cols)*58;let r=self.rect(x,y,x+cw-5,y+54);let name=s.name.clone();let sub=if s.pinned{self.tr("Pinned folder","Fastgjort mappe")}else{self.tr("Stored locally","Gemt lokalt")};let icon=s.icon;let place=Place::Path(s.path.clone());if icon!=0{DrawIconEx(dc,self.s(x+8),self.s(y+9),icon,self.s(34),self.s(34),0,0,3);}text(dc,self.rect(x+53,y+3,x+cw-7,y+25),&name,p.fg,self.bold,false);text(dc,self.rect(x+53,y+25,x+cw-7,y+47),&sub,p.muted,self.font,false);self.hit(r,Act::Go(place));}let y=self.content_top(w)-35;let recent=self.tr("◷ Recent","◷ Seneste");let fav=self.tr("☆ Favorites","☆ Favoritter");let r=self.rect(left,y,left+100,y+29);rounded(dc,r,if !self.favorites{p.accent}else{p.active},self.s(29));text(dc,r,&recent,if !self.favorites{rgb(10,25,30)}else{p.fg},self.font,true);self.hit(r,Act::Recent);let r=self.rect(left+106,y,left+218,y+29);rounded(dc,r,if self.favorites{p.accent}else{p.active},self.s(29));text(dc,r,&fav,if self.favorites{rgb(10,25,30)}else{p.fg},self.font,true);self.hit(r,Act::Favorite);if self.favorites&&cards.is_empty(){text(dc,self.rect(left,y+40,right,y+80),&self.tr("Pin a folder from the ··· menu to add it here.","Fastgør en mappe fra ··· menuen for at tilføje den her."),p.muted,self.font,false);}}
 if cur==Place::Gallery{let heading=match self.gallery_mode{0=>self.tr("Gallery — Pictures, Downloads & Screenshots","Galleri — Billeder, Overførsler og Skærmbilleder"),_=>self.tr("Gallery — pictures only (limited search)","Galleri — kun Billeder (begrænset søgning)")};text(dc,self.rect(self.side()+20,122,w-10,154),&heading,p.fg,self.bold,false);}
 if !self.special_grouped{if let Place::Path(ref path)=cur{let heading=if path==shell::THIS_PC{Some(self.tr("Devices and drives","Enheder og drev"))}else if path==shell::NETWORK{Some(self.tr("Network devices","Netværksenheder"))}else{None};if let Some(heading)=heading{text(dc,self.rect(self.side()+12,122,w-10,154),&format!("⌄  {heading}"),p.fg,self.bold,false);}}}
 if self.details{let x=w-232;fill(dc,self.rect(x,120,w,h-24),p.side);fill(dc,self.rect(x,120,x+1,h-24),p.edge);text(dc,self.rect(x+14,130,w-12,166),&self.tr("Details","Detaljer"),p.fg,self.bold,false);text(dc,self.rect(x+14,171,w-12,198),&self.title(&cur),p.fg,self.bold,false);text(dc,self.rect(x+14,200,w-12,226),&format!("{} {}",self.selected,self.tr("selected","markeret")),p.muted,self.font,false);let prop=self.tr("Properties…","Egenskaber…");self.button(dc,self.rect(x+14,240,w-14,273),&prop,Act::Verb("properties",false),&p,true,true);}
 self.paint_status(dc,w,h,&p);
 }
 unsafe fn paint_status(&self,dc:H,w:i32,h:i32,p:&Palette){ fill(dc,self.rect(0,h-24,w,h),p.bar);fill(dc,self.rect(0,h-24,w,h-23),p.edge);let msg=if !self.status.is_empty(){self.status.clone()}else if let Some(n)=self.count{if self.selected>0{format!("{} {}  |  {} {}",n,self.tr("items","elementer"),self.selected,self.tr("selected","markeret"))}else{format!("{} {}",n,self.tr("items","elementer"))}}else{String::new()};text(dc,self.rect(11,h-23,w-7,h),&msg,p.muted,self.font,false);
 }
}
unsafe extern "system" fn wndproc(h:H,m:u32,w:usize,l:isize)->isize{
 // A Shell COM call can pump messages while App is borrowed. Do not lose
 // its completion/failure (or leave the host hidden) in that nested loop.
 if matches!(m,shell::COMPLETE|shell::FAILED)&&APP.with(|c|c.try_borrow_mut().is_err()){
  DEFERRED_NAV.with(|q|q.borrow_mut().push((m,w,l)));return 0
 }
 if m==UPDATE{UPDATE_QUEUED.with(|q|q.set(false));}
 if m==0x0083{return frame::calc(h,l,w)}
 if m==0x0005{if w!=1{PostMessageW(h,LAYOUT,0,0);}return 0}
 if m==0x0002{APP.with(|cell|{if let Ok(mut a)=cell.try_borrow_mut(){a.take();}});PostQuitMessage(0);return 0;}
 APP.with(|cell|{let Ok(mut slot)=cell.try_borrow_mut()else{
 if m==0x14{return 1}if m==0xf{let mut ps:Paint=zeroed();let dc=BeginPaint(h,&mut ps);if dc!=0{fill(dc,ps.rect,theme::background());}EndPaint(h,&ps);PostMessageW(h,LAYOUT,0,0);return 0}return DefWindowProcW(h,m,w,l)};let Some(a)=slot.as_mut()else{if m==shell::COMPLETE&&l!=0{drop(Box::from_raw(l as *mut String));return 0}return DefWindowProcW(h,m,w,l)};match m{
 LAYOUT=>{a.layout();0},0x0084=>frame::hit(h,l,a.dpi,a.drag_from),0x0200=>{let p=frame::point(l);let (width,_)=a.dimensions();let x=a.logical(p.x);let y=a.logical(p.y);let start=width-frame::RESERVED;let next=if y>=0&&y<frame::HEIGHT&&x>=start&&x<width{Some(((x-start)/frame::BUTTON)as usize)}else{None};if next!=a.hover{a.hover=next;let r=a.rect(start,0,width,frame::HEIGHT);InvalidateRect(h,&r,0);}if next.is_some(){let mut t=TrackMouse{size:size_of::<TrackMouse>()as u32,flags:2,hwnd:h,hover:0};TrackMouseEvent(&mut t);}0},0x02a3=>{if a.hover.take().is_some(){let (width,_)=a.dimensions();let r=a.rect(width-frame::RESERVED,0,width,frame::HEIGHT);InvalidateRect(h,&r,0);}0},0x0014=>1,0x000f=>{let mut ps:Paint=zeroed();let dc=BeginPaint(h,&mut ps);if dc!=0{let(w,h)=a.dimensions();let p=Palette::new(a.dark);if ps.rect.t>=a.s(h-24){a.paint_status(dc,w,h,&p);}else if a.details&&ps.rect.l>=a.s(w-218)&&ps.rect.t>=a.s(200)&&ps.rect.b<=a.s(226){let r=a.rect(w-218,200,w-12,226);fill(dc,r,p.side);text(dc,r,&format!("{} {}",a.selected,a.tr("selected","markeret")),p.muted,a.font,false);}else{a.paint(dc);}}EndPaint(h,&ps);0},0x0202=>{let x=(l as u16 as i16)as i32;let y=((l>>16)as u16 as i16)as i32;if let Some(hit)=a.hits.iter().find(|r|r.r.contains(x,y)).map(|r|r.a.clone()){a.action(hit);}0},0x0133|0x0138=>{let p=Palette::new(a.dark);SetTextColor(w as H,p.fg);SetBkColor(w as H,p.field);a.brush},0x02e0=>{a.dpi=(w as u16 as u32).max(96);let r=*(l as *const Rect);SetWindowPos(h,0,r.l,r.t,r.r-r.l,r.b-r.t,0x14);a.apply_theme();PostMessageW(h,LAYOUT,0,0);0},0x0024=>{if l!=0{let p=l as *mut Point;(*p.add(3)).x=a.s(760);(*p.add(3)).y=a.s(480);}0},shell::COMPLETE=>{if l!=0{let p=*Box::from_raw(l as *mut String);if w==a.browser.epoch(){if p.is_empty()&&a.pending.as_ref().and_then(|v|v.place.as_ref()).is_none(){a.navigation_failed("Windows did not return a location name.");}else{a.complete(p);}}}0},shell::FAILED=>{if w==a.browser.epoch(){a.navigation_failed("Windows Shell could not navigate to this location.");}0},UPDATE=>{a.status_update();0},drives::READY=>{if SPECIAL_VIEW.with(|v|v.get())==1{RedrawWindow(a.host,null(),0,REDRAW_THEMED);}0},_=>DefWindowProcW(h,m,w,l)}})
}
unsafe fn focus_edit(h:H){SetFocus(h);SendMessageW(h,0xb1,0,-1);}
unsafe extern "system" fn autosize_list(h:H,_:isize)->i32{
 if class_name(h)=="SysListView32"{let header=SendMessageW(h,0x101f,0,0);if header!=0{let n=SendMessageW(header,0x1200,0,0).clamp(0,128);for i in 0..n{SendMessageW(h,0x101e,i as usize,-2);}}}1
}
impl App{
 unsafe fn create_folder(&mut self){
  let Place::Path(p)=self.current()else{self.error("Open a writable file-system folder first");return};
  let dir=Path::new(&p);if !dir.is_dir(){self.error("Open a writable file-system folder first");return}
  let base=self.tr("New folder","Ny mappe");for i in 1..1000{let name=if i==1{base.clone()}else{format!("{base} ({i})")};let path=dir.join(name);match std::fs::create_dir(&path){Ok(())=>{self.browser.focus();if !self.browser.select_path(&path.to_string_lossy()){self.browser.refresh();self.browser.select_path(&path.to_string_lossy());}request_status(self.hwnd);return},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>{self.error(&e.to_string());return}}}self.error("No available folder name");
 }
 unsafe fn new_window(&mut self){
  let arg=match self.current(){Place::Home=>"--home".into(),Place::Gallery=>"--gallery".into(),Place::Path(p)=>p};
  let result=std::env::current_exe().and_then(|exe|std::process::Command::new(exe).arg(arg).spawn());if let Err(e)=result{self.error(&e.to_string());}
 }
 unsafe fn address_history(&mut self){
  let entries:Vec<_>=self.tabs[self.active].history.iter().enumerate().map(|(i,p)|(i as u32+1,match p{Place::Path(p)=>p.clone(),_=>self.title(p)})).collect();
  let menu=CreatePopupMenu();if menu==0{return}for (id,t) in &entries{AppendMenuW(menu,if *id as usize==self.tabs[self.active].cursor+1{8}else{0},*id as usize,wide(&t.replace('&',"&&")).as_ptr());}
  let mut r=Rect::default();GetClientRect(self.address,&mut r);let mut pt=Point{x:0,y:r.b};ClientToScreen(self.address,&mut pt);let id=TrackPopupMenu(menu,0x100|2,pt.x,pt.y,0,self.hwnd,null());DestroyMenu(menu);
  if id>0{let i=(id-1)as usize;if let Some(p)=self.tabs[self.active].history.get(i).cloned(){self.navigate(p,self.active,Way::History(i));}}else{focus_edit(self.address);}
 }
 unsafe fn change_view(&mut self,index:i32)->bool{
  let Some((mode,size))=crate::model::view_shortcut(index)else{return false};
  self.browser.mode_size(mode,size);self.browser.selection_options();self.theme_view();self.browser.focus();true
 }
 unsafe fn cycle_focus(&self,back:bool,focus:H){
  // Only real keyboard-focusable regions, not the native parent window.
  let idx=if focus==self.address{0}else if focus==self.search{1}else{2};let n=if back{(idx+2)%3}else{(idx+1)%3};match n{0=>focus_edit(self.address),1=>focus_edit(self.search),_=>{if IsWindowVisible(self.host)==0||!self.browser.focus(){focus_edit(self.address);}}}
 }
}
unsafe fn shortcut(m:&Msg)->bool{
 if !matches!(m.message,0x100|0x104|0x020B){return false}
 APP.with(|cell|{
  let Ok(mut slot)=cell.try_borrow_mut()else{return false};let Some(a)=slot.as_mut()else{return false};
  // Never steal input from Shell dialogs, other windows or inline rename.
  if m.hwnd!=a.hwnd&&IsChild(a.hwnd,m.hwnd)==0{return false}
  let focus=GetFocus();let in_view=focus==a.host||IsChild(a.host,focus)!=0;
  if m.message==0x020B{let button=(m.w>>16)&0xffff;if button==1||button==2{a.action(if button==1{Act::Back}else{Act::Forward});return true}return false}
  let ctrl=GetKeyState(0x11)<0;let alt=GetKeyState(0x12)<0;let shift=GetKeyState(0x10)<0;let key=m.w as i32;
  let editing=focus==a.address||focus==a.search||(in_view&&class_name(focus)=="Edit")||(in_view&&class_name(focus)=="EDIT");
  if key==13&&!ctrl&&!alt&&focus==a.address{a.go_text();return true}
  if key==13&&!ctrl&&!alt&&focus==a.search{a.search_text();return true}
  if in_view&&editing{return false} // Enter, Escape, Delete, arrows and clipboard for inline rename.
  if alt&&!ctrl{match key{0x44=>focus_edit(a.address),0x25=>a.action(Act::Back),0x27=>a.action(Act::Forward),0x26=>a.action(Act::Up),0x50 if shift=>a.action(Act::Details),0x0d if in_view&&!editing=>{if !a.browser.accelerator(m){a.action(Act::Verb("properties",false));}request_status(a.hwnd);},_=>{if in_view&&!editing&&!matches!(key,0x73|0x20)&&a.browser.accelerator(m){request_status(a.hwnd);return true}return false}}return true}
  if !ctrl&&!alt{match key{
   0x72=>{focus_edit(a.search);return true},0x73=>{a.address_history();return true},0x74=>{a.action(Act::Refresh);return true},0x75=>{a.cycle_focus(shift,focus);return true},0x7a=>{a.action(Act::Maximize);return true},0x08 if !editing=>{a.action(Act::Back);return true},0x1b if focus==a.address||focus==a.search=>{a.fields();a.browser.focus();return true},_=>{}
  }}
  if ctrl&&!alt{
   let index=if (0x31..=0x39).contains(&key){key-0x30}else if (0x61..=0x69).contains(&key){key-0x60}else{0};
   if index>0{if shift{if !editing&&!transitioning(a.host){return a.change_view(index);}return false}else{if let Some(i)=crate::model::tab_shortcut(index,a.tabs.len()){a.action(Act::Tab(i));}return true}}
   match key{
    0x54 if !shift=>a.action(Act::NewTab),0x57 if !shift=>a.action(Act::Close(a.active)),0x4e if !shift=>a.new_window(),0x4e if shift=>{if a.pending.is_none()&&!transitioning(a.host){if !in_view||!a.browser.accelerator(m){a.create_folder();}request_status(a.hwnd);}},
    0x4c if !shift=>focus_edit(a.address),0x45|0x46 if !shift=>focus_edit(a.search),0x52 if !shift=>a.action(Act::Refresh),
    0x09=>{let n=a.tabs.len();let i=if shift{(a.active+n-1)%n}else{(a.active+1)%n};a.action(Act::Tab(i));},0x6b if !editing=>{EnumChildWindows(a.host,Some(autosize_list),0);},
    _=>{
     if editing{return false}
     if key==0x41&&!shift&&in_view{let handled=a.browser.accelerator(m)||a.browser.select_all();request_status(a.hwnd);return handled}
     if key==0x44&&!shift&&in_view{if !a.browser.accelerator(m){a.action(Act::Verb("delete",false));}request_status(a.hwnd);return true}
     if in_view&&a.browser.accelerator(m){request_status(a.hwnd);return true}
     return false
    }
   }return true
  }
  if in_view&&!editing{
   if a.browser.accelerator(m){request_status(a.hwnd);return true}
   if key==0x71&&!shift&&!alt&&a.browser.rename(){request_status(a.hwnd);return true}
  }
  false
 })
}
unsafe fn drain_navigation(h:H){
 let queued=DEFERRED_NAV.with(|q|std::mem::take(&mut *q.borrow_mut()));
 for (m,w,l) in queued{if IsWindow(h)!=0{wndproc(h,m,w,l);}else if m==shell::COMPLETE&&l!=0{drop(Box::from_raw(l as *mut String));}}
}
pub unsafe fn run(){SetProcessDpiAwarenessContext(-4);if OleInitialize(null_mut())<0{MessageBoxW(0,wide("Could not initialize Windows OLE.").as_ptr(),wide("File Explorer Lite").as_ptr(),0x10);return}let class=wide("FileExplorerLite.Main");let inst=GetModuleHandleW(null());let icon=LoadIconW(inst,101usize as *const u16);let icon=if icon==0{LoadIconW(0,32512usize as *const u16)}else{icon};let wc=WClass{size:size_of::<WClass>()as u32,style:0,proc:Some(wndproc),cls_extra:0,wnd_extra:0,instance:inst,icon,cursor:LoadCursorW(0,32512usize as *const u16),background:0,menu:null(),class:class.as_ptr(),small:icon};if RegisterClassExW(&wc)==0{OleUninitialize();return}let _=scrollbar::register();let host_class=wide("FileExplorerLite.Host");let host_wc=WClass{size:size_of::<WClass>()as u32,style:0,proc:Some(hostproc),cls_extra:0,wnd_extra:0,instance:inst,icon:0,cursor:LoadCursorW(0,32512usize as *const u16),background:0,menu:null(),class:host_class.as_ptr(),small:0};if RegisterClassExW(&host_wc)==0{OleUninitialize();return}
 let h=CreateWindowExW(0,class.as_ptr(),wide("File Explorer Lite").as_ptr(),0x00cf0000|0x02000000|0x04000000,0x80000000u32 as i32,0x80000000u32 as i32,1200,780,0,0,inst,null_mut());if h==0{OleUninitialize();return}let initial=std::env::args_os().nth(1).map(|p|match p.to_string_lossy().as_ref(){"--home"=>Place::Home,"--gallery"=>Place::Gallery,_=>Place::Path(p.to_string_lossy().into_owned())}).unwrap_or(Place::Home);match App::new(h,initial.clone()){Ok(a)=>APP.with(|c|*c.borrow_mut()=Some(a)),Err(e)=>{MessageBoxW(h,wide(&e).as_ptr(),wide("File Explorer Lite").as_ptr(),0x10);DestroyWindow(h);OleUninitialize();return}}APP.with(|c|{let mut slot=c.borrow_mut();let a=slot.as_mut().unwrap();a.fields();a.navigate(initial,0,Way::Switch);});SetWindowPos(h,0,0,0,0,0,0x0027);ShowWindow(h,5);PostMessageW(h,LAYOUT,0,0);UpdateWindow(h);let mut m:Msg=zeroed();loop{drain_navigation(h);let r=GetMessageW(&mut m,0,0,0);if r<=0{break}if shortcut(&m){continue}let update=matches!(m.message,0x0201|0x0202|0x0203|0x0205|0x0101|0x0105|0x0215)&&APP.with(|c|c.try_borrow().ok().and_then(|a|a.as_ref().map(|a|m.hwnd==a.host||IsChild(a.host,m.hwnd)!=0)).unwrap_or(false));TranslateMessage(&m);DispatchMessageW(&m);if update{request_status(h);}}drain_navigation(h);APP.with(|c|{c.borrow_mut().take();});OleUninitialize();}
