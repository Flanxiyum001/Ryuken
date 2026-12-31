//! A spine: each joint is dragged along by the one ahead of it.
use std::f32::consts::PI;

#[derive(Clone, Copy, Default)]
pub struct Joint { pub x: f32, pub y: f32, pub a: f32 }
pub struct Chain { pub joints: Vec<Joint>, gap: f32, bend: f32 }

impl Chain {
    pub fn new(n: usize, x: f32, y: f32, gap: f32, bend: f32) -> Self { Chain { joints: (0..n).map(|i| Joint { x: x - i as f32 * gap, y, a: 0.0 }).collect(), gap, bend } }
    pub fn resize(&mut self, n: usize, gap: f32) { self.gap = gap; let last = *self.joints.last().unwrap(); self.joints.resize(n, last) }
    pub fn lead(&mut self, x: f32, y: f32, a: f32) {
        self.joints[0] = Joint { x, y, a };
        for i in 1..self.joints.len() {
            let p = self.joints[i - 1];
            let q = &mut self.joints[i];
            let mut ang = (p.y - q.y).atan2(p.x - q.x);
            // Limit the bend so the body curves instead of folding.
            let d = turn(p.a, ang);
            if d.abs() > self.bend { ang = p.a + d.signum() * self.bend }
            *q = Joint { x: p.x - ang.cos() * self.gap, y: p.y - ang.sin() * self.gap, a: ang };
        }
    }
}
/// Shortest signed turn from a to b.
pub fn turn(a: f32, b: f32) -> f32 { let d = (b - a).rem_euclid(2.0 * PI); if d > PI { d - 2.0 * PI } else { d } }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn hash(n: f32) -> f32 { let s = (n as f64 * 127.1).sin() * 43758.5453; (s - s.floor()) as f32 }
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| (lerp(((a >> s) & 255) as f32, ((b >> s) & 255) as f32, t).round() as u32) << s;
    ch(16) | ch(8) | ch(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn joints_stay_even_and_never_fold() {
        let mut c = Chain::new(30, 0.0, 0.0, 10.0, 0.15);
        for i in 0..200 { let t = i as f32 / 9.0; c.lead(t.cos() * 90.0, t.sin() * 90.0, t + PI / 2.0) }
        for p in c.joints.windows(2) { assert!(((p[0].x - p[1].x).hypot(p[0].y - p[1].y) - 10.0).abs() < 0.01); assert!(turn(p[0].a, p[1].a).abs() < 0.151) }
    }
    #[test] fn mixes() { assert_eq!(mix(0x000000, 0xffffff, 1.0), 0xffffff); assert_eq!(mix(0x102030, 0x102030, 0.4), 0x102030) }
}
