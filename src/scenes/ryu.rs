//! Ryū: a dragon seen from above, swimming through woodblock clouds.
use super::{chain::*, Input};
use crate::gfx::*;
use std::f32::consts::PI;

pub struct Ryu { body: Chain, hx: f32, hy: f32, ha: f32, wander: f32, w: f32, h: f32 }

/// Banded clouds in the woodblock manner: stacked bars with round ends.
fn cloud(c: &Canvas, x: f32, y: f32, s: f32, seed: f32, fill: u32, line: u32) {
    let bars = 3 + (hash(seed) * 3.0) as usize;
    let rows: Vec<Rect> = (0..bars).map(|i| {
        let fi = i as f32;
        let mid = 1.0 - (fi - (bars as f32 - 1.0) / 2.0).abs() / bars as f32;
        let w = s * (1.1 + 2.4 * mid * (0.6 + 0.6 * hash(seed + fi * 3.1)));
        r(x + (hash(seed + fi * 7.7) - 0.5) * s * 1.5 - w / 2.0, y + fi * s * 0.34, w, s * 0.4)
    }).collect();
    let h = s * 0.4;
    for b in &rows { c.rrect(b.inset(-s * 0.028), h, line, 1.0) }
    for b in &rows { c.rrect(*b, h, fill, 1.0) }
    let mut curls = Path::new();
    for (i, b) in rows.iter().enumerate() {
        let fi = i as f32;
        if hash(seed + fi * 2.3) < 0.35 { continue }
        let left = hash(seed + fi * 5.9) > 0.5;
        let (cx, cy, k) = (if left { b.x + h / 2.0 } else { b.right() - h / 2.0 }, b.y + h / 2.0, if left { -1.0 } else { 1.0 });
        curls.m(cx - k * b.w * 0.34, cy - h * 0.27);
        if k > 0.0 { curls.arc(cx, cy, h * 0.27, -PI / 2.0, PI * 0.75, true); } else { curls.arc(cx, cy, h * 0.27, PI * 1.5, PI * 0.25, true); }
    }
    c.stroke(&curls, line, s * 0.022);
}

/// Body radius along the dragon, 0 at the neck and 1 at the tail tip.
fn girth(t: f32) -> f32 { (0.6 + 0.4 * smooth(0.0, 0.16, t)) * (1.0 - smooth(0.3, 1.02, t)).max(0.0).powf(0.8) + 0.05 }

impl Ryu {
    pub fn new() -> Self { Ryu { body: Chain::new(2, 0.0, 0.0, 1.0, 0.13), hx: 0.0, hy: 0.0, ha: 0.2, wander: 0.0, w: 0.0, h: 0.0 } }
    fn step(&mut self, f: &Input, d: f32) {
        self.wander += d;
        let (w, h, t) = (f.w, f.h, self.wander);
        // Circle the pointer rather than sit on it, so the body always has somewhere to go.
        // It keeps to the right two thirds: the clock lives on the left.
        let (rx, ry) = (w * 0.15, h * 0.27);
        let gx = lerp(w * 0.66, f.mx.max(0.42) * w, 0.35) + (t * 0.42).cos() * rx + (t * 0.23).sin() * rx * 0.3;
        // Too far left: turn back.
        let gx = if self.hx < w * 0.52 { w * 0.8 } else { gx };
        let gy = lerp(h * 0.48, f.my * h, 0.45) + (t * 0.66).sin() * ry;
        let want = (gy - self.hy).atan2(gx - self.hx) + (t * 2.1).sin() * 0.34;
        self.ha += (turn(self.ha, want) * 2.0).clamp(-1.5, 1.5) * d;
        let v = h * 0.21 * d;
        self.hx += self.ha.cos() * v;
        self.hy += self.ha.sin() * v;
        self.body.lead(self.hx, self.hy, self.ha);
    }
    pub fn draw(&mut self, c: &Canvas, f: &Input) {
        let [sky, sun, skin, gold, cloud_c] = f.colors;
        let (w, h, u) = (f.w, f.h, f.h / 100.0);
        let n = lerp(60.0, 130.0, f.params[1]).round() as usize;
        let rad = u * 4.4;
        if self.h == 0.0 {
            (self.w, self.h) = (w, h);
            (self.hx, self.hy) = (w * 0.62, h * 0.4);
            self.body = Chain::new(n, self.hx, self.hy, rad * 0.5, 0.13);
            // Swim to a good pose: coiled round the sun, head to the front.
            for _ in 0..588 { self.step(f, 1.0 / 30.0) }
        } else if (self.w, self.h) != (w, h) {
            // Same dragon, new pixel size.
            let k = h / self.h;
            for j in &mut self.body.joints { j.x *= k; j.y *= k }
            self.hx *= k; self.hy *= k;
            (self.w, self.h) = (w, h);
        }
        self.body.resize(n, rad * 0.5);
        if f.dt > 0.0 { self.step(f, f.dt) }

        let line = mix(skin, 0, 0.45);
        c.rect(r(0.0, 0.0, w, h), sky, 1.0);
        let par = (f.mx - 0.5) * u;
        // Sun, with the sky's own horizontal printing bands across it.
        let (sx, sy, sr) = (w * 0.64 - par * 1.5, h * 0.42, h * 0.31);
        c.circle(sx, sy, sr, sun);
        for i in 0..6 { let i = i as f32; c.rect(r(sx - sr, sy + sr * (0.36 + i * 0.12), sr * 2.0, sr * (0.012 + i * 0.011)), sky, 1.0) }

        let many = lerp(2.0, 15.0, f.params[2]).round() as i32;
        let drift = |i: f32, front: bool| { let span = w + h * 0.9; (hash(i * 3.7) * span + f.t * u * if front { 1.5 } else { 0.7 }).rem_euclid(span) - h * 0.45 - par * if front { 5.0 } else { 2.0 } };
        for i in 0..many { let i = i as f32; cloud(c, drift(i, false), h * (0.06 + 0.8 * hash(i * 9.1)), u * (5.0 + 5.0 * hash(i * 1.9)), i + 20.0, mix(cloud_c, sky, 0.45), mix(sky, skin, 0.22)) }
        dragon(c, &self.body.joints, rad, f.t, &Ink { skin, light: mix(skin, sky, 0.28), gold, sun, line, cloud: cloud_c });
        for i in 0..(many as f32 * 0.6).ceil() as i32 {
            let low = i % 3 != 0;
            let i = i as f32;
            cloud(c, drift(i + 50.0, true), h * if low { 0.8 + 0.14 * hash(i * 4.3) } else { 0.02 + 0.08 * hash(i * 6.1) }, u * (9.0 + 8.0 * hash(i * 2.7)), i + 70.0, cloud_c, mix(cloud_c, skin, 0.55));
        }
    }
}

struct Ink { skin: u32, light: u32, gold: u32, sun: u32, line: u32, cloud: u32 }

fn flame(p: &mut Path, x: f32, y: f32, a: f32, len: f32, wid: f32, curl: f32) {
    let (s, c) = a.sin_cos();
    let q = |u: f32, v: f32| (x + u * c - v * s, y + u * s + v * c);
    let cv = |a: (f32, f32), b: (f32, f32), e: (f32, f32), p: &mut Path| { let (a, b, e) = (q(a.0, a.1), q(b.0, b.1), q(e.0, e.1)); p.c(a.0, a.1, b.0, b.1, e.0, e.1); };
    let st = q(0.0, -wid);
    p.m(st.0, st.1);
    cv((len * 0.4, -wid * 1.4), (len * 0.6, curl * len * 0.3 - wid * 0.5), (len, curl * len * 0.55), p);
    cv((len * 0.55, curl * len * 0.42 + wid * 0.4), (len * 0.3, wid * 1.3), (0.0, wid), p);
    p.z();
}
fn one_flame(c: &Canvas, k: &Ink, rad: f32, a: [f32; 6], fill: u32) { let mut p = Path::new(); flame(&mut p, a[0], a[1], a[2], a[3], a[4], a[5]); c.both(&p, fill, k.line, rad * 0.07) }

fn leg(c: &Canvas, p: Joint, r0: f32, rad: f32, side: f32, swing: f32, k: &Ink) {
    c.at(p.x, p.y, p.a, 1.0, side, || c.at(-r0 * 0.2, r0 * 0.6, 1.75 + swing * 0.28, 1.0, 1.0, || {
        one_flame(c, k, rad, [rad * 0.6, 0.0, 2.5, rad * 1.7, rad * 0.24, -0.6], k.gold);
        let mut l = Path::new();
        l.m(0.0, -r0 * 0.62).q(rad * 1.3, -rad * 0.75, rad * 1.75, -rad * 0.2).l(rad * 1.55, rad * 0.32).q(rad * 0.7, rad * 0.35, 0.0, r0 * 0.62).z();
        c.both(&l, k.skin, k.line, rad * 0.1);
        c.at(rad * 1.62, 0.0, -0.95 - swing * 0.2, 1.0, 1.0, || for q in -1..=1 {
            c.at(0.0, 0.0, q as f32 * 0.62, 1.0, 1.0, || {
                let mut t = Path::new();
                t.m(0.0, -rad * 0.26).q(rad * 0.75, -rad * 0.34, rad * 0.95, 0.0).q(rad * 0.6, rad * 0.28, 0.0, rad * 0.24).z();
                c.both(&t, k.skin, k.line, rad * 0.08);
                let mut n = Path::new();
                n.m(rad * 0.74, -rad * 0.2).q(rad * 1.25, -rad * 0.2, rad * 1.5, rad * 0.18).q(rad * 1.1, rad * 0.14, rad * 0.78, rad * 0.18).z();
                c.both(&n, k.cloud, k.line, rad * 0.06);
            })
        });
    }))
}

fn dragon(c: &Canvas, j: &[Joint], rad: f32, t: f32, k: &Ink) {
    let n = j.len();
    let end = j[n - 1];
    for q in -2i32..=2 { let f = q as f32; one_flame(c, k, rad, [end.x, end.y, end.a + PI + f * 0.3 + (t * 2.0 + f).sin() * 0.12, rad * (3.4 - f.abs() * 0.6), rad * 0.26, f * 0.22 + (t * 1.7).sin() * 0.2], if q % 2 != 0 { k.sun } else { k.gold }) }

    let g = |i: usize| rad * girth(i as f32 / n as f32);
    let edge = |i: usize, e: f32| { let (p, r0) = (j[i], g(i) + e); let (s, c) = p.a.sin_cos(); ((p.x - s * r0, p.y + c * r0), (p.x + s * r0, p.y - c * r0)) };
    let quad = |p: &mut Path, i: usize, e: f32| { let ((ax, ay), (bx, by)) = edge(i, e); let ((cx, cy), (dx, dy)) = edge(i + 1, e); p.m(cx, cy).l(ax, ay).l(bx, by).l(dx, dy).z(); };
    // Everything that sits under the body goes down first, in as few shapes as possible.
    for (at, phase) in [((n as f32 * 0.62) as usize, 2.0), ((n as f32 * 0.2) as usize, 0.0)] { for (side, more) in [(1.0, 0.0), (-1.0, 2.4)] { leg(c, j[at], g(at), rad, side, (t * 1.6 + phase + more).sin(), k) } }
    let (mut frill, mut dark) = (Path::new(), Path::new());
    for i in (1..n - 1).rev() {
        if i % 3 == 0 && (i as f32) < 0.95 * n as f32 {
            let (p, r0) = (j[i], g(i));
            for s in [1.0, -1.0] { flame(&mut frill, p.x - p.a.sin() * r0 * 0.85 * s, p.y + p.a.cos() * r0 * 0.85 * s, p.a + PI - s * 0.75, r0 * 0.95 + rad * 0.12, r0 * 0.2, s * 0.35) }
        }
        quad(&mut dark, i, rad * 0.13);
    }
    c.both(&frill, k.gold, k.line, rad * 0.07);
    c.both(&dark, k.line, k.line, 1.0);
    // Then colour, tail to head in short runs, each with its own outline so the body reads where it crosses itself.
    let mut hi = n - 2;
    while hi >= 1 {
        let lo = hi.saturating_sub(5).max(1);
        let (mut sides, mut skin, mut scales, mut spine) = (Path::new(), Path::new(), Path::new(), Path::new());
        let (a, b) = (edge(hi + 1, 0.0), edge(hi + 1, 0.0));
        sides.m(a.0 .0, a.0 .1);
        for i in (lo..=hi).rev() { let e = edge(i, 0.0).0; sides.l(e.0, e.1); }
        sides.m(b.1 .0, b.1 .1);
        for i in (lo..=hi).rev() { let e = edge(i, 0.0).1; sides.l(e.0, e.1); }
        for i in (lo..=hi).rev() {
            quad(&mut skin, i, 0.0);
            let (p, r0) = (j[i], g(i));
            let (s, co) = p.a.sin_cos();
            // Two rows of scales each side of the ridge, offset every other joint.
            for v in if i % 2 == 1 { &[-0.68, -0.24, 0.24, 0.68][..] } else { &[-0.46, 0.46][..] } { scales.arc(p.x - s * r0 * v, p.y + co * r0 * v, r0 * 0.23, p.a + PI * 0.55, p.a + PI * 1.45, false); }
            if i % 2 == 1 && i >= 5 {
                let q = |u: f32, v: f32| (p.x + u * co - v * s, p.y + u * s + v * co);
                let (a, b, d, e) = (q(r0 * 0.42, 0.0), q(0.0, -r0 * 0.24), q(-r0 * 0.75, 0.0), q(0.0, r0 * 0.24));
                spine.m(a.0, a.1).q(b.0, b.1, d.0, d.1).q(e.0, e.1, a.0, a.1).z();
            }
        }
        c.stroke(&sides, k.line, rad * 0.26);
        c.both(&skin, k.skin, k.skin, 1.0);
        c.stroke(&scales, k.light, (rad * 0.07).max(1.0));
        c.fill(&spine, k.gold);
        if lo == 1 { break }
        hi = lo - 1;
    }
    head(c, j[0], rad, t, k);
}

fn head(c: &Canvas, at: Joint, rad: f32, t: f32, k: &Ink) {
    let both = |f: &dyn Fn()| { f(); c.at(0.0, 0.0, 0.0, 1.0, -1.0, f) };
    c.at(at.x, at.y, at.a, 1.22, 1.22, || {
        // Mane streaming back over the neck.
        for i in (0..8).rev() {
            let (fi, u) = (i as f32, i as f32 / 7.0);
            both(&|| one_flame(c, k, rad, [rad * (0.2 - u * 0.3), rad * (0.95 - u * 0.75), PI - 0.95 + u * 0.8 + (t * 2.2 + fi).sin() * 0.09, rad * (2.0 + u * 1.1), rad * 0.27, 0.34 + 0.12 * (t * 1.8 + fi).sin()], if i % 2 == 1 { k.sun } else { k.gold }));
        }
        // Antlers and ears.
        both(&|| {
            let mut p = Path::new();
            p.m(rad * 0.35, rad * 0.42).c(-rad * 0.4, rad * 0.9, -rad * 0.9, rad * 1.5, -rad * 2.1, rad * 1.55).m(-rad * 0.75, rad * 1.18).q(-rad * 0.95, rad * 1.85, -rad * 1.55, rad * 2.1);
            c.stroke(&p, k.line, rad * 0.44);
            c.stroke(&p, k.cloud, rad * 0.26);
            one_flame(c, k, rad, [rad * 0.3, rad * 0.85, 2.05, rad * 1.2, rad * 0.22, 0.3], k.skin);
        });
        // Skull and snout in one outline.
        let mut s = Path::new();
        s.m(-rad * 0.55, 0.0).c(-rad * 0.6, rad * 0.95, rad * 0.2, rad * 1.2, rad * 0.75, rad * 0.98).c(rad * 1.15, rad * 0.82, rad * 1.35, rad * 0.52, rad * 1.8, rad * 0.55).c(rad * 2.15, rad * 0.82, rad * 2.75, rad * 0.62, rad * 2.75, 0.0)
            .c(rad * 2.75, -rad * 0.62, rad * 2.15, -rad * 0.82, rad * 1.8, -rad * 0.55).c(rad * 1.35, -rad * 0.52, rad * 1.15, -rad * 0.82, rad * 0.75, -rad * 0.98).c(rad * 0.2, -rad * 1.2, -rad * 0.6, -rad * 0.95, -rad * 0.55, 0.0).z();
        c.both(&s, k.skin, k.line, rad * 0.14);
        // Fangs, eyes, brows, nostrils.
        both(&|| {
            c.both(&Path::poly(&[(rad * 1.75, rad * 0.56), (rad * 2.0, rad * 1.02), (rad * 2.12, rad * 0.68)]), k.cloud, k.line, rad * 0.06);
            c.at(rad * 0.86, rad * 0.56, 0.38, 1.0, 1.0, || { c.oval(0.0, 0.0, rad * 0.39, rad * 0.27, k.line); c.oval(0.0, 0.0, rad * 0.33, rad * 0.21, k.cloud) });
            c.circle(rad * 0.97, rad * 0.57, rad * 0.12, k.line);
            one_flame(c, k, rad, [rad * 1.28, rad * 0.32, PI - 0.42, rad * 1.35, rad * 0.15, 0.3], k.gold);
            c.at(rad * 2.36, rad * 0.27, -0.5, 1.0, 1.0, || c.oval(0.0, 0.0, rad * 0.17, rad * 0.09, k.line));
            let mut w = Path::new();
            for i in 0..3 { let i = i as f32; w.arc(rad * (1.45 + i * 0.24), 0.0, rad * (0.3 + i * 0.03), 0.25, 1.1, false); }
            c.stroke(&w, k.light, rad * 0.07);
        });
        c.fill(&Path::poly(&[(rad * 0.55, 0.0), (rad * 0.12, rad * 0.24), (-rad * 0.42, 0.0), (rad * 0.12, -rad * 0.24)]), k.gold);
        // Whiskers.
        both(&|| {
            let (a, b) = ((t * 1.9).sin(), (t * 1.5).cos());
            let mut p = Path::new();
            p.m(rad * 2.4, rad * 0.62).c(rad * 3.5, rad * (1.5 + a * 0.3), rad * 1.8, rad * (2.7 + b * 0.5), rad * 0.2, rad * (2.5 + a * 0.6)).c(-rad * 0.8, rad * (2.35 + a * 0.6), -rad * 1.6, rad * (2.8 + b * 0.6), -rad * 2.3, rad * (3.3 + a * 0.5));
            c.stroke(&p, k.line, rad * 0.2);
            c.stroke(&p, k.gold, rad * 0.11);
        });
    })
}
