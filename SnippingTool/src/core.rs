#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Mode { Rectangle, Window, Fullscreen, Freeform }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Tool { Pen, Highlighter, Eraser, Rectangle, Ellipse, Line, Arrow, Crop }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct P { pub x:i32, pub y:i32 }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Area { pub x:i32,pub y:i32,pub w:i32,pub h:i32 }
impl Area {
 pub fn between(a:P,b:P)->Self {Self{x:a.x.min(b.x),y:a.y.min(b.y),w:(a.x-b.x).abs(),h:(a.y-b.y).abs()}}
 pub fn contains(self,p:P)->bool{p.x>=self.x&&p.y>=self.y&&p.x<self.x+self.w&&p.y<self.y+self.h}
 pub fn intersect(self,b:Self)->Self{let x=self.x.max(b.x);let y=self.y.max(b.y);Self{x,y,w:(self.x.saturating_add(self.w).min(b.x.saturating_add(b.w))-x).max(0),h:(self.y.saturating_add(self.h).min(b.y.saturating_add(b.h))-y).max(0)}}
 pub fn fit(self,w:i32,h:i32)->Self{if w<=0||h<=0||self.w<=0||self.h<=0{return Self::default()}let s=(self.w as f64/w as f64).min(self.h as f64/h as f64).min(1.0);let w=(w as f64*s).round() as i32;let h=(h as f64*s).round() as i32;Self{x:self.x+(self.w-w)/2,y:self.y+(self.h-h)/2,w,h}}
 pub fn image_point(self,p:P,view:Self)->P{P{x:view.x+((p.x-self.x).clamp(0,self.w.max(1)) as i64*view.w as i64/self.w.max(1) as i64) as i32,y:view.y+((p.y-self.y).clamp(0,self.h.max(1)) as i64*view.h as i64/self.h.max(1) as i64) as i32}}
}
pub fn polygon_bounds(p:&[P])->Area{if p.is_empty(){return Area::default()}let (mut l,mut t,mut r,mut b)=(p[0].x,p[0].y,p[0].x,p[0].y);for q in p{l=l.min(q.x);t=t.min(q.y);r=r.max(q.x);b=b.max(q.y)}Area{x:l,y:t,w:r-l+1,h:b-t+1}}
pub fn scan_spans(points:&[P],y:i32)->Vec<(i32,i32)>{let mut xs=Vec::new();let yy=y as f64+0.5;for i in 0..points.len(){let a=points[i];let b=points[(i+1)%points.len()];if (a.y as f64<=yy&&b.y as f64>yy)||(b.y as f64<=yy&&a.y as f64>yy){xs.push(a.x as f64+(yy-a.y as f64)*(b.x-a.x) as f64/(b.y-a.y) as f64)}}xs.sort_by(|a,b|a.total_cmp(b));xs.chunks_exact(2).map(|p|((p[0]-0.5).ceil() as i32,(p[1]-0.5).ceil() as i32)).collect()}
#[derive(Clone,Debug)] pub struct Stroke {pub tool:Tool,pub points:Vec<P>,pub color:u32,pub width:f32}
#[derive(Clone,Debug)] pub enum Edit { Stroke(Stroke), Hide(usize), Crop(Area) }
#[derive(Default)] pub struct History {pub edits:Vec<Edit>,pub cursor:usize}
impl History {pub fn push(&mut self,e:Edit){self.edits.truncate(self.cursor);self.edits.push(e);self.cursor=self.edits.len()}pub fn undo(&mut self){self.cursor=self.cursor.saturating_sub(1)}pub fn redo(&mut self){self.cursor=(self.cursor+1).min(self.edits.len())}pub fn view(&self,base:Area)->Area{self.edits[..self.cursor].iter().fold(base,|v,e|if let Edit::Crop(r)=e{v.intersect(*r)}else{v})}pub fn strokes(&self)->impl Iterator<Item=(usize,&Stroke)> {self.edits[..self.cursor].iter().enumerate().filter_map(move |(i,e)|if let Edit::Stroke(s)=e{if !self.edits[..self.cursor].iter().any(|e|matches!(e,Edit::Hide(n) if *n==i)){Some((i,s))}else{None}}else{None})}}
pub fn distance_to_segment(p:P,a:P,b:P)->f64{let (dx,dy)=((b.x-a.x) as f64,(b.y-a.y) as f64);let (px,py)=((p.x-a.x) as f64,(p.y-a.y) as f64);let t=if dx*dx+dy*dy==0.0{0.0}else{((px*dx+py*dy)/(dx*dx+dy*dy)).clamp(0.0,1.0)};(px-t*dx).hypot(py-t*dy)}
pub fn hit(s:&Stroke,p:P)->bool{let r=(s.width as f64/2.0+9.0).max(10.0);let Some(a)=s.points.first().copied() else{return false};let b=*s.points.last().unwrap();match s.tool{Tool::Rectangle=>{let q=Area::between(a,b);let a=P{x:q.x,y:q.y};let b=P{x:q.x+q.w,y:q.y};let c=P{x:b.x,y:q.y+q.h};let d=P{x:q.x,y:c.y};[(a,b),(b,c),(c,d),(d,a)].iter().any(|(a,b)|distance_to_segment(p,*a,*b)<r)},Tool::Ellipse=>{let q=Area::between(a,b);let rx=q.w as f64/2.0;let ry=q.h as f64/2.0;if rx<1.0||ry<1.0{return distance_to_segment(p,a,b)<r}let d=((p.x as f64-q.x as f64-rx)/rx).hypot((p.y as f64-q.y as f64-ry)/ry);(d-1.0).abs()*rx.min(ry)<r},_=>s.points.windows(2).any(|q|distance_to_segment(p,q[0],q[1])<r)||distance_to_segment(p,a,a)<r}}
#[cfg(test)] mod tests{use super::*;#[test]fn centered(){assert_eq!(Area{x:0,y:0,w:1000,h:700}.fit(530,580),Area{x:235,y:60,w:530,h:580});}#[test]fn reverse(){assert_eq!(Area::between(P{x:30,y:20},P{x:10,y:2}),Area{x:10,y:2,w:20,h:18})}#[test]fn history(){let mut h=History::default();let a=Area{x:0,y:0,w:100,h:100};let b=Area{x:10,y:10,w:30,h:40};h.push(Edit::Crop(b));assert_eq!(h.view(a),b);h.undo();assert_eq!(h.view(a),a);h.redo();assert_eq!(h.view(a),b);h.undo();h.push(Edit::Crop(a));assert_eq!(h.edits.len(),1)}#[test]fn polygon(){let p=[P{x:0,y:0},P{x:10,y:0},P{x:10,y:10},P{x:0,y:10}];assert_eq!(scan_spans(&p,5),vec![(0,10)]);assert!(scan_spans(&p,10).is_empty());}#[test]fn hit_line(){assert!(distance_to_segment(P{x:4,y:3},P{x:0,y:0},P{x:10,y:0})==3.0)} }
