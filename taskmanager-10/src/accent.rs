//! Dependency-free HSV picker, COLORREF utilities and icon recoloring.
pub const DEFAULT:u32=83|(177<<8)|(235<<16);
pub fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|(g as u32)<<8|(b as u32)<<16}
pub fn channels(c:u32)->[u8;3]{[c as u8,(c>>8)as u8,(c>>16)as u8]}
pub fn mix(a:u32,b:u32,t:f64)->u32{let a=channels(a);let b=channels(b);let t=t.clamp(0.0,1.0);let f=|i:usize|(a[i]as f64*(1.0-t)+b[i]as f64*t).round()as u8;rgb(f(0),f(1),f(2))}
pub fn hex(c:u32)->String{let [r,g,b]=channels(c);format!("#{r:02X}{g:02X}{b:02X}")}
pub fn parse_hex(s:&str)->Option<u32>{let s=s.strip_prefix('#').unwrap_or(s);if s.len()!=6||!s.bytes().all(|b|b.is_ascii_hexdigit()){return None}let v=u32::from_str_radix(s,16).ok()?;Some(rgb((v>>16)as u8,(v>>8)as u8,v as u8))}
#[derive(Clone,Copy,Debug)]pub struct Hsv{pub h:f64,pub s:f64,pub v:f64}
impl Hsv{
 pub fn color(self)->u32{let h=self.h.rem_euclid(360.0)/60.0;let v=self.v.clamp(0.0,1.0);let c=v*self.s.clamp(0.0,1.0);let x=c*(1.0-(h.rem_euclid(2.0)-1.0).abs());let m=v-c;let (r,g,b)=match h as u32{0=>(c,x,0.0),1=>(x,c,0.0),2=>(0.0,c,x),3=>(0.0,x,c),4=>(x,0.0,c),_=>(c,0.0,x)};let q=|a:f64|((a+m)*255.0).round()as u8;rgb(q(r),q(g),q(b))}
 pub fn from_color(c:u32)->Self{let [r,g,b]=channels(c).map(|x|x as f64/255.0);let max=r.max(g).max(b);let min=r.min(g).min(b);let d=max-min;let h=if d==0.0{0.0}else if max==r{60.0*((g-b)/d).rem_euclid(6.0)}else if max==g{60.0*((b-r)/d+2.0)}else{60.0*((r-g)/d+4.0)};Self{h,s:if max==0.0{0.0}else{d/max},v:max}}
 pub fn wheel(&mut self,dx:f64,dy:f64,radius:f64){let distance=dx.hypot(dy);if distance>0.001{self.h=(-dy).atan2(dx).to_degrees().rem_euclid(360.0);}self.s=(distance/radius.max(1.0)).min(1.0);}
}
// Keep the chosen color exact in the picker. For strokes on similar backgrounds,
// blend towards the foreground only as needed for legibility.
pub fn visible(c:u32,bg:u32,fg:u32)->u32{let lum=|c|{let [r,g,b]=channels(c).map(|v|{let x=v as f64/255.0;if x<=0.04045{x/12.92}else{((x+0.055)/1.055).powf(2.4)}});0.2126*r+0.7152*g+0.0722*b};let b=lum(bg);let contrast=|c|{let l=lum(c);(l.max(b)+0.05)/(l.min(b)+0.05)};if contrast(c)>=3.0{return c}for i in 1..=10{let x=mix(c,fg,i as f64/10.0);if contrast(x)>=3.0{return x}}fg}
// DIB pixels are BGRA; preserve alpha and the original AND mask.
pub fn recolor_icon(bits:&mut [u8;4264],accent:u32){let dark=mix(rgb(18,18,18),accent,0.23);let highlight=visible(accent,dark,rgb(255,255,255));for p in bits[40..4136].chunks_exact_mut(4){if p[3]==0{continue}let c=if p[0]==65&&p[1]==44&&p[2]==26{dark}else if p[0]==255{mix(highlight,rgb(255,255,255),0.18)}else{highlight};let [r,g,b]=channels(c);p[0]=b;p[1]=g;p[2]=r;}}
#[cfg(test)]mod tests{use super::*;#[test]fn rgb_roundtrip(){for r in (0..=255u8).step_by(17){for g in (0..=255u8).step_by(17){for b in (0..=255u8).step_by(17){let c=rgb(r,g,b);assert_eq!(Hsv::from_color(c).color(),c);assert_eq!(parse_hex(&hex(c)),Some(c));}}}}#[test]fn wheel_and_value(){let mut c=Hsv{h:0.0,s:0.0,v:1.0};c.wheel(70.0,0.0,70.0);assert_eq!(c.color(),rgb(255,0,0));c.wheel(0.0,0.0,70.0);assert_eq!(c.color(),rgb(255,255,255));c.v=0.0;assert_eq!(c.color(),0);assert_eq!(parse_hex("#gg0000"),None);}#[test]fn icon_alpha(){let original=*include_bytes!("../assets/taskmanager-icon.bin");let mut changed=original;recolor_icon(&mut changed,rgb(255,0,0));assert_ne!(original,changed);assert_eq!(&original[..40],&changed[..40]);assert_eq!(&original[4136..],&changed[4136..]);for i in (43..4136).step_by(4){assert_eq!(original[i],changed[i]);}}}

// Use the selected accent in both themes, with a lighter blend for readable text.
pub fn resource_heat(bg:u32,accent:u32,light:bool,value:f64)->u32{
 let v=value.clamp(0.0,1.0);
 mix(bg,accent,if light{0.12+0.48*v}else{0.09+0.20*v})
}
#[cfg(test)]mod heat_tests{use super::*;
 #[test]fn follows_accent_in_both_themes(){for light in [true,false]{let bg=if light{rgb(255,255,255)}else{rgb(24,24,24)};for v in [0.0,0.5,1.0]{let [r,_,b]=channels(resource_heat(bg,DEFAULT,light,v));assert!(b>r);let [r,_,b]=channels(resource_heat(bg,rgb(235,50,20),light,v));assert!(r>b);}}}
 #[test]fn intensity_and_bounds(){for light in [true,false]{let bg=if light{rgb(255,255,255)}else{rgb(24,24,24)};let low=resource_heat(bg,DEFAULT,light,0.0);let high=resource_heat(bg,DEFAULT,light,1.0);assert_ne!(low,high);assert_eq!(low,resource_heat(bg,DEFAULT,light,-1.0));assert_eq!(high,resource_heat(bg,DEFAULT,light,2.0));}}
}
