//! Koi: fish that wander, follow the pointer a little, and bolt from ripples.
use super::{chain::*, Input};
use crate::gfx::*;
use std::f32::consts::PI;

const N: usize = 16;
struct Fish { chain: Chain, a: f32, x: f32, y: f32, size: f32, seed: f32, flee: f32 }
pub struct Koi { fish: Vec<Fish>, w: f32, h: f32 }

fn width(t: f32) -> f32 { if t < 0.3 { lerp(0.62, 1.0, smooth(0.0, 0.3, t)) } else { lerp(1.0, 0.16, smooth(0.3, 1.0, t)) } }

impl Koi {
    pub fn new() -> Self { Koi { fish: vec![], w: 0.0, h: 0.0 } }
    pub fn draw(&mut self, c: &Canvas, f: &Input) {
        let [deep, water, pale, red, leaf] = f.colors;
        let (w, h, t, u) = (f.w, f.h, f.t, f.h / 100.0);
        if self.h > 0.0 && (self.w, self.h) != (w, h) {
            let k = h / self.h;
            for q in &mut self.fish { q.x *= k; q.y *= k; q.size *= k; q.chain.resize(N, q.size * 0.52); for j in &mut q.chain.joints { j.x *= k; j.y *= k } }
        }
        (self.w, self.h) = (w, h);
        let want = lerp(4.0, 18.0, f.params[1]).round() as usize;
        let fresh = self.fish.is_empty();
        self.fish.truncate(want);
        while self.fish.len() < want {
            let s = self.fish.len() as f32 + 1.0;
            let size = u * lerp(2.1, 3.9, hash(s * 5.3));
            let (x, y, a) = (w * (0.08 + 0.84 * hash(s * 1.7)), h * (0.08 + 0.84 * hash(s * 2.9)), hash(s * 4.1) * 6.3);
            let mut q = Fish { chain: Chain::new(N, x, y, size * 0.52, 0.32), a, x, y, size, seed: s, flee: 0.0 };
            for i in 0..40 { let d = i as f32 * u * 0.4; q.chain.lead(x + a.cos() * d, y + a.sin() * d, a); (q.x, q.y) = (x + a.cos() * d, y + a.sin() * d) }
            self.fish.push(q);
        }
        if fresh { let calm = Input { dt: 0.05, ripples: &[], ..*f }; for _ in 0..60 { self.swim(&calm) } }
        if f.dt > 0.0 { self.swim(f) }

        c.glow(r(0.0, 0.0, w, h), w * 0.45, h * 0.36, w.hypot(h) * 0.62, water, deep);
        light(c, w, h, u, t, mix(water, pale, 0.42));
        let shade = mix(deep, 0, 0.55);
        c.fade(0.24, || for q in &self.fish { c.at(u * 2.2, u * 3.0, 0.0, 1.0, 1.0, || koi(c, q, t, shade, None, pale)) });
        for q in &self.fish { koi(c, q, t, pale, Some((red, mix(deep, 0, 0.45))), pale) }
        pads(c, w, h, u, t, f.params[2], leaf, deep, red, pale);
        for q in f.ripples { for k in 0..4 {
            let k = k as f32;
            let age = q.2 - k * 0.28;
            let a = (1.0 - age / 2.6) * 0.75;
            if age > 0.0 && a > 0.0 { c.fade(a, || c.ring(q.0 * w, q.1 * h, age * h * 0.17, mix(water, 0xffffff, 0.72), u * 0.36 * (1.0 - k * 0.18))) }
        } }
    }
    fn swim(&mut self, f: &Input) {
        let (w, h, t) = (f.w, f.h, f.t);
        let spots: Vec<_> = self.fish.iter().map(|q| (q.x, q.y)).collect();
        for (i, q) in self.fish.iter_mut().enumerate() {
            let a = q.a + (t * 0.5 + q.seed * 3.0).sin() * 0.9;
            let (mut gx, mut gy) = (a.cos(), a.sin());
            let pad = h * 0.1;
            if q.x < pad { gx += 1.4 } if q.x > w - pad { gx -= 1.4 }
            if q.y < pad { gy += 1.4 } if q.y > h - pad { gy -= 1.4 }
            let (px, py) = (f.mx * w - q.x, f.my * h - q.y);
            let pd = px.hypot(py).max(1.0);
            if pd > h * 0.12 && pd < h * 0.5 { gx += px / pd * 0.45; gy += py / pd * 0.45 }
            for (k, o) in spots.iter().enumerate() { if k != i { let (dx, dy) = (q.x - o.0, q.y - o.1); let d = dx.hypot(dy).max(1.0); if d < q.size * 6.0 { gx += dx / d * 0.6; gy += dy / d * 0.6 } } }
            for p in f.ripples { let (dx, dy) = (q.x - p.0 * w, q.y - p.1 * h); let d = dx.hypot(dy).max(1.0); if p.2 < 0.8 && d < h * 0.4 { gx += dx / d * 5.0; gy += dy / d * 5.0; q.flee = 1.0 } }
            q.flee *= (-f.dt * 1.3).exp();
            q.a += turn(q.a, gy.atan2(gx)).clamp(-1.0, 1.0) * f.dt * (1.3 + q.flee * 5.0);
            let v = q.size * (1.7 + 0.9 * (t * 0.7 + q.seed * 9.0).sin() + q.flee * 9.0) * f.dt;
            q.x += q.a.cos() * v;
            q.y += q.a.sin() * v;
            q.chain.lead(q.x, q.y, q.a + (t * 3.4 + q.seed).sin() * 0.16);
        }
    }
}

/// Light on the pond floor: a wobbling net of soft lines, drawn as one shape.
fn light(c: &Canvas, w: f32, h: f32, u: f32, t: f32, col: u32) {
    let s = u * 15.0;
    let pt = |i: i32, j: i32| { let a = hash(i as f32 * 7.1 + j as f32 * 13.7) * 6.28; ((i as f32 + 0.5 * (j & 1) as f32) * s + (t * 0.45 + a).cos() * s * 0.27, j as f32 * s * 0.84 + (t * 0.38 + a * 1.7).sin() * s * 0.27) };
    let mut p = Path::new();
    for j in -1..((h + s) / (s * 0.84)).ceil() as i32 { for i in -1..((w + s) / s).ceil() as i32 {
        let (a, b, d) = (pt(i, j), pt(i + 1, j), pt(i + (j & 1), j + 1));
        let m = ((a.0 + b.0 + d.0) / 3.0, (a.1 + b.1 + d.1) / 3.0);
        p.m(a.0, a.1).q(m.0, m.1, b.0, b.1).m(a.0, a.1).q(m.0, m.1, d.0, d.1);
    } }
    c.fade(0.2, || c.stroke(&p, col, u * 0.5));
}

fn koi(c: &Canvas, f: &Fish, t: f32, base: u32, marks: Option<(u32, u32)>, pale: u32) {
    let (j, s) = (&f.chain.joints, f.size);
    let col = if marks.is_some() { pale } else { base };
    let fin = |i: usize, side: f32, ang: f32, len: f32, wid: f32| {
        let p = j[i];
        c.at(p.x, p.y, p.a, 1.0, side, || c.at(0.0, s * width(i as f32 / N as f32) * 0.7, ang + (t * 2.6 + f.seed + i as f32).sin() * 0.18, 1.0, 1.0, || {
            let mut q = Path::new();
            q.m(0.0, -wid * 0.4).q(len * 0.7, -wid, len, wid * 0.3).q(len * 0.5, wid, 0.0, wid * 0.4).z();
            c.fill_a(&q, col, if marks.is_some() { 0.78 } else { 1.0 });
        }))
    };
    for side in [1.0, -1.0] { fin(4, side, 2.0, s * 1.7, s * 0.6); fin(9, side, 2.3, s * 0.95, s * 0.36) }
    let e = j[N - 1];
    c.at(e.x, e.y, e.a + PI + (t * 3.4 + f.seed - 2.0).sin() * 0.35, 1.0, 1.0, || {
        let mut q = Path::new();
        q.m(-s * 0.3, -s * 0.12).c(s * 0.7, -s * 0.3, s * 1.5, -s * 1.1, s * 2.3, -s * 0.8).q(s * 1.6, -s * 0.1, s * 1.5, 0.0).q(s * 1.6, s * 0.1, s * 2.3, s * 0.8).c(s * 1.5, s * 1.1, s * 0.7, s * 0.3, -s * 0.3, s * 0.12).z();
        c.fill_a(&q, col, if marks.is_some() { 0.85 } else { 1.0 });
    });
    let at = |i: usize, side: f32| { let p = j[i]; let r0 = s * width(i as f32 / (N - 1) as f32) * side; (p.x - p.a.sin() * r0, p.y + p.a.cos() * r0) };
    let mut o = Path::new();
    let p0 = j[0];
    let nose = (p0.x + p0.a.cos() * s * 0.95, p0.y + p0.a.sin() * s * 0.95);
    let (a, b) = (at(0, 1.0), at(0, -1.0));
    o.m(a.0, a.1);
    for i in 1..N - 1 { let (p, q) = (at(i, 1.0), at(i + 1, 1.0)); o.q(p.0, p.1, (p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0); }
    for i in (1..N - 1).rev() { let (p, q) = (at(i, -1.0), at(i - 1, -1.0)); o.q(p.0, p.1, (p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0); }
    o.l(b.0, b.1).q(nose.0 + (b.0 - p0.x) * 0.7, nose.1 + (b.1 - p0.y) * 0.7, nose.0, nose.1).q(nose.0 + (a.0 - p0.x) * 0.7, nose.1 + (a.1 - p0.y) * 0.7, a.0, a.1).z();
    let Some((red, dark)) = marks else { c.fill(&o, base); return };
    let kind = f.seed as i32 % 5;
    c.fill(&o, if kind == 4 { red } else { base });
    c.clip_path(&o, || {
        for q in 0..if kind == 0 { 0 } else { 6 } {
            let fq = q as f32;
            let i = ((hash(f.seed * 3.3 + fq * 1.9) * (N - 2) as f32) as usize).min(N - 2);
            let (p, off, r0) = (j[i], (hash(f.seed + fq * 6.1) - 0.5) * s * 1.3, s * (0.45 + 0.6 * hash(f.seed * 2.0 + fq * 8.3)));
            let col = if kind == 4 { pale } else if q > 3 && kind != 1 { dark } else { red };
            c.at(p.x - p.a.sin() * off, p.y + p.a.cos() * off, p.a + 0.3 * fq, 1.0, 1.0, || c.oval(0.0, 0.0, r0 * 1.35, r0 * 0.8, col));
        }
    });
    let mut back = Path::new();
    back.m(j[3].x, j[3].y);
    for p in &j[4..N] { back.l(p.x, p.y); }
    c.fade(0.2, || c.stroke(&back, dark, s * 0.22));
    c.at(p0.x, p0.y, p0.a, 1.0, 1.0, || for side in [1.0, -1.0] { c.circle(s * 0.35, side * s * 0.42, s * 0.11, dark) });
}

fn pads(c: &Canvas, w: f32, h: f32, u: f32, t: f32, amount: f32, leaf: u32, deep: u32, red: u32, pale: u32) {
    for i in 0..(amount * 22.0).round() as i32 {
        // Gather in two corners and leave the middle open.
        let (corner, fi) = (i % 2 == 1, i as f32);
        let r0 = u * lerp(4.0, 9.5, hash(fi * 3.1 + 1.0));
        let reach = 0.42 * hash(fi * 5.7 + 2.0).sqrt();
        let ang = hash(fi * 9.3 + 3.0) * 1.57;
        let (side, ox, oy) = if corner { (-1.0, w, h) } else { (1.0, 0.0, 0.0) };
        let x = ox + side * ang.cos() * reach * w * 0.95 + (t * 0.3 + fi).sin() * u * 0.6;
        let y = oy + side * ang.sin() * reach * h * 1.25 + (t * 0.26 + fi * 2.0).cos() * u * 0.6;
        let a = hash(fi * 7.9) * 6.28 + (t * 0.17 + fi).sin() * 0.12;
        let mut p = Path::new();
        p.arc(0.0, 0.0, r0, 0.2, 6.08, false).l(r0 * 0.1, 0.0).z();
        c.at(x + u * 1.3, y + u * 1.8, a, 1.0, 1.0, || c.fill_a(&p, mix(deep, 0, 0.55), 0.25));
        c.at(x, y, a, 1.0, 1.0, || {
            c.fill(&p, mix(leaf, deep, hash(fi * 2.2) * 0.35));
            let mut veins = Path::new();
            for q in 1..10 { let v = 0.2 + q as f32 / 10.0 * 5.88; veins.m(0.0, 0.0).l(v.cos() * r0 * 0.88, v.sin() * r0 * 0.88); }
            c.stroke(&veins, mix(leaf, pale, 0.35), u * 0.16);
            if i % 5 == 1 { for ring in 0..2 { for q in 0..8 {
                let l = r0 * if ring == 1 { 0.42 } else { 0.62 };
                let mut petal = Path::new();
                petal.m(0.0, 0.0).q(l * 0.5, -l * 0.42, l, 0.0).q(l * 0.5, l * 0.42, 0.0, 0.0).z();
                c.at(0.0, 0.0, q as f32 / 8.0 * 2.0 * PI + ring as f32 * 0.39, 1.0, 1.0, || c.fill(&petal, mix(pale, red, if ring == 1 { 0.12 } else { 0.4 })));
            } } }
        });
    }
}
