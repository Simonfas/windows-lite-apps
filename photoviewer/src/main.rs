#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
mod win;mod image;mod ui;mod settings;mod personalize;mod editor;
use settings::Settings;
use win::*;use image::Image;use ui::*;use editor::EDIT;
use std::{cell::{Cell,RefCell},ffi::OsString,mem::{zeroed,size_of},os::windows::ffi::OsStringExt,path::{Path,PathBuf},ptr::{null,null_mut}};
const APP_ICON:usize=101;
unsafe fn app_icon(size:i32)->H{LoadImageW(GetModuleHandleW(null()),APP_ICON as W,1,size,size,0x8000)}
const STYLE:u32=0x02cf0000;const TOP:i32=48;const BOTTOM:i32=44;
// Redraw the entire client on horizontal/vertical size changes; keep native double clicks.
const CLASS_STYLE:u32=0x0001|0x0002|0x0008;
const WVR_REDRAW:isize=0x0300;
const DEFAULT_PROC:isize=isize::MIN;
thread_local!{static APP:RefCell<Option<App>>=RefCell::new(None);static FULLSCREEN:Cell<bool>=Cell::new(false);static DEFERRED_PAINT:Cell<H>=Cell::new(null_mut());}
#[derive(Clone)] enum Popup{Delete(PathBuf),Error(String),Info(String)}
struct App{hwnd:H,factory:Com,image:Option<Image>,path:Option<PathBuf>,bytes:u64,zoom:i32,full:bool,placement:Placement,hover:i32,pressed:i32,slide:bool,popup:Option<Popup>,focus:i32,font:H,heading:H,settings:Settings,logo:H,more:bool,menu_focus:i32,busy:bool,tracking_mouse:bool,tip:i32,edit:H,title_width:i32,editor:Option<Box<editor::Editor>>}
impl Drop for App{fn drop(&mut self){unsafe{DeleteObject(self.font);DeleteObject(self.heading);}}}
impl App{
 unsafe fn new()->Self{let settings=Settings::load();set_light(settings.light);Self{hwnd:null_mut(),factory:image::factory(),image:None,path:None,bytes:0,zoom:0,full:false,placement:Placement::default(),hover:0,pressed:0,slide:false,popup:None,focus:CANCEL,font:font(14,400),heading:font(19,600),settings,logo:app_icon(64),more:false,menu_focus:0,busy:false,tracking_mouse:false,tip:0,edit:null_mut(),title_width:0,editor:None}}
 unsafe fn client(&self)->Rect{let mut r=Rect::default();GetClientRect(self.hwnd,&mut r);r}
 unsafe fn redraw(&self){InvalidateRect(self.hwnd,null(),0);}
 fn tip_text(&self,id:i32)->&str{match id{EDIT=>self.tr("Edit image (Ctrl+E)","Redigér billede (Ctrl+E)"),OPEN=>self.tr("Open image (Ctrl+O)","Åbn billede (Ctrl+O)"),ROT=>self.tr("Rotate (R)","Rotér (R)"),DEL=>self.tr("Move to Recycle Bin (Del)","Flyt til papirkurven (Del)"),MORE=>self.tr("More options (Ctrl+M)","Flere indstillinger (Ctrl+M)"),MIN=>self.tr("Minimize","Minimér"),MAX=>self.tr("Maximize / Restore","Maksimér / Gendan"),CLOSE=>self.tr("Close","Luk"),FIT=>self.tr("Fit to window (0)","Tilpas til vindue (0)"),ZOOM=>self.tr("Zoom options","Zoomindstillinger"),OUT=>self.tr("Zoom out (-)","Zoom ud (-)"),IN=>self.tr("Zoom in (+)","Zoom ind (+)"),SLIDE=>self.tr("Adjust zoom","Justér zoom"),FULL=>self.tr("Full screen (F11)","Fuld skærm (F11)"),PREV=>self.tr("Previous image (←)","Forrige billede (←)"),NEXT=>self.tr("Next image (→)","Næste billede (→)"),RENAME=>self.tr("Rename image (F2)","Omdøb billede (F2)"),_=>""}}
 fn tip_rect(&self,r:Rect,id:i32)->Rect{let a=self.control(id,r);let width=(self.tip_text(id).chars().count() as i32*8+20).clamp(54,r.w().max(54));let x=(a.left+a.w()/2-width/2).clamp(0,(r.w()-width).max(0));let y=if a.bottom+34<=r.bottom{a.bottom+5}else{a.top-33};Rect::new(x,y.max(0),width,28)}
 unsafe fn hide_tip(&mut self){KillTimer(self.hwnd,1);if self.tip!=0{let a=self.tip_rect(self.client(),self.tip);self.tip=0;InvalidateRect(self.hwnd,&a,0);}}
 unsafe fn arm_tip(&mut self,id:i32){self.hide_tip();if self.editor.is_none()&&!self.full&&!self.more&&self.popup.is_none()&&self.edit.is_null()&&self.pressed==0&&!self.tip_text(id).is_empty(){SetTimer(self.hwnd,1,550,null_mut());}}
 unsafe fn show_tip(&mut self){KillTimer(self.hwnd,1);let mut p=Point::default();if GetCursorPos(&mut p)==0{return}ScreenToClient(self.hwnd,&mut p);let id=self.hit(self.client(),p.x,p.y);if id==self.hover&&id!=0&&self.editor.is_none()&&!self.full&&!self.more&&self.popup.is_none()&&self.edit.is_null()&&self.pressed==0&&!self.tip_text(id).is_empty(){self.tip=id;let a=self.tip_rect(self.client(),id);InvalidateRect(self.hwnd,&a,0);}}
 unsafe fn start_rename(&mut self){if !self.edit.is_null()||self.full{return}let path=match &self.path{Some(p)=>p,None=>return};let stem=path.file_stem().unwrap_or_default().to_string_lossy().into_owned();let a=title_bounds(self.client(),self.title_width.max(244));if a.w()<40{return}self.hide_tip();self.hover=0;let e=CreateWindowExW(0,wide("EDIT").as_ptr(),wide(&stem).as_ptr(),0x50010080|0x00800000,a.left+5,a.top+10,a.w()-10,28,self.hwnd,501usize as H,GetModuleHandleW(null()),null_mut());if e.is_null(){return}self.edit=e;SendMessageW(e,0x30,self.font as usize,1);SendMessageW(e,0x00c5,255,0);SendMessageW(e,0x00b1,0,-1);SetFocus(e);self.redraw();}
 unsafe fn finish_rename(&mut self,commit:bool){let e=self.edit;if e.is_null(){return}let mut b=vec![0u16;GetWindowTextLengthW(e).max(0) as usize+1];let n=GetWindowTextW(e,b.as_mut_ptr(),b.len() as i32).max(0) as usize;self.edit=null_mut();DestroyWindow(e);SetFocus(self.hwnd);self.redraw();if !commit{return}let name=String::from_utf16_lossy(&b[..n]);let old=match self.path.clone(){Some(p)=>p,None=>return};if name.as_str()==&*old.file_stem().unwrap_or_default().to_string_lossy(){return}if !valid_stem(&name){self.error(self.tr("Invalid file name. Enter a name without Windows-reserved characters.","Ugyldigt filnavn. Indtast et navn uden Windows-reserverede tegn."));return}let mut filename=OsString::from(name);if let Some(ext)=old.extension(){filename.push(".");filename.push(ext);}let target=old.with_file_name(filename);if MoveFileExW(image::path_w(&old).as_ptr(),image::path_w(&target).as_ptr(),0)==0{self.error(self.tr("Could not rename the file. The name may already exist or the file may be in use.","Filen kunne ikke omdøbes. Navnet findes muligvis allerede, eller filen er i brug."));return}self.path=Some(target);self.title();self.redraw();}
 unsafe fn save_as(&mut self){let source=match self.path.clone(){Some(p)=>p,None=>return};if self.image.is_none(){return}self.hide_tip();let ext=source.extension().and_then(|x|x.to_str()).unwrap_or("img");let filter=wide(&format!("{} (*.{ext})\0*.{ext}\0PNG (*.png)\0*.png\0JPEG (*.jpg)\0*.jpg;*.jpeg\0BMP (*.bmp)\0*.bmp\0\0",self.tr("Original file (copy)","Originalfil (kopi)")));let mut b=vec![0u16;32768];let suggested=wide(&format!("{} - {}",source.file_stem().unwrap_or_default().to_string_lossy(),self.tr("copy","kopi")));let def_ext=wide(ext);let len=suggested.len().min(b.len());b[..len].copy_from_slice(&suggested[..len]);let title=wide(self.tr("Save as","Gem som"));let mut o:Ofn=zeroed();o.size=size_of::<Ofn>() as u32;o.owner=self.hwnd;o.filter=filter.as_ptr();o.title=title.as_ptr();o.file=b.as_mut_ptr();o.max_file=b.len() as u32;o.filter_index=1;o.def_ext=def_ext.as_ptr();o.flags=0x2|0x4|0x8|0x800|0x80000;if GetSaveFileNameW(&mut o)==0{return}let n=b.iter().position(|&x|x==0).unwrap_or(b.len());let mut target=PathBuf::from(OsString::from_wide(&b[..n]));let kind=o.filter_index;let wanted=match kind{1=>ext,2=>"png",3=>"jpg",4=>"bmp",_=>return};let appended=target.extension().is_none();if appended{target.set_extension(wanted);}let actual=target.extension().and_then(|x|x.to_str()).unwrap_or("");if !actual.eq_ignore_ascii_case(wanted)&&!(kind==3&&actual.eq_ignore_ascii_case("jpeg")){self.error(self.tr("The file extension must match the selected format.","Filtypen skal passe til det valgte format."));return}let same=std::fs::canonicalize(&target).ok().zip(std::fs::canonicalize(&source).ok()).map_or(false,|(a,b)|a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()));if same{self.error(self.tr("Choose a different file name to keep the original safe.","Vælg et andet filnavn for at beskytte originalen."));return}let replace=target.exists();if replace&&appended{self.error(self.tr("Enter the complete file name to confirm replacement.","Indtast hele filnavnet for at bekræfte overskrivning."));return}let result=personalize::save_as(self.factory.0,self.image.as_ref().unwrap(),&source,&target,kind,replace);if result.is_err(){self.error(self.tr("Could not save the image.","Billedet kunne ikke gemmes."));}else{self.popup=Some(Popup::Info(self.tr("Image saved successfully.","Billedet er gemt.").into()));self.focus=CANCEL;self.hover=0;self.redraw();}}

 unsafe fn start_editor(&mut self){if self.full||self.editor.is_some(){return}self.hide_tip();let result=match &self.image{Some(im)=>editor::Editor::new(im),None=>return};match result{Ok(e)=>{self.editor=Some(Box::new(e));self.hover=0;self.pressed=0;self.more=false;self.redraw();},Err(_)=>self.editor_failure()}}
 unsafe fn editor_failure(&mut self){if let Some(e)=&mut self.editor{e.end_drag();}self.pressed=0;ReleaseCapture();self.error(self.tr("Could not process the image. Try a smaller image.","Billedet kunne ikke behandles. Prøv et mindre billede."));}
 unsafe fn editor_action(&mut self,id:i32){match id{
 editor::BACK=>{let captured=self.pressed!=0||self.editor.as_ref().map_or(false,|e|e.dragging());self.editor=None;self.hover=0;self.pressed=0;if captured{ReleaseCapture();}self.redraw();},editor::SAVE=>self.save_edited(),MIN=>{ShowWindow(self.hwnd,6);},MAX=>{ShowWindow(self.hwnd,if IsZoomed(self.hwnd)!=0{9}else{3});self.redraw();},CLOSE=>{DestroyWindow(self.hwnd);},_=>{let result=if let (Some(e),Some(im))=(&mut self.editor,&self.image){e.activate(im,id)}else{Ok(())};if result.is_err(){self.editor_failure();}else{self.redraw();}}}}
 unsafe fn save_edited(&mut self){let source=match self.path.clone(){Some(p)=>p,None=>return};let filter=wide("PNG (*.png)\0*.png\0JPEG (*.jpg)\0*.jpg;*.jpeg\0BMP (*.bmp)\0*.bmp\0\0");let mut b=vec![0u16;32768];let suggested=wide(&format!("{} - {}",source.file_stem().unwrap_or_default().to_string_lossy(),self.tr("edited","redigeret")));let len=suggested.len().min(b.len());b[..len].copy_from_slice(&suggested[..len]);let title=wide(self.tr("Save edited copy","Gem redigeret kopi"));let mut o:Ofn=zeroed();o.size=size_of::<Ofn>() as u32;o.owner=self.hwnd;o.filter=filter.as_ptr();o.title=title.as_ptr();o.file=b.as_mut_ptr();o.max_file=b.len() as u32;o.filter_index=1;o.flags=0x2|0x4|0x8|0x800|0x80000;if GetSaveFileNameW(&mut o)==0{return}let n=b.iter().position(|&x|x==0).unwrap_or(b.len());let mut target=PathBuf::from(OsString::from_wide(&b[..n]));let kind=o.filter_index+1;let wanted=match kind{2=>"png",3=>"jpg",4=>"bmp",_=>return};let appended=target.extension().is_none();if appended{target.set_extension(wanted);}let actual=target.extension().and_then(|x|x.to_str()).unwrap_or("");if !actual.eq_ignore_ascii_case(wanted)&&!(kind==3&&actual.eq_ignore_ascii_case("jpeg")){self.error(self.tr("The file extension must match the selected format.","Filtypen skal passe til det valgte format."));return}let same=std::fs::canonicalize(&target).ok().zip(std::fs::canonicalize(&source).ok()).map_or(false,|(a,b)|a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()));if same{self.error(self.tr("Choose a new file name. The original is protected.","Vælg et nyt filnavn. Originalen er beskyttet."));return}let replace=target.exists();if replace&&appended{self.error(self.tr("Enter the complete file name to confirm replacement.","Indtast hele filnavnet for at bekræfte overskrivning."));return}let output=match (&self.editor,&self.image){(Some(e),Some(im))=>e.output(im),_=>return};let result=output.and_then(|im|personalize::save_as(self.factory.0,&im,&source,&target,kind,replace));if result.is_err(){self.error(self.tr("Could not save edited image.","Det redigerede billede kunne ikke gemmes."));}else{self.popup=Some(Popup::Info(self.tr("Edited copy saved. The original is unchanged.","Redigeret kopi gemt. Originalen er uændret.").into()));self.focus=CANCEL;self.hover=0;self.redraw();}}
 unsafe fn zoom_menu(&mut self){if self.image.is_none(){return}let m=CreatePopupMenu();if m.is_null(){return}AppendMenuW(m,0,500,wide(self.tr("Fit to window","Tilpas til vindue")).as_ptr());for z in [25,50,75,100,125,150,200,300,400]{AppendMenuW(m,if self.zoom==z{8}else{0},1000+z as usize,wide(&format!("{} %",z)).as_ptr());}let a=self.control(ZOOM,self.client());let mut p=Point{x:a.left,y:a.top};ClientToScreen(self.hwnd,&mut p);let id=TrackPopupMenu(m,0x100|2|0x20,p.x,p.y,0,self.hwnd,null());DestroyMenu(m);if id==500{self.zoom=0;}else if id>=1025&&id<=1400{self.zoom=(id-1000) as i32;}else{return}self.redraw();}
 // Invalidate only the old/new control, never the canvas on ordinary hover.
 unsafe fn invalidate_control(&self,id:i32){
     if id==0||self.full{return}let r=self.client();
     let a=if self.popup.is_some(){self.modal_button(r,id)}else if let Some(e)=&self.editor{e.control(r,id)}else if self.more&&MENU_IDS.contains(&id){self.menu_row(r,id)}else{self.control(id,r)};
     let a=a.intersection(r);if a.w()>0&&a.h()>0{InvalidateRect(self.hwnd,&a,0);}
 }
 unsafe fn set_hover(&mut self,id:i32){
     // Mouse input takes over from keyboard navigation, even over blank space.
     let old=self.hover;
     if old!=id{self.arm_tip(id);}
     let old_focus=if self.more{self.menu_focus}else{0};
     if self.more{self.menu_focus=0;}
     self.hover=id;
     for changed in hover_damage(old,id){self.invalidate_control(changed);}
     if old_focus!=old&&old_focus!=id{self.invalidate_control(old_focus);}
 }
 unsafe fn set_pressed(&mut self,id:i32){
     if id==self.pressed{return}let old=self.pressed;self.pressed=id;
     self.invalidate_control(old);self.invalidate_control(id);
 }
 unsafe fn set_menu_focus(&mut self,id:i32){
     self.hide_tip();let old=menu_highlight(self.hover,self.menu_focus);
     let old_hover=self.hover;
     self.hover=0;self.menu_focus=id;
     for changed in hover_damage(old,id){self.invalidate_control(changed);}
     if old_hover!=old&&old_hover!=id{self.invalidate_control(old_hover);}
 }
 fn tr<'a>(&self,en:&'a str,da:&'a str)->&'a str{self.settings.tr(en,da)}
 fn area(&self,r:Rect)->Rect{if self.full{r}else{Rect::new(0,TOP,r.w(),(r.h()-TOP-BOTTOM).max(1))}}
 fn zoom_at(&self,r:Rect)->i32{if self.zoom!=0{return self.zoom}if let Some(im)=&self.image{let a=self.area(r);((a.w().max(1) as i64*100/im.w as i64).min(a.h().max(1) as i64*100/im.h as i64).min(100) as i32).max(1)}else{100}}
 unsafe fn title(&mut self){
     let filename=self.path.as_ref().and_then(|p|p.file_name()).map(|s|s.to_string_lossy().into_owned());
     self.title_width=0;
     if let Some(name)=&filename{
         // Measure once when a file is opened, renamed or cleared; no measuring on hover.
         let d=GetDC(self.hwnd);
         if !d.is_null(){let old=SelectObject(d,self.font);let w=wide(name);let mut bounds=Rect::default();if DrawTextW(d,w.as_ptr(),-1,&mut bounds,0x400|0x20|0x800)!=0{self.title_width=bounds.w();}SelectObject(d,old);ReleaseDC(self.hwnd,d);}
         if self.title_width<=0{self.title_width=(name.chars().count().min(1024) as i32*8).max(1);}
     }
     let name=filename.map(|s|format!("{} – Photo Viewer Lite",s)).unwrap_or_else(||"Photo Viewer Lite".into());SetWindowTextW(self.hwnd,wide(&name).as_ptr());
 }
 unsafe fn error(&mut self,s:&str){self.hide_tip();self.more=false;self.popup=Some(Popup::Error(s.into()));self.focus=CANCEL;self.hover=0;self.redraw();}
 unsafe fn load(&mut self,p:&Path){self.hide_tip();if !self.edit.is_null(){self.finish_rename(false);}let p=if p.is_absolute(){p.to_path_buf()}else{match std::env::current_dir(){Ok(d)=>d.join(p),Err(_)=>p.to_path_buf()}};match Image::load(self.factory.0,&p){Ok(im)=>{self.bytes=std::fs::metadata(&p).map(|m|m.len()).unwrap_or(0);self.image=Some(im);self.path=Some(p);self.zoom=0;self.title();self.redraw();},Err(_)=>self.error(self.tr("Could not open the image. It may be damaged, too large, or require a Windows image codec.","Billedet kunne ikke åbnes. Filen kan være beskadiget, for stor eller kræve en Windows-billedcodec."))}}
 unsafe fn open(&mut self){let mut buf=vec![0u16;32768];let mut o:Ofn=zeroed();let filter=wide(self.tr("Image files\0*.jpg;*.jpeg;*.jfif;*.png;*.webp;*.bmp;*.gif;*.tif;*.tiff;*.ico;*.heic;*.heif;*.avif;*.jxr;*.dds\0All files\0*.*\0","Billedfiler\0*.jpg;*.jpeg;*.jfif;*.png;*.webp;*.bmp;*.gif;*.tif;*.tiff;*.ico;*.heic;*.heif;*.avif;*.jxr;*.dds\0Alle filer\0*.*\0"));let title=wide(self.tr("Open image","Åbn billede"));o.size=size_of::<Ofn>() as u32;o.owner=self.hwnd;o.filter=filter.as_ptr();o.title=title.as_ptr();o.file=buf.as_mut_ptr();o.max_file=buf.len() as u32;o.flags=0x00001000|0x00000800|0x00080000|0x4|0x8;if GetOpenFileNameW(&mut o)!=0{let n=buf.iter().position(|&x|x==0).unwrap_or(buf.len());self.load(&PathBuf::from(OsString::from_wide(&buf[..n])));}}
 unsafe fn nav(&mut self,dir:i32){let p=match &self.path{Some(p)=>p,None=>{self.open();return}};let parent=match p.parent(){Some(p)=>p,None=>return};let current=p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();let(mut candidate,mut wrap):(Option<(String,PathBuf)>,Option<(String,PathBuf)>)=(None,None);if let Ok(rd)=std::fs::read_dir(parent){for e in rd.flatten(){let q=e.path();if !e.file_type().map(|t|t.is_file()).unwrap_or(false)||!supported(&q){continue}let key=e.file_name().to_string_lossy().to_lowercase();if key==current{continue}let better=|old:&Option<(String,PathBuf)>|old.as_ref().map_or(true,|(k,_)|if dir>0{key<*k}else{key>*k});if better(&wrap){wrap=Some((key.clone(),q.clone()));}if (if dir>0{key>current}else{key<current})&&better(&candidate){candidate=Some((key,q));}}}if let Some((_,q))=candidate.or(wrap){self.load(&q);}}
 unsafe fn zoom_by(&mut self,dir:i32){if self.image.is_none(){return}let z=self.zoom_at(self.client());self.zoom=(if dir>0{(z*5/4).max(z+1)}else{(z*4/5).min(z-1)}).clamp(1,400);self.redraw();}
 unsafe fn slider(&mut self,x:i32){if self.image.is_none(){return}let a=self.control(SLIDE,self.client());let z=1+(x-a.left-7).clamp(0,a.w()-14)*399/(a.w()-14);if z!=self.zoom{self.zoom=z;self.redraw();}}
 unsafe fn fullscreen(&mut self){if !self.full{let mut mon:Monitor=zeroed();mon.size=size_of::<Monitor>() as u32;if GetMonitorInfoW(MonitorFromWindow(self.hwnd,2),&mut mon)==0{return}self.placement.length=size_of::<Placement>() as u32;GetWindowPlacement(self.hwnd,&mut self.placement);if IsZoomed(self.hwnd)!=0{ShowWindow(self.hwnd,9);}self.full=true;FULLSCREEN.with(|x|x.set(true));SetWindowLongW(self.hwnd,-16,0x90000000u32 as i32);SetWindowPos(self.hwnd,null_mut(),mon.monitor.left,mon.monitor.top,mon.monitor.w(),mon.monitor.h(),0x20|0x4);}else{self.full=false;FULLSCREEN.with(|x|x.set(false));SetWindowLongW(self.hwnd,-16,(STYLE|0x10000000) as i32);SetWindowPlacement(self.hwnd,&self.placement);SetWindowPos(self.hwnd,null_mut(),0,0,0,0,0x20|0x4|0x1|0x2);}self.hover=0;self.redraw();}
 fn control(&self,id:i32,r:Rect)->Rect{let b=r.bottom-BOTTOM;let cy=TOP+(r.h()-TOP-BOTTOM)/2;match id{EDIT=>Rect::new(182,4,42,40),RENAME=>title_bounds(r,self.title_width),ZOOM=>Rect::new(r.right-302,b+10,64,BOTTOM-20),OPEN=>Rect::new(6,4,42,40),ROT=>Rect::new(50,4,42,40),DEL=>Rect::new(94,4,42,40),MORE=>Rect::new(138,4,42,40),MIN=>Rect::new(r.right-138,0,46,TOP),MAX=>Rect::new(r.right-92,0,46,TOP),CLOSE=>Rect::new(r.right-46,0,46,TOP),FIT=>Rect::new(r.right-344,b,40,BOTTOM),OUT=>Rect::new(r.right-236,b,36,BOTTOM),SLIDE=>Rect::new(r.right-198,b,108,BOTTOM),IN=>Rect::new(r.right-88,b,38,BOTTOM),FULL=>Rect::new(r.right-48,b,44,BOTTOM),PREV=>Rect::new(10,cy-24,36,48),NEXT=>Rect::new(r.right-46,cy-24,36,48),_=>Rect::default()}}
 fn panel(&self,r:Rect)->Rect{let w=(r.w()-32).clamp(260,440);let h=244;Rect::new((r.w()-w)/2,(r.h()-h)/2,w,h)}
 fn modal_button(&self,r:Rect,id:i32)->Rect{let p=self.panel(r);if matches!(self.popup,Some(Popup::Error(_)|Popup::Info(_))){if id==CANCEL{Rect::new(p.right-120,p.bottom-58,100,36)}else{Rect::default()}}else if id==CONFIRM{Rect::new(p.right-192,p.bottom-58,172,36)}else{Rect::new(p.right-300,p.bottom-58,98,36)}}
 fn hit(&self,r:Rect,x:i32,y:i32)->i32{if self.popup.is_some(){for id in [CANCEL,CONFIRM]{if self.modal_button(r,id).has(x,y){return id}}return 0}if let Some(e)=&self.editor{return e.hit(r,x,y)}if self.more{for id in MENU_IDS{if self.menu_enabled(id)&&self.menu_row(r,id).has(x,y){return id}}return if self.control(MORE,r).has(x,y){MORE}else{0}}if self.full{return 0}for id in IDS{if matches!(id,PREV|NEXT|RENAME|EDIT)&&self.image.is_none(){continue}if self.control(id,r).has(x,y){return id}}0}
 unsafe fn action(&mut self,id:i32){self.hide_tip();if MENU_IDS.contains(&id)&&self.popup.is_none(){self.more=false;self.hover=0;self.redraw();match id{SAVE_AS=>self.save_as(),DESKTOP|LOCK=>self.wallpaper(id==LOCK),_=>{match id{EN=>self.settings.danish=false,DA=>self.settings.danish=true,DARK=>self.settings.light=false,LIGHT_MODE=>self.settings.light=true,_=>{}}set_light(self.settings.light);if self.settings.save().is_err(){self.error(self.tr("Settings could not be saved.","Indstillingerne kunne ikke gemmes."));}self.redraw();}}return;}if let Some(p)=self.popup.clone(){match id{CANCEL=>{self.popup=None;self.hover=0;self.redraw();},CONFIRM=>{if let Popup::Delete(path)=p{self.popup=None;match image::recycle(self.hwnd,&path){Ok(())=>{self.image=None;self.path=None;self.bytes=0;self.zoom=0;self.title();self.redraw();},Err(_)=>self.error(self.tr("The image was not moved to the Recycle Bin. This location may not support recycling.","Billedet blev ikke flyttet til papirkurven. Placeringen understøtter muligvis ikke papirkurven."))}}},_=>{}}return}if self.editor.is_some(){self.editor_action(id);return}match id{EDIT=>self.start_editor(),RENAME=>self.start_rename(),ZOOM=>self.zoom_menu(),MORE=>{self.more=!self.more;self.menu_focus=0;self.hover=0;self.redraw();},OPEN=>self.open(),ROT=>{if let Some(im)=&self.image{match im.rotate(){Ok(im)=>{self.image=Some(im);self.redraw();},Err(_)=>self.error(self.tr("Could not rotate the image.","Billedet kunne ikke roteres."))}}},DEL=>{if let Some(p)=&self.path{self.popup=Some(Popup::Delete(p.clone()));self.focus=CANCEL;self.hover=0;self.redraw();}},MIN=>{ShowWindow(self.hwnd,6);},MAX=>{ShowWindow(self.hwnd,if IsZoomed(self.hwnd)!=0{9}else{3});self.redraw();},CLOSE=>{DestroyWindow(self.hwnd);},OUT=>self.zoom_by(-1),IN=>self.zoom_by(1),FULL=>self.fullscreen(),FIT=>{self.zoom=0;self.redraw();},PREV=>self.nav(-1),NEXT=>self.nav(1),24=>{self.zoom=100;self.redraw();},_=>{}}}
 // Render the dirty rectangle off-screen and present it with one BitBlt.
 // Allocate only for the damaged area and release immediately (no permanent framebuffer).
 unsafe fn paint(&self){
     let mut p:Paint=zeroed();let screen=BeginPaint(self.hwnd,&mut p);
     if screen.is_null(){EndPaint(self.hwnd,&p);return}
     let r=self.client();let dirty=p.rect.intersection(r);
     if dirty.w()>0&&dirty.h()>0{
         let mut presented=false;
         let mem=CreateCompatibleDC(screen);
         if !mem.is_null(){
             let bmp=CreateCompatibleBitmap(screen,dirty.w(),dirty.h());
             if !bmp.is_null(){
                 let old=SelectObject(mem,bmp);
                 if !old.is_null()&&old as isize != -1{
                     // Keep existing client-coordinate layout while rendering into a small bitmap.
                     if SetViewportOrgEx(mem,-dirty.left,-dirty.top,null_mut())!=0{
                         IntersectClipRect(mem,dirty.left,dirty.top,dirty.right,dirty.bottom);
                         self.paint_scene(mem,r,dirty,Point{x:-dirty.left,y:-dirty.top});
                         // Restore device coordinates before copying from bitmap origin.
                         if SetViewportOrgEx(mem,0,0,null_mut())!=0{
                             presented=BitBlt(screen,dirty.left,dirty.top,dirty.w(),dirty.h(),mem,0,0,0x00cc0020)!=0;
                         }
                     }
                     SelectObject(mem,old);
                 }
                 DeleteObject(bmp);
             }
             DeleteDC(mem);
         }
         // Preserve usability if Windows cannot allocate a temporary bitmap.
         if !presented{self.paint_scene(screen,r,dirty,Point::default());}
     }
     EndPaint(self.hwnd,&p);
 }
 unsafe fn paint_scene(&self,d:H,r:Rect,dirty:Rect,origin:Point){
 let a=self.area(r);let old=SelectObject(d,self.font);SetBkMode(d,1);
 // The interior of the opaque menu/popup hides the canvas completely.
 // Skip image scaling and alpha blending on hover inside these surfaces.
 let menu=self.menu_rect(r);let panel_rect=self.panel(r);
 let interior=|a:Rect|Rect::new(a.left+7,a.top+7,a.w()-14,a.h()-14);
 if self.more&&!self.full&&self.popup.is_none()&&interior(menu).covers(dirty){self.paint_more(d,r);SelectObject(d,old);return}
 let popup_only=self.popup.is_some()&&interior(panel_rect).covers(dirty);
 if !popup_only{
 if let Some(e)=&self.editor{e.paint(d,r,self.hover,self.settings.danish,self.heading,self.font,IsZoomed(self.hwnd)!=0);}else{
 if RectVisible(d,&a)!=0{fill(d,a,bg());if let Some(im)=&self.image{let z=self.zoom_at(r);let w=(im.w as i64*z as i64/100).max(1) as i32;let h=(im.h as i64*z as i64/100).max(1) as i32;let dc=SaveDC(d);IntersectClipRect(d,a.left,a.top,a.right,a.bottom);SetStretchBltMode(d,if z<100{4}else{3});SetBrushOrgEx(d,origin.x,origin.y,null_mut());let bounds=centered_image(a,w,h);draw_image(d,bounds.left,bounds.top,bounds.w(),bounds.h(),im);RestoreDC(d,dc);}else{let c=a.top+a.h()/2;if self.logo.is_null(){icon(d,OPEN,a.w()/2,c-68,44,muted(),false);}else{DrawIconEx(d,a.w()/2-28,c-96,self.logo,56,56,0,null_mut(),3);}SelectObject(d,self.heading);text(d,"Photo Viewer Lite",Rect::new(0,c-32,r.w(),34),text_color(),0x25);SelectObject(d,self.font);text(d,self.tr("Drop an image here, or press Ctrl+O","Træk et billede ind, eller tryk Ctrl+O"),Rect::new(0,c+4,r.w(),28),muted(),0x25);round(d,Rect::new(r.w()/2-85,c+44,170,38),hover(),border(),8);text(d,self.tr("Open an image","Åbn et billede"),Rect::new(r.w()/2-85,c+44,170,38),text_color(),0x25);}}
 if !self.full{let t=Rect::new(0,0,r.w(),TOP);let b=Rect::new(0,r.bottom-BOTTOM,r.w(),BOTTOM);fill(d,t,bar());fill(d,b,bar());let name=self.path.as_ref().and_then(|x|x.file_name()).map(|x|x.to_string_lossy()).unwrap_or_else(||"Photo Viewer Lite".into());let title_rect=if self.path.is_some(){self.control(RENAME,r)}else{title_bounds(r,160)};if self.hover==RENAME&&self.path.is_some()&&self.edit.is_null(){round(d,title_rect,hover(),hover(),7);}if self.edit.is_null(){text(d,&name,title_rect,text_color(),0x25|0x8000);}
 for id in IDS{if matches!(id,SLIDE|RENAME|ZOOM){continue}if (id==PREV||id==NEXT)&&self.image.is_none(){continue}let a=self.control(id,r);if RectVisible(d,&a)==0{continue}if !self.popup.is_some()&&(id==self.hover||id==self.pressed||id==MORE&&self.more)||id==PREV||id==NEXT{let c=if id==CLOSE{RED}else if id==PREV||id==NEXT{if id==self.hover{hover()}else{panel()}}else{hover()};round(d,Rect::new(a.left+2,a.top+2,a.w()-4,a.h()-4),c,c,8);}let enabled=self.image.is_some()||matches!(id,OPEN|MORE|MIN|MAX|CLOSE|FULL);icon(d,id,a.left+a.w()/2,a.top+a.h()/2,20,if enabled{text_color()}else{muted()},IsZoomed(self.hwnd)!=0);}
 let status=if let Some(im)=&self.image{let ext=self.path.as_ref().and_then(|p|p.extension()).map(|x|x.to_string_lossy().to_uppercase()).unwrap_or_default();format!("{}   ·   {} × {}   ·   {}",ext,im.w,im.h,format_bytes(self.bytes,self.settings.danish))}else{self.tr("No image open","Intet billede åbnet").into()};text(d,&status,Rect::new(16,b.top,(r.w()-366).max(0),BOTTOM),muted(),0x24|0x8000);let z=self.control(ZOOM,r);let zc=if self.hover==ZOOM{hover()}else{tone(rgb(45,52,63),rgb(235,239,244))};round(d,z,zc,zc,7);text(d,&format!("{} %",self.zoom_at(r)),Rect::new(z.left+2,z.top,z.w()-20,z.h()),text_color(),0x25);icon(d,ZOOM,z.right-12,z.top+z.h()/2,20,text_color(),false);let a=self.control(SLIDE,r);let y=a.top+a.h()/2;let x=a.left+7+(self.zoom_at(r).clamp(1,400)-1)*(a.w()-14)/399;let track=tone(rgb(157,163,170),rgb(156,163,175));round(d,Rect::new(a.left+7,y-2,a.w()-14,4),track,track,4);dot(d,x,y,10,tone(rgb(65,72,82),rgb(216,225,236)));dot(d,x,y,5,accent());fill(d,Rect::new(r.right-49,b.top+9,1,BOTTOM-18),border());}
 if self.more&&!self.full{self.paint_more(d,r);}
 }
 }
 if let Some(popup)=&self.popup{let p=self.panel(r);if !matches!(popup,Popup::Delete(_)){if !popup_only{shade(d,r);}round(d,Rect::new(p.left-2,p.top+5,p.w()+4,p.h()+2),tone(rgb(14,19,27),rgb(157,169,184)),tone(rgb(14,19,27),rgb(157,169,184)),13);}round(d,p,panel(),border(),12);let (heading,body,ico)=match popup{Popup::Delete(path)=>(self.tr("Move to Recycle Bin","Flyt til papirkurven"),format!("{}\n{}",self.tr("Move this image to the Recycle Bin?","Vil du flytte dette billede til papirkurven?"),path.file_name().unwrap_or_default().to_string_lossy()),DEL),Popup::Error(s)=>(self.tr("Something went wrong","Noget gik galt"),s.clone(),0),Popup::Info(s)=>(self.tr("Done","Færdig"),s.clone(),36)};let (tile,ink)=if matches!(popup,Popup::Info(_)){(tone(rgb(25,65,57),rgb(222,246,233)),tone(rgb(120,226,179),rgb(16,112,71)))}else{(tone(rgb(69,43,51),rgb(255,230,232)),tone(rgb(255,136,140),rgb(179,38,53)))};round(d,Rect::new(p.left+20,p.top+20,42,42),tile,tile,10);icon(d,ico,p.left+41,p.top+41,25,ink,false);SelectObject(d,self.heading);text(d,heading,Rect::new(p.left+76,p.top+21,p.w()-96,40),text_color(),0x24|0x8000);SelectObject(d,self.font);text(d,&body,Rect::new(p.left+20,p.top+77,p.w()-40,97),muted(),0x10|0x8000);
 for id in [CANCEL,CONFIRM]{let a=self.modal_button(r,id);if a.w()==0||RectVisible(d,&a)==0{continue}let c=if id==CONFIRM{if self.hover==id{rgb(237,83,91)}else{RED}}else if self.hover==id{tone(rgb(65,77,94),rgb(213,223,236))}else{hover()};round(d,a,c,if self.focus==id{accent()}else{c},8);text(d,if id==CONFIRM{self.tr("Move to Recycle Bin","Flyt til papirkurv")}else if matches!(popup,Popup::Error(_)|Popup::Info(_)){self.tr("Close","Luk")}else{self.tr("Cancel","Annuller")},a,if id==CONFIRM{rgb(255,255,255)}else{text_color()},0x25);}}
 if self.tip!=0&&!self.more&&self.popup.is_none(){let a=self.tip_rect(r,self.tip);round(d,a,panel(),border(),6);text(d,self.tip_text(self.tip),a,text_color(),0x25);}
 SelectObject(d,old);}
 fn menu_rect(&self,r:Rect)->Rect{Rect::new(138.min(r.w()-306).max(8),TOP+3,298,342)}
 fn menu_row(&self,r:Rect,id:i32)->Rect{let m=self.menu_rect(r);let y=match id{SAVE_AS=>7,DESKTOP=>41,LOCK=>75,EN=>141,DA=>175,DARK=>251,LIGHT_MODE=>285,_=>0};Rect::new(m.left+7,m.top+y,m.w()-14,34)}
 fn menu_enabled(&self,id:i32)->bool{match id{SAVE_AS=>self.image.is_some(),DESKTOP|LOCK=>self.image.is_some()&&!self.busy,_=>true}}
 unsafe fn paint_more(&self,d:H,r:Rect){let m=self.menu_rect(r);round(d,m,panel(),border(),12);let section=|s:&str,y:i32|{text(d,s,Rect::new(m.left+15,m.top+y,m.w()-30,24),muted(),0x24);};fill(d,Rect::new(m.left+12,m.top+115,m.w()-24,1),border());section(self.tr("Language","Sprog"),116);fill(d,Rect::new(m.left+12,m.top+218,m.w()-24,1),border());section(self.tr("Appearance","Udseende"),225);
 for (id,label) in [(SAVE_AS,self.tr("Save as...","Gem som...")),(DESKTOP,self.tr("Set as desktop background","Angiv som skrivebordsbaggrund")),(LOCK,self.tr("Set as lock screen","Angiv som låseskærm")),(EN,"English"),(DA,"Dansk"),(DARK,self.tr("Dark mode","Mørkt tema")),(LIGHT_MODE,self.tr("Light mode","Lyst tema"))]{let a=self.menu_row(r,id);if RectVisible(d,&a)==0{continue}let enabled=self.menu_enabled(id);if enabled&&menu_highlight(self.hover,self.menu_focus)==id{round(d,a,hover(),hover(),7);}let color=if enabled{text_color()}else{muted()};icon(d,id,a.left+18,a.top+17,18,color,false);text(d,label,Rect::new(a.left+36,a.top,a.w()-63,a.h()),color,0x24|0x8000);let chosen=match id{EN=>!self.settings.danish,DA=>self.settings.danish,DARK=>!self.settings.light,LIGHT_MODE=>self.settings.light,_=>false};if chosen{let x=a.right-19;let y=a.top+17;let p=CreatePen(0,2,accent());let old=SelectObject(d,p);let pts=[Point{x:x-6,y},Point{x:x-2,y:y+4},Point{x:x+6,y:y-5}];Polyline(d,pts.as_ptr(),3);SelectObject(d,old);DeleteObject(p);}}
 }
 unsafe fn wallpaper(&mut self,lock:bool){if self.busy{return}let path=match self.image.as_ref(){Some(im)=>personalize::export(self.factory.0,im,lock),None=>return};let path=match path{Ok(p)=>p,Err(_)=>{self.error(self.tr("Could not prepare the image for Windows personalization.","Billedet kunne ikke klargøres til Windows-personalisering."));return}};let hwnd=self.hwnd as usize;self.busy=true;self.redraw();let started=std::thread::Builder::new().name("personalization".into()).spawn(move||{let ok=personalize::apply(&path,lock).is_ok();if !ok{let _=std::fs::remove_file(&path);}unsafe{PostMessageW(hwnd as H,0x8051,ok as usize,lock as isize);}});if started.is_err(){self.busy=false;self.error(self.tr("Could not start Windows personalization.","Windows-personalisering kunne ikke startes."));}}
 unsafe fn menu(&mut self,x:i32,y:i32){if self.popup.is_some()||self.more||self.editor.is_some(){return}let m=CreatePopupMenu();if m.is_null(){return}for (id,s) in [(OPEN,self.tr("Open image...\tCtrl+O","Åbn billede...\tCtrl+O")),(EDIT,self.tr("Edit image\tCtrl+E","Redigér billede\tCtrl+E")),(SAVE_AS,self.tr("Save as...\tCtrl+S","Gem som...\tCtrl+S")),(RENAME,self.tr("Rename image\tF2","Omdøb billede\tF2")),(PREV,self.tr("Previous image\t←","Forrige billede\t←")),(NEXT,self.tr("Next image\t→","Næste billede\t→")),(FIT,self.tr("Fit to window\t0","Tilpas til vindue\t0")),(24,self.tr("Actual size\t1","Original størrelse\t1")),(ROT,self.tr("Rotate\tR","Rotér\tR")),(FULL,self.tr("Full screen\tF11","Fuld skærm\tF11")),(DEL,self.tr("Move to Recycle Bin\tDel","Flyt til papirkurv\tDel"))]{AppendMenuW(m,if self.image.is_none()&&!matches!(id,OPEN|FULL){1}else{0},id as usize,wide(s).as_ptr());}let id=TrackPopupMenu(m,0x100|2,x,y,0,self.hwnd,null());DestroyMenu(m);if id!=0{self.action(id as i32);}}
}
fn supported(p:&Path)->bool{matches!(p.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase().as_str(),"jpg"|"jpeg"|"jfif"|"png"|"webp"|"bmp"|"gif"|"tif"|"tiff"|"ico"|"heic"|"heif"|"avif"|"jxr"|"wdp"|"dds")}
fn format_bytes(n:u64,da:bool)->String{let s=if n<1024{format!("{} B",n)}else if n<1048576{format!("{:.1} KB",n as f64/1024.)}else{format!("{:.1} MB",n as f64/1048576.)};if da{s.replace('.',",")}else{s}}
const MENU_IDS:[i32;7]=[SAVE_AS,DESKTOP,LOCK,EN,DA,DARK,LIGHT_MODE];
fn valid_stem(s:&str)->bool{if s.is_empty()||s.ends_with(' ')||s.ends_with('.')||s.chars().any(|c|c.is_control()||"<>:\"/\\|?*".contains(c)){return false}let base=s.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();!matches!(base.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"CONIN$"|"CONOUT$")&&!((base.starts_with("COM")||base.starts_with("LPT"))&&matches!(base.get(3..),Some("1"|"2"|"3"|"4"|"5"|"6"|"7"|"8"|"9"|"¹"|"²"|"³")))}
fn menu_highlight(hover:i32,keyboard:i32)->i32{
    if hover!=0{if MENU_IDS.contains(&hover){hover}else{0}}
    else if MENU_IDS.contains(&keyboard){keyboard}else{0}
}
fn hover_damage(old:i32,new:i32)->[i32;2]{if old==new{[0;2]}else{[old,new]}}
fn menu_step(current:i32,down:bool,enabled:impl Fn(i32)->bool)->i32{
    let n=MENU_IDS.len();
    let i=MENU_IDS.iter().position(|&id|id==current).unwrap_or(if down{n-1}else{0});
    for step in 1..=n{
        let j=if down{(i+step)%n}else{(i+n-step)%n};
        if enabled(MENU_IDS[j]){return MENU_IDS[j];}
    }
    0
}
// Only the visible filename and a small padding are clickable; the remaining
// title bar is HTCAPTION (native move/maximize). Long names are ellipsized.
fn title_bounds(r:Rect,text_width:i32)->Rect{
    let available=(r.w()-456).max(0);
    let width=if text_width<=0{0}else{text_width.saturating_add(16).min(available)};
    Rect::new((r.w()-width)/2,10,width,28)
}
// Image placement depends only on the current viewport and scaled image size.
fn centered_image(a:Rect,w:i32,h:i32)->Rect{
    Rect::new(a.left+(a.w()-w).div_euclid(2),a.top+(a.h()-h).div_euclid(2),w,h)
}
fn point(l:isize)->Point{Point{x:l as i16 as i32,y:(l>>16) as i16 as i32}}
// Win32 may dispatch messages synchronously inside DefWindowProc/ShowWindow.
// Never hold the App RefCell borrow while running the default window procedure.
unsafe fn flush_deferred_paint(){
    if APP.with(|a|a.try_borrow().is_ok()){
        let h=DEFERRED_PAINT.with(|p|p.replace(null_mut()));
        if !h.is_null(){InvalidateRect(h,null(),0);}
    }
}
unsafe extern "system" fn wnd(h:H,m:u32,w:usize,l:isize)->isize{
    let result=wnd_inner(h,m,w,l);
    let result=if result==DEFAULT_PROC{DefWindowProcW(h,m,w,l)}else{result};
    flush_deferred_paint();
    result
}
fn resize_repaint(m:u32,w:usize)->bool{(m==0x0005&&w!=1)||m==0x0232}
unsafe fn wnd_inner(h:H,m:u32,w:usize,l:isize)->isize{
 // A custom frame cannot preserve the old client pixels: every control is
 // positioned relative to the CURRENT client size. WVR_REDRAW discards old layout on resize.
 if m==0x83{if w!=0&&!FULLSCREEN.with(|x|x.get())&&IsZoomed(h)!=0{let mut mon:Monitor=zeroed();mon.size=size_of::<Monitor>() as u32;if GetMonitorInfoW(MonitorFromWindow(h,2),&mut mon)!=0{*(l as *mut Rect)=mon.work;}}return if w!=0{WVR_REDRAW}else{0}}
 // These messages can arrive while a button handler holds the App borrow.
 // Invalidation must happen regardless, including when restoring from maximized.
 if resize_repaint(m,w){InvalidateRect(h,null(),0);}
 // Default processing of WINDOWPOSCHANGED emits WM_SIZE/WM_MOVE. Native move,
 // resize and snap loops also run inside default processing, outside the borrow.
 if matches!(m,0x0046|0x0047|0x00a1|0x00a2|0x00a3|0x0112|0x0231){return DEFAULT_PROC}
 if m==0x24{let p=&mut *(l as *mut MinMax);p.min_track=Point{x:620,y:420};return 0}
 if m==2{DEFERRED_PAINT.with(|p|p.set(null_mut()));PostQuitMessage(0);return 0}if m==0x14{return 1}
 APP.with(|a|{let mut a=match a.try_borrow_mut(){Ok(a)=>a,Err(_)=>{
     // Validate a nested paint to avoid a spin in a native modal loop, then
     // request a fresh full paint once the outer handler releases its borrow.
     if m==0x000f{DEFERRED_PAINT.with(|p|p.set(h));let mut ps:Paint=zeroed();BeginPaint(h,&mut ps);EndPaint(h,&ps);return 0;}
     return DEFAULT_PROC;
 }};let s=match a.as_mut(){Some(s)=>s,None=>return DEFAULT_PROC};s.hwnd=h;let p=point(l);match m{
 0x84=>{if s.popup.is_some()||s.full||s.more{return 1}let mut p=p;ScreenToClient(h,&mut p);let r=s.client();if IsZoomed(h)==0{let (left,right,up,down)=(p.x<6,p.x>=r.right-6,p.y<6,p.y>=r.bottom-6);if up{return if left{13}else if right{14}else{12}}if down{return if left{16}else if right{17}else{15}}if left{return 10}if right{return 11}}if s.hit(r,p.x,p.y)!=0{return 1}if p.y<TOP{return 2}1},
 0xf=>{s.paint();0},0x5|0x0232=>{s.hide_tip();s.hover=0;s.menu_focus=0;if let Some(e)=&mut s.editor{e.end_drag();}if !s.edit.is_null(){s.finish_rename(false);}0},0x113=>{if w==1{s.show_tip();}0},0x1c=>{if w==0{s.hide_tip();}DEFAULT_PROC},0x8052=>{if s.edit as usize==w&&!s.edit.is_null()&&GetFocus()!=s.edit{s.finish_rename(false);}0},0x111=>{if (w>>16)==0x200&&!s.edit.is_null(){PostMessageW(h,0x8052,s.edit as usize,0);}0},0x133=>{if l as H==s.edit{SetTextColor(w as H,text_color());SetBkColor(w as H,panel());SetDCBrushColor(w as H,panel());GetStockObject(18) as isize}else{DEFAULT_PROC}},0x10=>{DestroyWindow(h);0},0x233=>{let drop=w as H;let n=DragQueryFileW(drop,0,null_mut(),0);if n>0&&s.popup.is_none()&&!s.more&&s.editor.is_none(){let mut b=vec![0u16;n as usize+1];let got=DragQueryFileW(drop,0,b.as_mut_ptr(),n+1);if got>0{s.load(&PathBuf::from(OsString::from_wide(&b[..got as usize])));}}DragFinish(drop);0},
 0x20a=>{s.hide_tip();if s.popup.is_none()&&!s.more&&s.editor.is_none(){s.zoom_by(if (w>>16) as i16>0{1}else{-1});}0},
 0x201=>{s.hide_tip();if !s.edit.is_null(){s.finish_rename(false);}let r=s.client();let id=s.hit(r,p.x,p.y);if s.editor.is_some()&&s.popup.is_none(){if id!=0{s.set_hover(id);s.set_pressed(id);SetCapture(h);let result=if let (Some(e),Some(im))=(&mut s.editor,&s.image){e.down(im,r,id,p)}else{Ok(())};if result.is_err(){s.editor_failure();}else if s.editor.as_ref().map_or(false,|e|e.dragging()){s.redraw();}}return 0}if id!=0{s.set_hover(id);s.set_pressed(id);SetCapture(h);if id==SLIDE{s.slide=true;s.slider(p.x);}}else if s.more{if s.menu_rect(r).has(p.x,p.y){s.set_hover(0);}else{s.more=false;s.hover=0;s.menu_focus=0;s.redraw();}}else if s.popup.is_none(){if s.image.is_none(){let a=s.area(r);if Rect::new(r.w()/2-85,a.top+a.h()/2+44,170,38).has(p.x,p.y){s.open();}}}0},
 0x200=>{if s.popup.is_none()&&s.editor.as_ref().map_or(false,|e|e.dragging()){let r=s.client();let result=if let (Some(e),Some(im))=(&mut s.editor,&s.image){e.motion(im,r,p)}else{Ok(())};if result.is_err(){s.editor_failure();}else{s.redraw();}return 0}if s.slide{s.slider(p.x);}else{let id=s.hit(s.client(),p.x,p.y);s.set_hover(id);if !s.tracking_mouse{let mut t=Track{size:size_of::<Track>() as u32,flags:2,hwnd:h,hover:0};s.tracking_mouse=TrackMouseEvent(&mut t)!=0;}}0},
 0x202=>{if let Some(e)=&mut s.editor{if e.dragging(){e.end_drag();s.set_pressed(0);ReleaseCapture();s.set_hover(s.hit(s.client(),p.x,p.y));s.redraw();return 0}}let id=s.pressed;let invoke=id!=0&&id!=SLIDE&&id==s.hit(s.client(),p.x,p.y);let captured=id!=0||s.slide;s.set_pressed(0);s.slide=false;if captured{ReleaseCapture();}let hover=s.hit(s.client(),p.x,p.y);s.set_hover(hover);if invoke{s.action(id);}0},0x215=>{if let Some(e)=&mut s.editor{e.end_drag();}s.set_pressed(0);s.slide=false;0},0x2a3=>{s.tracking_mouse=false;s.hide_tip();s.set_hover(0);0},
 0x203=>{0},
 0x7b=>{let mut p=p;if p.x==-1&&p.y==-1{p=Point{x:20,y:TOP};ClientToScreen(h,&mut p);}s.menu(p.x,p.y);0},
 0x8051=>{s.busy=false;let lock=l!=0;if w!=0{s.more=false;s.popup=Some(Popup::Info(s.tr(if lock{"Lock screen updated."}else{"Desktop background updated."},if lock{"Låseskærmen er opdateret."}else{"Skrivebordsbaggrunden er opdateret."}).into()));s.focus=CANCEL;s.redraw();}else{s.error(s.tr("Windows could not set the image. Personalization may be restricted by your Windows settings or administrator.","Windows kunne ikke indstille billedet. Personlige indstillinger kan være begrænset af Windows eller din administrator."));}0},
 0x100=>{s.hide_tip();if s.more{match w{0x1b=>{s.more=false;s.hover=0;s.menu_focus=0;s.redraw();},0x26|0x28=>{let id=menu_step(menu_highlight(s.hover,s.menu_focus),w==0x28,|id|s.menu_enabled(id));if id!=0{s.set_menu_focus(id);}},0xd|0x20=>{let id=menu_highlight(s.hover,s.menu_focus);if id!=0&&s.menu_enabled(id){s.action(id)}},_=>{}}return 0}if s.popup.is_some(){if (l as usize & (1<<30))!=0{return 0}match w{0x1b=>s.action(CANCEL),0xd|0x20=>s.action(s.focus),9|0x25|0x27=>{if matches!(s.popup,Some(Popup::Delete(_))){let old=s.focus;s.focus=if s.focus==CANCEL{CONFIRM}else{CANCEL};s.invalidate_control(old);s.invalidate_control(s.focus);}},_=>{}}return 0}if s.editor.is_some(){if (l as usize & (1<<30))==0{match w{0x1b=>s.editor_action(editor::BACK),0x53 if GetKeyState(0x11)<0=>s.editor_action(editor::SAVE),_=>{}}}return 0}if (l as usize & (1<<30))!=0&&matches!(w,0x2e|0x52|0x7a|0xd|0x4d){return 0}let id=match w{0x45 if GetKeyState(0x11)<0&&!s.full=>EDIT,0x71 if !s.full=>RENAME,0x53 if GetKeyState(0x11)<0=>SAVE_AS,0x4f if GetKeyState(0x11)<0=>OPEN,0x4d if GetKeyState(0x11)<0&&!s.full=>MORE,0x25=>PREV,0x27=>NEXT,0x6d|0xbd=>OUT,0x6b|0xbb=>IN,0x30|0x60=>FIT,0x31|0x61=>24,0x52=>ROT,0x2e=>DEL,0x7a|0xd=>FULL,0x1b if s.full=>FULL,_=>0};if id!=0{s.action(id);if id==MORE&&s.more{let first=menu_step(0,true,|id|s.menu_enabled(id));if first!=0{s.set_menu_focus(first);}}}0},_=>DEFAULT_PROC}})
}
fn main(){unsafe{SetProcessDPIAware();let com=CoInitializeEx(null_mut(),2);APP.with(|a|*a.borrow_mut()=Some(App::new()));let instance=GetModuleHandleW(null());let name=wide("PhotoViewerLiteRust");let wc=WndClass{style:CLASS_STYLE,proc:wnd,cls_extra:0,wnd_extra:0,instance,icon:{let i=app_icon(32);if i.is_null(){LoadIconW(null_mut(),32512usize as W)}else{i}},cursor:LoadCursorW(null_mut(),32512usize as W),bg:null_mut(),menu:null(),name:name.as_ptr()};if RegisterClassW(&wc)!=0{let h=CreateWindowExW(0,name.as_ptr(),wide("Photo Viewer Lite").as_ptr(),STYLE,0x80000000u32 as i32,0x80000000u32 as i32,960,640,null_mut(),null_mut(),instance,null_mut());if !h.is_null(){let small=app_icon(16);let big=app_icon(32);if !small.is_null(){SendMessageW(h,0x80,0,small as isize);}if !big.is_null(){SendMessageW(h,0x80,1,big as isize);}DragAcceptFiles(h,1);ShowWindow(h,5);UpdateWindow(h);APP.with(|a|{if let Some(s)=a.borrow_mut().as_mut(){s.hwnd=h;if s.factory.0.is_null(){s.error(s.tr("Windows Imaging Component could not be initialized.","Windows Imaging Component kunne ikke initialiseres."));}else if let Some(p)=std::env::args_os().nth(1){s.load(&PathBuf::from(p));}}});flush_deferred_paint();let mut m:Msg=zeroed();while GetMessageW(&mut m,null_mut(),0,0)>0{let handled=APP.with(|a|{let mut a=a.borrow_mut();if let Some(s)=a.as_mut(){if !s.edit.is_null()&&m.hwnd==s.edit&&m.message==0x100&&matches!(m.w,0xd|0x1b){s.finish_rename(m.w==0xd);return true}}false});if !handled{TranslateMessage(&m);DispatchMessageW(&m);}flush_deferred_paint();}}}APP.with(|a|{a.borrow_mut().take();});if com>=0{CoUninitialize();}}}
#[cfg(test)]mod tests{use super::*;#[test]fn file_sizes(){assert_eq!(format_bytes(512,true),"512 B");assert_eq!(format_bytes(1024,true),"1,0 KB");}#[test]fn extensions(){assert!(supported(Path::new("test.WEBP")));assert!(!supported(Path::new("test.exe")));}}

#[cfg(test)] mod repaint_tests {
 use super::*;
 #[test] fn hover_same_control_no_damage(){assert_eq!(hover_damage(DEL,DEL),[0,0]);}
 #[test] fn hover_between_buttons(){assert_eq!(hover_damage(DEL,MORE),[DEL,MORE]);}
 #[test] fn blank_menu_space_no_highlight(){assert_eq!(menu_highlight(0,0),0);assert_eq!(menu_highlight(MORE,0),0);assert_eq!(hover_damage(DESKTOP,0),[DESKTOP,0]);}
 #[test] fn mouse_and_keyboard_highlights(){assert_eq!(menu_highlight(0,EN),EN);assert_eq!(menu_highlight(DA,0),DA);assert_eq!(menu_highlight(DA,EN),DA);assert_eq!(menu_highlight(MORE,EN),0);}
 #[test] fn menu_navigation(){assert_eq!(menu_step(0,true,|_|true),SAVE_AS);assert_eq!(menu_step(0,false,|_|true),LIGHT_MODE);assert_eq!(menu_step(0,true,|id|id!=SAVE_AS&&id!=DESKTOP&&id!=LOCK),EN);assert_eq!(menu_step(LIGHT_MODE,true,|_|true),SAVE_AS);assert_eq!(menu_step(DESKTOP,false,|_|true),SAVE_AS);assert_eq!(menu_step(EN,true,|_|false),0);}
 #[test] fn dirty_geometry(){let r=Rect::new(0,0,640,480);let d=r.intersection(Rect::new(620,460,60,60));assert_eq!((d.left,d.top,d.w(),d.h()),(620,460,20,20));assert!(r.covers(d));assert!(!d.covers(r));assert!(!r.covers(Rect::default()));}
}

#[cfg(test)] mod rename_tests {use super::*;#[test]fn stems(){for v in ["","CON","com1","a/b","a.","a ","LPT²","a:b"]{assert!(!valid_stem(v),"{}",v);}assert!(valid_stem("Sommer 2026"));assert!(valid_stem("billede.2"));}}

#[cfg(test)] mod title_hit_tests {
 use super::*;
 #[test] fn short_name_leaves_drag_space(){let r=Rect::new(0,0,1600,900);let a=title_bounds(r,180);assert_eq!(a.w(),196);assert!(a.has(800,24));assert!(!a.has(200,24));assert!(!a.has(1400,24));assert!(!a.has(800,5));}
 #[test] fn long_name_stays_between_controls(){let a=title_bounds(Rect::new(0,0,620,420),3000);assert_eq!(a.left,228);assert_eq!(a.right,392);}
 #[test] fn no_filename_no_hit(){let a=title_bounds(Rect::new(0,0,960,640),0);assert_eq!(a.w(),0);assert!(!a.has(480,24));}
}

#[cfg(test)] mod resize_tests {
 use super::*;
 #[test] fn resize_invalidates_whole_client_except_minimized(){
     for size in [0,2,3,4]{assert!(resize_repaint(0x0005,size));}
     assert!(!resize_repaint(0x0005,1));
     assert!(resize_repaint(0x0232,0));
     assert!(!resize_repaint(0x0200,0)); // hover retains dirty-region painting
     assert!(!resize_repaint(0x0003,0)); // simple move does not require full redraw
 }
 #[test] fn native_move_messages_do_not_need_app_borrow(){
     APP.with(|a|{let _held=a.borrow_mut();
         for m in [0x0046,0x0047,0x00a1,0x00a2,0x00a3,0x0112,0x0231]{
             // wnd_inner returns the default-proc request without any native calls.
             assert_eq!(unsafe{wnd_inner(null_mut(),m,0,0)},DEFAULT_PROC);
         }
     });
 }
}

#[cfg(test)] mod centered_image_tests {
 use super::*;
 #[test] fn fit_image_is_centered(){
     let a=Rect::new(0,48,1920,988);
     let b=centered_image(a,600,800);
     assert_eq!((b.left,b.top,b.w(),b.h()),(660,142,600,800));
 }
 #[test] fn oversized_image_is_centered_and_cropped_symmetrically(){
     let a=Rect::new(0,48,960,548);
     let b=centered_image(a,1728,2304);
     assert_eq!((b.left,b.top,b.w(),b.h()),(-384,-830,1728,2304));
     assert_eq!(b.intersection(a).w(),a.w());
     assert_eq!(b.intersection(a).h(),a.h());
 }
 #[test] fn current_viewport_controls_center_at_any_zoom(){
     for a in [Rect::new(0,48,960,548),Rect::new(0,48,1920,988),Rect::new(0,0,1920,1080),Rect::new(17,29,701,503)]{
         for (w,h) in [(1,1),(600,800),(800,600),(1728,2304),(6912,9216)]{
             let b=centered_image(a,w,h);
             assert!((b.left+b.right-a.left-a.right).abs()<=1);
             assert!((b.top+b.bottom-a.top-a.bottom).abs()<=1);
         }
     }
 }
}
