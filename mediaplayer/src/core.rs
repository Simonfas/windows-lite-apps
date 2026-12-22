pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
pub fn seek_fraction(x: i32, left: i32, right: i32) -> f32 {
    ((x - left) as f32 / (right - left).max(1) as f32).clamp(0.0, 1.0)
}
pub fn next_index(index: usize, len: usize, repeat: bool, shuffle: bool, seed: u64) -> Option<usize> {
    if len == 0 { return None; }
    if shuffle && len > 1 { return Some((index + 1 + (seed % (len as u64 - 1)) as usize) % len); }
    if index + 1 < len { Some(index + 1) } else if repeat { Some(0) } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn time() { assert_eq!(clock(-1), "00:00:00"); assert_eq!(clock(3661000), "01:01:01"); }
    #[test] fn seek() { assert_eq!(seek_fraction(-10,0,100),0.0); assert_eq!(seek_fraction(50,0,100),0.5); assert_eq!(seek_fraction(110,0,100),1.0); }
    #[test] fn queue() { assert_eq!(next_index(0,0,false,false,0),None); assert_eq!(next_index(1,2,false,false,0),None); assert_eq!(next_index(1,2,true,false,0),Some(0)); for seed in 0..100 { assert_ne!(next_index(1,4,false,true,seed),Some(1)); } }
}

// A monotonic elapsed time, not the wall clock, controls fullscreen idle.
pub fn fullscreen_idle(elapsed_ms:u128, delay_ms:u128)->bool { elapsed_ms>=delay_ms }
#[cfg(test)]
#[test]
fn fullscreen_idle_boundary(){
    assert!(!fullscreen_idle(0,3000));
    assert!(!fullscreen_idle(2999,3000));
    assert!(fullscreen_idle(3000,3000));
    assert!(fullscreen_idle(4500,3000));
}
