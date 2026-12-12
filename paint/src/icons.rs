// Native GDI line icons. Each icon is keyed to the same Action as its hit target.
// A 24x24 logical grid is centered in the button; no symbol fonts or emoji.
#[derive(Clone,Copy)]
struct IconPen { dc:H, x:i32,y:i32,side:i32,c:Pixel }
impl IconPen {
    fn p(&self,x:i32,y:i32)->Pt { Pt::new(self.x+x*self.side/24,self.y+y*self.side/24) }
    unsafe fn path(&self,pts:&[(i32,i32)]) { for p in pts.windows(2) {line(self.dc,self.p(p[0].0,p[0].1),self.p(p[1].0,p[1].1),self.c,1,0);} }
    unsafe fn rect(&self,x:i32,y:i32,w:i32,h:i32) {let a=self.p(x,y);let b=self.p(x+w,y+h);frame(self.dc,R::new(a.x,a.y,b.x-a.x,b.y-a.y),self.c,0);}
    unsafe fn oval(&self,x:i32,y:i32,w:i32,h:i32) {let a=self.p(x,y);let b=self.p(x+w,y+h);let pen=CreatePen(0,1,color(self.c));let op=SelectObject(self.dc,pen);let ob=SelectObject(self.dc,GetStockObject(5));Ellipse(self.dc,a.x,a.y,b.x,b.y);SelectObject(self.dc,ob);SelectObject(self.dc,op);DeleteObject(pen);}
    unsafe fn dot(&self,x:i32,y:i32,r:i32) {let a=self.p(x-r,y-r);let b=self.p(x+r,y+r);circle(self.dc,R::new(a.x,a.y,(b.x-a.x).max(2),(b.y-a.y).max(2)),self.c,self.c);}
    unsafe fn dash(&self,x:i32,y:i32,w:i32,h:i32) {let a=self.p(x,y);let b=self.p(x+w,y+h);frame(self.dc,R::new(a.x,a.y,b.x-a.x,b.y-a.y),self.c,2);}
    unsafe fn zoom(&self,plus:bool) {self.oval(3,3,13,13);self.path(&[(14,14),(21,21)]);self.path(&[(6,9),(13,9)]);if plus{self.path(&[(9,6),(9,13)]);}}
}
unsafe fn draw_icon(dc:H,r:R,a:Action,variant:&str,c:Pixel,accent:Pixel) {
    let side=(if matches!(a,Action::BrushMenu|Action::Layers|Action::Tool(Tool::Select)|Action::CustomColor){25i32}else{19i32}).min(r.w()-4).min(r.h()-4).max(8);
    let i=IconPen{dc,x:r.left+(r.w()-side)/2,y:r.top+(r.h()-side)/2-if a==Action::BrushMenu{5}else{0},side,c};
    match a {
        Action::Save=>{i.path(&[(3,3),(18,3),(21,6),(21,21),(3,21),(3,3)]);i.rect(6,3,12,7);i.rect(6,13,12,8);i.path(&[(15,4),(15,8)]);},
        Action::Undo=>{i.path(&[(9,5),(3,11),(9,17)]);i.path(&[(3,11),(15,11),(19,13),(21,17),(21,20)]);},
        Action::Redo=>{i.path(&[(15,5),(21,11),(15,17)]);i.path(&[(21,11),(9,11),(5,13),(3,17),(3,20)]);},
        Action::Tool(Tool::Select)=>i.dash(3,3,18,18),
        Action::Tool(Tool::Pencil)=>{i.path(&[(3,21),(5,14),(16,3),(21,8),(10,19),(3,21)]);i.path(&[(5,14),(10,19)]);i.path(&[(13,6),(18,11)]);},
        Action::Tool(Tool::Fill)=>{i.path(&[(3,12),(11,4),(20,13),(12,21),(3,12)]);i.path(&[(8,7),(4,3),(3,4),(7,8)]);i.path(&[(4,12),(19,13)]);i.path(&[(21,14),(23,18),(22,20),(20,19),(21,14)]);},
        Action::Tool(Tool::Text)=>{i.path(&[(4,21),(12,3),(20,21)]);i.path(&[(7,14),(17,14)]);},
        Action::Tool(Tool::Eraser)=>{i.path(&[(3,13),(13,3),(21,11),(12,21),(8,21),(3,16),(3,13)]);i.path(&[(7,9),(16,18)]);i.path(&[(12,21),(22,21)]);},
        Action::Tool(Tool::Picker)=>{i.path(&[(3,21),(4,16),(13,7),(17,11),(8,20),(3,21)]);i.path(&[(11,5),(18,12)]);i.path(&[(14,6),(17,3),(20,3),(22,5),(22,8),(19,11)]);},
        Action::Tool(Tool::Magnify)=>i.zoom(true),
        Action::Tool(Tool::Pan)=>{i.path(&[(5,13),(5,8),(7,7),(9,9),(9,3),(11,2),(13,3),(13,8),(15,6),(17,7),(17,9),(19,8),(21,10),(21,16),(17,22),(10,22),(5,13)]);},
        Action::BrushMenu=>{i.path(&[(5,3),(19,3),(18,11),(15,14),(14,21),(10,21),(9,14),(6,11),(5,3)]);i.path(&[(6,8),(18,8)]);i.path(&[(9,12),(15,12)]);},
        Action::ImageMenu(0)=>{i.path(&[(6,2),(6,18),(22,18)]);i.path(&[(2,6),(18,6),(18,22)]);},
        Action::ImageMenu(1)=>{i.rect(3,11,11,10);i.path(&[(8,7),(12,3),(17,3),(21,7),(21,11)]);i.path(&[(17,8),(21,12),(24,8)]);},
        Action::ImageMenu(2)=>{i.rect(3,3,18,18);i.path(&[(6,17),(17,6),(12,6)]);i.path(&[(17,6),(17,11)]);i.path(&[(6,12),(6,17),(11,17)]);},
        Action::ImageMenu(3)=>{i.dash(3,3,18,18);i.rect(6,6,9,9);i.path(&[(15,15),(21,21),(16,21)]);i.path(&[(21,16),(21,21)]);},
        Action::ImageMenu(4)=>{i.rect(3,3,18,18);i.oval(6,6,4,4);i.path(&[(4,18),(10,12),(14,16),(17,12),(21,16)]);},
        Action::Outline=>{i.path(&[(4,7),(17,7),(17,20),(4,20),(4,7)]);i.path(&[(9,15),(18,3),(22,6),(13,18),(9,19),(9,15)]);},
        Action::FillStyle=>{i.rect(4,4,16,16);for n in [5,9,13,17]{i.path(&[(5,n),(n,5)]);i.path(&[(n,19),(19,n)]);}},
        Action::CustomColor=>{let colors=[0xffe74b4b,0xffffa52d,0xffe5d938,0xff4bc76b,0xff3bbfe8,0xff527be5,0xffa65ee0,0xffe659a2];for (n,col) in colors.iter().enumerate(){let t=n as f64*std::f64::consts::TAU/8.;let x=12+(7.*t.cos()).round()as i32;let y=12+(7.*t.sin()).round()as i32;let pen=IconPen{c:*col,..i};pen.dot(x,y,4);}i.oval(2,2,20,20);},
        Action::Layers=>{i.path(&[(12,3),(22,9),(12,15),(2,9),(12,3)]);i.path(&[(2,13),(12,19),(22,13)]);i.path(&[(2,17),(12,23),(22,17)]);},
        Action::Settings=>{for n in 0..8{let t=n as f64*std::f64::consts::TAU/8.;let f=|r:f64| (12+(r*t.cos()).round()as i32,12+(r*t.sin()).round()as i32);i.path(&[f(8.),f(11.)]);}i.oval(4,4,16,16);i.oval(9,9,6,6);},
        Action::AddLayer=>{i.path(&[(5,12),(19,12)]);i.path(&[(12,5),(12,19)]);},
        Action::LayerMenu=>{for x in [5,12,19]{i.dot(x,12,1);}},
        Action::Visibility(_)=>{i.path(&[(2,12),(6,7),(12,5),(18,7),(22,12),(18,17),(12,19),(6,17),(2,12)]);i.oval(9,9,6,6);if variant=="○"{i.path(&[(3,3),(21,21)]);}},
        Action::Fit=>{for (x,y,dx,dy) in [(3,3,1,1),(21,3,-1,1),(3,21,1,-1),(21,21,-1,-1)]{i.path(&[(x+dx*5,y),(x,y),(x,y+dy*5)]);}i.rect(8,8,8,8);},
        Action::ZoomIn=>i.zoom(true), Action::ZoomOut=>i.zoom(false),
        Action::Collapse=>{if variant=="⌃"{i.path(&[(5,15),(12,8),(19,15)]);}else{i.path(&[(5,9),(12,16),(19,9)]);}},
        Action::ApplyInput=>{let j=IconPen{c:accent,..i};j.path(&[(3,12),(9,18),(21,5)]);},
        Action::CancelInput=>{i.path(&[(5,5),(19,19)]);i.path(&[(5,19),(19,5)]);},
        _=>{ /* Actions rendered elsewhere: palette circles, shape outlines, text and layer rows. */ }
    }
}
unsafe fn draw_slider_icon(dc:H,r:R,size:bool,c:Pixel) {let side=16;let i=IconPen{dc,x:r.left+(r.w()-side)/2,y:r.top+(r.h()-side)/2,side,c};if size{for y in [6,12,18]{i.path(&[(3,y),(21,y)]);}}else{i.path(&[(12,2),(5,12),(4,16),(6,20),(12,22),(18,20),(20,16),(19,12),(12,2)]);i.path(&[(5,15),(19,15)]);}}
