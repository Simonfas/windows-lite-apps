use std::io::{self, Read};

pub const COLORS: [u32; 7] = [0xe6b800, 0x69b650, 0xe58bc4, 0xad7cda, 0x59bedb, 0x999999, 0x404040];
// The seven equal-width swatches and two full-width action rows share
// the same integer boundaries in painting and pointer hit testing.
pub fn note_menu_hit(width:i32,row:i32,x:i32,y:i32)->Option<usize>{
    if width<=0 || row<=0 || x<0 || x>=width || y<0 || y>=row*3{return None;}
    if y>=row*2{return Some(8);}
    if y>=row{return Some(7);}
    (0..7).find(|&i|x>=width*i as i32/7 && x<width*(i as i32+1)/7)
}
pub const MAX_FILE: usize = 128 * 1024 * 1024;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: u64, pub color: usize, pub open: bool, pub rect: [i32; 4],
    pub stamp: String, pub text: String, pub rtf: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    pub notes: Vec<Note>, pub next: u64, pub dark: bool, pub danish: bool,
    pub confirm: bool, pub list_rect: [i32; 4],
}
impl Default for Store {
    fn default() -> Self { Self { notes: vec![], next: 1, dark: true, danish: false, confirm: true, list_rect: [80, 80, 320, 630] } }
}
impl Store {
    pub fn add(&mut self, stamp: String, rect: [i32; 4]) -> u64 {
        let id = self.next; self.next = self.next.saturating_add(1);
        self.notes.insert(0, Note { id, color: 0, open: true, rect, stamp, text: String::new(), rtf: vec![] }); id
    }
    pub fn get(&self, id: u64) -> Option<&Note> { self.notes.iter().find(|n| n.id == id) }
    pub fn get_mut(&mut self, id: u64) -> Option<&mut Note> { self.notes.iter_mut().find(|n| n.id == id) }
    pub fn matching(&self, q: &str) -> Vec<u64> {
        let q = q.to_lowercase(); self.notes.iter().filter(|n| q.is_empty() || n.text.to_lowercase().contains(&q)).map(|n| n.id).collect()
    }
    pub fn touch(&mut self, id: u64) { if let Some(i) = self.notes.iter().position(|n| n.id == id) { if i > 0 { let n = self.notes.remove(i); self.notes.insert(0, n); } } }
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let mut b = b"SNL1".to_vec();
        b.extend([self.dark as u8, self.danish as u8, self.confirm as u8]);
        b.extend(self.next.to_le_bytes());
        for v in self.list_rect { b.extend(v.to_le_bytes()); }
        b.extend((self.notes.len() as u32).to_le_bytes());
        for n in &self.notes {
            b.extend(n.id.to_le_bytes()); b.extend([n.color as u8, n.open as u8]);
            for v in n.rect { b.extend(v.to_le_bytes()); }
            for s in [n.stamp.as_bytes(), n.text.as_bytes(), n.rtf.as_slice()] {
                if s.len() > MAX_FILE || b.len().saturating_add(s.len()+4) > MAX_FILE { return Err(invalid()); }
                b.extend((s.len() as u32).to_le_bytes()); b.extend(s);
            }
        } Ok(b)
    }
    pub fn decode(mut b: &[u8]) -> io::Result<Self> {
        fn take<const N: usize>(b: &mut &[u8]) -> io::Result<[u8;N]> { let mut v=[0;N]; b.read_exact(&mut v)?; Ok(v) }
        fn blob(b: &mut &[u8]) -> io::Result<Vec<u8>> { let n=u32::from_le_bytes(take(b)?) as usize; if n>b.len() || n>MAX_FILE {return Err(invalid());} let (v,rest)=b.split_at(n); *b=rest; Ok(v.to_vec()) }
        fn string(b: &mut &[u8]) -> io::Result<String> {String::from_utf8(blob(b)?).map_err(|_| invalid())}
        fn rect(b: &mut &[u8]) -> io::Result<[i32;4]> {let mut r=[0;4]; for v in &mut r {*v=i32::from_le_bytes(take(b)?);} Ok(r)}
        if b.len()>MAX_FILE || take::<4>(&mut b)? != *b"SNL1" {return Err(invalid());}
        let [dark,danish,confirm]=take::<3>(&mut b)?; let next=u64::from_le_bytes(take(&mut b)?); let list_rect=rect(&mut b)?;
        let count=u32::from_le_bytes(take(&mut b)?) as usize; if count>100_000 {return Err(invalid());}
        let mut notes=Vec::with_capacity(count); let mut ids=std::collections::HashSet::new();
        for _ in 0..count {
            let id=u64::from_le_bytes(take(&mut b)?); let [color,open]=take::<2>(&mut b)?;
            if id==0 || id>=next || !ids.insert(id) || color as usize>=COLORS.len() {return Err(invalid());}
            notes.push(Note{id,color:color as usize,open:open!=0,rect:rect(&mut b)?,stamp:string(&mut b)?,text:string(&mut b)?,rtf:blob(&mut b)?});
        }
        if !b.is_empty() || next==0 {return Err(invalid());} Ok(Self{notes,next,dark:dark!=0,danish:danish!=0,confirm:confirm!=0,list_rect})
    }
}
fn invalid()->io::Error {io::Error::new(io::ErrorKind::InvalidData,"Invalid or oversized notes database")}
#[cfg(test)] mod tests { use super::*;
    #[test] fn roundtrip(){let mut s=Store::default(); let id=s.add("2026-12-12 17:41".into(),[1,2,300,310]); let n=s.get_mut(id).unwrap(); n.text="Æøå 📝".into(); n.rtf=b"{\\rtf1 test}".to_vec(); assert_eq!(Store::decode(&s.encode().unwrap()).unwrap(),s);}
    #[test] fn search(){let mut s=Store::default(); let id=s.add("".into(),[0;4]); s.get_mut(id).unwrap().text="DANSK ÆBLE".into(); assert_eq!(s.matching("æble"),vec![id]); assert!(s.matching("nope").is_empty());}
    #[test] fn rejects_truncated(){let mut s=Store::default(); s.add("".into(),[0;4]); let b=s.encode().unwrap(); for n in 0..b.len(){assert!(Store::decode(&b[..n]).is_err());}}
    #[test] fn menu_hit_regions(){
        for (width,row) in [(304,50),(381,63),(250,50)]{
            for i in 0..7 {let start=width*i/7;let end=width*(i+1)/7;assert_eq!(note_menu_hit(width,row,start,0),Some(i as usize));assert_eq!(note_menu_hit(width,row,end-1,row-1),Some(i as usize));}
            assert_eq!(note_menu_hit(width,row,width-1,row),Some(7));
            assert_eq!(note_menu_hit(width,row,0,row*2),Some(8));
            assert_eq!(note_menu_hit(width,row,width-1,row*3-1),Some(8));
            assert_eq!(note_menu_hit(width,row,0,row*3),None);
            assert_eq!(note_menu_hit(width,row,width,0),None);
            assert_eq!(note_menu_hit(width,row,-1,0),None);
        }
    }
    #[test] fn charcoal_roundtrip(){let mut s=Store::default();let id=s.add("".into(),[0;4]);s.get_mut(id).unwrap().color=6;assert_eq!(Store::decode(&s.encode().unwrap()).unwrap(),s);}
    #[test] fn newest_first(){let mut s=Store::default(); let a=s.add("".into(),[0;4]); s.add("".into(),[0;4]); s.touch(a); assert_eq!(s.notes[0].id,a);}
}

// Logical pixel geometry shared by the settings renderer and hit testing.
pub const SETTINGS_ROWS: [(usize,i32,i32);6] = [
    (1,28,38), (2,66,38), (3,144,38), (4,182,38), (5,260,66), (6,350,40),
];
pub const SETTINGS_HEIGHT: i32 = 436;
pub fn settings_action_at(y:i32,scale:impl Fn(i32)->i32)->Option<usize>{
    SETTINGS_ROWS.iter().find(|&&(_,top,height)| y>=scale(top) && y<scale(top+height)).map(|&(id,_,_)|id)
}
#[cfg(test)]
mod settings_tests {
    use super::*;
    #[test]
    fn settings_hit_boundaries(){
        for dpi in [96,120,144,192] {
            let s=|n:i32|n*dpi/96;
            for (id,top,height) in SETTINGS_ROWS {
                assert_eq!(settings_action_at(s(top),s),Some(id));
                assert_eq!(settings_action_at(s(top+height)-1,s),Some(id));
            }
            for gap in [0,104,116,220,232,326,390,435] {
                assert_eq!(settings_action_at(s(gap),s),None);
            }
            assert_eq!(settings_action_at(-1,s),None);
            assert!(s(SETTINGS_HEIGHT)>s(424));
        }
    }
}

// Shared geometry: six buttons fit even when the note is at its minimum width.
pub fn toolbar_bounds(width:i32, preferred:i32, index:usize)->(i32,i32) {
    let total=width.max(0).min(preferred.max(0)*6);
    (total*index as i32/6,total*(index as i32+1)/6)
}
pub fn toolbar_hit(width:i32, preferred:i32, x:i32)->Option<usize> {
    (0..6).find(|&i| { let (left,right)=toolbar_bounds(width,preferred,i); x>=left && x<right })
}
#[cfg(test)]
mod icon_layout_tests {
    use super::*;
    #[test]
    fn toolbar_geometry_matches_hit_testing() {
        for dpi in [96,120,144,192] {
            for logical_width in [240,250,304,600] {
                let width=logical_width*dpi/96;
                let preferred=42*dpi/96;
                for i in 0..6 {
                    let (l,r)=toolbar_bounds(width,preferred,i);
                    assert!(r>l && r<=width);
                    assert_eq!(toolbar_hit(width,preferred,l),Some(i));
                    assert_eq!(toolbar_hit(width,preferred,(l+r)/2),Some(i));
                    assert_eq!(toolbar_hit(width,preferred,r-1),Some(i));
                }
                assert_eq!(toolbar_hit(width,preferred,-1),None);
                assert_eq!(toolbar_hit(width,preferred,width.min(preferred*6)),None);
            }
        }
    }
}
