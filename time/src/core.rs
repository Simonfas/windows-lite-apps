use std::time::Instant;

#[derive(Clone, Debug)]
pub struct Countdown { pub total: u64, pub left: u64, pub started: Option<Instant> }
impl Countdown {
    pub fn new(ms: u64) -> Self { Self { total: ms, left: ms, started: None } }
    pub fn remaining(&self, now: Instant) -> u64 { self.left.saturating_sub(self.started.map(|s| now.saturating_duration_since(s).as_millis() as u64).unwrap_or(0)) }
    pub fn toggle(&mut self, now: Instant) { if self.started.is_some() { self.left = self.remaining(now); self.started = None; } else { if self.left == 0 { self.left = self.total; } self.started = Some(now); } }
    pub fn reset(&mut self) { self.left = self.total; self.started = None; }
    pub fn tick(&mut self, now: Instant) -> bool { if self.started.is_some() && self.remaining(now) == 0 { self.left = 0; self.started = None; true } else { false } }
}
#[derive(Default)]
pub struct Stopwatch { pub elapsed: u64, pub start: Option<Instant>, pub laps: Vec<u64> }
impl Stopwatch {
    pub fn value(&self, now: Instant) -> u64 { self.elapsed.saturating_add(self.start.map(|s| now.saturating_duration_since(s).as_millis() as u64).unwrap_or(0)) }
    pub fn toggle(&mut self, now: Instant) { if self.start.is_some() { self.elapsed = self.value(now); self.start = None; } else { self.start = Some(now); } }
    pub fn lap(&mut self, now: Instant) { if self.start.is_some() && self.laps.len() < 500 { self.laps.push(self.value(now)); } }
}
pub fn hms(ms: u64, ceil: bool) -> String { let s = if ceil { ms.saturating_add(999)/1000 } else { ms/1000 }; format!("{:02}:{:02}:{:02}", s/3600, s/60%60, s%60) }
pub fn stopwatch_text(ms: u64) -> String { format!("{}.{:02}", hms(ms,false), ms/10%100) }
pub fn duration_input(s: &str) -> Option<u64> { let p: Vec<_> = s.trim().split(':').map(str::parse::<u64>).collect::<Result<_,_>>().ok()?; let n = match p.as_slice() { [m] if *m <= 5999 => m*60, [m,s] if *m <= 5999 && *s < 60 => m*60+s, [h,m,s] if *h < 100 && *m < 60 && *s < 60 => h*3600+m*60+s, _ => return None }; (n>0 && n<=359999).then_some(n*1000) }
/// Convert a timer duration into editable hour, minute and second fields.
pub fn timer_parts(ms: u64) -> [String; 3] {
    let secs = (ms / 1000).min(359999);
    [format!("{:02}", secs / 3600), format!("{:02}", secs / 60 % 60), format!("{:02}", secs % 60)]
}
/// An empty segment is zero; an all-zero duration cannot be saved.
pub fn timer_duration(parts: &[String]) -> Option<u64> {
    if parts.len() != 3 { return None; }
    let part = |i: usize| if parts[i].is_empty() { "0" } else { parts[i].as_str() };
    duration_input(&format!("{}:{}:{}", part(0), part(1), part(2)))
}
pub fn timer_step(value: &str, part: usize, delta: i32) -> String {
    let max = if part == 0 { 99 } else { 59 };
    format!("{:02}", value.parse::<i32>().unwrap_or(0).saturating_add(delta).clamp(0, max))
}
/// Apply one numeric keystroke without allowing invalid component values.
pub fn timer_digit(value: &str, part: usize, digit: char, replace: bool) -> Option<String> {
    if !digit.is_ascii_digit() { return None; }
    let mut next = if replace { String::new() } else { value.to_owned() };
    if next.len() >= 2 { return None; }
    next.push(digit);
    let max = if part == 0 { 99 } else { 59 };
    (next.parse::<u32>().ok()? <= max).then_some(next)
}
pub fn alarm_input(s: &str) -> Option<(u32,u32)> { let (h,m)=s.trim().split_once(':')?; let h=h.parse().ok()?; let m=m.parse().ok()?; (h<24 && m<60).then_some((h,m)) }
pub fn encode(s:&str)->String { s.as_bytes().iter().map(|b|format!("{:02x}",b)).collect() }
pub fn decode(s:&str)->Option<String> { if s.len()%2!=0 || !s.is_ascii(){return None} let bytes=(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16)).collect::<Result<Vec<_>,_>>().ok()?; String::from_utf8(bytes).ok() }
#[cfg(test)] mod tests {
 use super::*;
 use std::time::Duration;
 #[test] fn countdown_pause_resume_expire(){let t=Instant::now();let mut c=Countdown::new(5000);c.toggle(t);c.toggle(t+Duration::from_secs(2));assert_eq!(c.remaining(t+Duration::from_secs(8)),3000);c.toggle(t+Duration::from_secs(8));assert!(c.tick(t+Duration::from_secs(11)));assert!(!c.tick(t+Duration::from_secs(12)));c.toggle(t+Duration::from_secs(13));assert_eq!(c.remaining(t+Duration::from_secs(13)),5000);}
 #[test] fn stopwatch_lap(){let t=Instant::now();let mut s=Stopwatch::default();s.toggle(t);s.lap(t+Duration::from_millis(1234));s.toggle(t+Duration::from_secs(2));assert_eq!(s.laps,vec![1234]);assert_eq!(s.value(t+Duration::from_secs(8)),2000);}
 #[test] fn timer_editor() {
    assert_eq!(timer_parts(3723000), ["01", "02", "03"].map(str::to_owned));
    assert_eq!(timer_duration(&timer_parts(359999000)), Some(359999000));
    assert_eq!(timer_duration(&timer_parts(0)), None);
    assert_eq!(timer_duration(&["".into(), "5".into(), "".into()]), Some(300000));
    assert_eq!(timer_duration(&["0".into(), "60".into(), "0".into()]), None);
    assert_eq!(timer_step("59", 1, 1), "59");
    assert_eq!(timer_step("00", 2, -1), "00");
    assert_eq!(timer_step("98", 0, 1), "99");
    assert_eq!(timer_digit("05", 1, '3', true), Some("3".into()));
    assert_eq!(timer_digit("3", 1, '0', false), Some("30".into()));
    assert_eq!(timer_digit("6", 1, '0', false), None);
    assert_eq!(timer_digit("1", 2, 'x', false), None);
    for minutes in [1, 5, 10, 15, 30, 60] { assert_eq!(timer_duration(&timer_parts(minutes*60000)), Some(minutes*60000)); }
 }
 #[test] fn parses(){assert_eq!(duration_input("1:30"),Some(90000));assert_eq!(duration_input("01:00:00"),Some(3600000));assert_eq!(duration_input("2:60"),None);assert_eq!(duration_input("0"),None);assert_eq!(alarm_input("23:59"),Some((23,59)));assert_eq!(alarm_input("24:00"),None);assert_eq!(decode(&encode("æøå | test")),Some("æøå | test".into()));assert_eq!(decode("ø"),None);assert_eq!(hms(1,true),"00:00:01");}
}
