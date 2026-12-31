//! How each widget looks, and what its buttons do. Drawn at natural size; the caller scales.
use crate::{facts::*, feeds::{Press, Song, BANDS}, gfx::*, scenes::defs::Ui, state::*, system::Now};
use std::{collections::HashMap, f32::consts::PI, time::Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field { Note, Task, City }
#[derive(Clone, PartialEq, Debug)]
pub enum Act { Edit(Field), FindCity, PickCity(City), Press(u8), Toggle(usize), ClearDone, Minutes(i32), StartStop, Reset, Photo }
pub type Hits = Vec<(Rect, Act)>;

/// Text being typed. `owner` is a widget's id, or 0 for the hub.
#[derive(Clone, PartialEq, Debug)]
pub struct Edit { pub owner: u32, pub field: Field, pub text: String, /** Byte position. */ pub caret: usize }
impl Edit {
    pub fn units(&self) -> u32 { self.text[..self.caret].encode_utf16().count() as u32 }
    pub fn set_units(&mut self, n: u32) { let mut u = 0; self.caret = self.text.len(); for (i, c) in self.text.char_indices() { if u >= n { self.caret = i; break } u += c.len_utf16() as u32 } }
    pub fn insert(&mut self, s: &str) { if self.text.len() + s.len() < 4000 { self.text.insert_str(self.caret, s); self.caret += s.len() } }
    pub fn step(&mut self, right: bool) { self.caret = if right { self.text[self.caret..].chars().next().map_or(self.caret, |c| self.caret + c.len_utf8()) } else { self.text[..self.caret].char_indices().last().map_or(0, |c| c.0) } }
    pub fn backspace(&mut self) { let end = self.caret; self.step(false); self.text.replace_range(self.caret..end, "") }
    pub fn delete(&mut self) { let at = self.caret; self.step(true); self.text.replace_range(at..self.caret, ""); self.caret = at }
}

#[derive(Clone)]
pub struct Timer { pub end: Option<Instant>, pub rest: f32 }
impl Timer { pub fn left(&self) -> f32 { self.end.map_or(self.rest, |e| e.saturating_duration_since(Instant::now()).as_secs_f32()) } }
#[derive(Default, Clone)]
pub struct Finder { pub note: String, pub found: Vec<City> }

/// Everything a widget may show that is not a setting.
#[derive(Default)]
pub struct Env { pub now: Now, pub stats: Option<[f32; 3]>, pub song: Option<Song>, pub levels: [f32; BANDS], pub weather: Option<Option<Forecast>>, pub timers: HashMap<u32, Timer>, pub scroll: HashMap<u32, usize>, pub edit: Option<Edit>, pub finder: Finder, pub spin: f32 }

struct Pen<'a> { c: &'a Canvas<'a>, ui: Ui, ink: u32, bg: u32, w: f32, h: f32 }

pub fn colors(w: &Widget, ui: &Ui) -> (u32, u32) { match w.material { Material::Solid => (ui.ink, ui.panel), Material::Contrast => (ui.panel, ui.ink), Material::Bare => (ui.bare, ui.bg) } }

pub fn paint(c: &Canvas, w: &Widget, st: &State, e: &Env, hits: &mut Hits) {
    let ui = st.ui();
    let ((ink, bg), (ww, hh)) = (colors(w, &ui), w.size());
    let p = Pen { c, ui, ink, bg, w: ww, h: hh };
    if w.is_dial() { return dial(&p, &e.now) }
    if w.material != Material::Bare { c.rrect(r(0.0, 0.0, ww, hh), if w.kind == Kind::Clock { 32.0 } else { 20.0 }, bg, 1.0) }
    match w.kind {
        Kind::Clock => clock(&p, w, st, &e.now),
        Kind::Calendar => calendar(&p, &e.now),
        Kind::Weather => weather(&p, w, st, e, hits),
        Kind::System => system(&p, e.stats),
        Kind::Media => media(&p, e, hits),
        Kind::Sound => sound(&p, e),
        Kind::Note => note(&p, w, e, hits),
        Kind::Tasks => tasks(&p, w, e, hits),
        Kind::Focus => focus(&p, w, e, hits),
        Kind::Photo => photo(&p, w, hits),
    }
}

const POSTER: Type = ty(Font::Poster, 156.0).track(-0.02);
fn clock(p: &Pen, w: &Widget, st: &State, n: &Now) {
    let (c, ink) = (p.c, p.ink);
    let h = format!("{:02}", if st.clock24 { n.h } else if n.h % 12 == 0 { 12 } else { n.h % 12 });
    let (m, small, date) = (format!("{:02}", n.m), ty(Font::Medium, 21.0), format!("{} {}", n.weekday, n.date));
    match w.options.face {
        Face::Words => {
            let t = ty(Font::Semi, 66.0).wrap().track(-0.035).lead(65.0);
            let s = in_words(n.h, n.m);
            let tall = p.c.g.measure(&t, &s, 344.0).1;
            c.text(&s, t, r(28.0, p.h - 22.0 - 42.0 - tall, 350.0, tall + 10.0), ink);
            c.text(&date, small, r(28.0, p.h - 50.0, 350.0, 30.0), ink);
        }
        Face::Pixel => {
            let t = ty(Font::Pixel, 150.0).center();
            c.label(&h, t, r(10.0, 60.0, 165.0, 150.0), ink);
            c.label(&m, t, r(225.0, 60.0, 165.0, 150.0), ink);
            for y in [110.0, 152.0] { c.rect(r(193.0, y, 14.0, 14.0), ink, if n.s % 2 == 0 { 1.0 } else { 0.18 }) }
            c.text(&date, small.center(), r(0.0, 216.0, p.w, 30.0), ink);
        }
        _ => {
            c.label(&h, POSTER, r(22.0, 14.0, 330.0, 136.0), ink);
            c.label(&m, POSTER, r(22.0, 150.0, 330.0, 136.0), ink);
            c.at(384.0, 32.0, PI / 2.0, 1.0, 1.0, || { c.text(&n.weekday, ty(Font::Semi, 21.0), r(0.0, 0.0, 250.0, 28.0), ink); c.text(&n.date, ty(Font::Semi, 21.0), r(0.0, 26.0, 250.0, 28.0), ink); });
        }
    }
}
fn dial(p: &Pen, n: &Now) {
    let c = p.c;
    c.at(p.w / 2.0, p.h / 2.0, 0.0, p.w / 200.0, p.w / 200.0, || {
        c.circle(0.0, 0.0, 98.0, p.ui.panel);
        for i in 0..60 { c.at(0.0, 0.0, i as f32 * PI / 30.0, 1.0, 1.0, || if i % 5 != 0 { c.circle(0.0, -86.0, 1.1, p.ui.ink) } else { c.rrect(r(-2.4, -91.0, 4.8, if i % 15 != 0 { 11.0 } else { 22.0 }, ), 1.0, p.ui.ink, 1.0) }) }
        let s = n.s as f32;
        let m = n.m as f32 + s / 60.0;
        let hand = |turn: f32, len: f32, wide: f32, col, back: f32| c.at(0.0, 0.0, turn * 2.0 * PI, 1.0, 1.0, || c.line(0.0, back, 0.0, -len, col, wide));
        hand(((n.h % 12) as f32 + m / 60.0) / 12.0, 46.0, 9.0, p.ui.ink, 0.0);
        hand(m / 60.0, 72.0, 6.0, p.ui.ink, 0.0);
        hand(s / 60.0, 80.0, 2.0, p.ui.accent, 18.0);
        c.circle(0.0, 0.0, 6.5, p.ui.accent);
    });
}
fn calendar(p: &Pen, n: &Now) {
    let c = p.c;
    let day = n.d.to_string();
    let big = ty(Font::Poster, 56.0);
    c.label(&day, big, r(20.0, 20.0, 120.0, 52.0), p.ink);
    let x = 32.0 + c.g.measure(&big, &day, 200.0).0;
    let head = ty(Font::Semi, 17.0);
    c.label(&n.month, head, r(x, 24.0, 260.0 - x, 22.0), p.ink);
    c.label(&n.weekday, head, r(x, 46.0, 260.0 - x, 22.0), p.ink);
    let (days, lead) = month(n.y, n.mo);
    let rows = (lead + days).div_ceil(7) as f32;
    let (cw, ch) = (240.0 / 7.0, (204.0f32 / (rows + 1.0)).min(30.0));
    let cell = |i: u32, row: f32| r(20.0 + (i % 7) as f32 * cw, 82.0 + row * ch, cw, ch);
    for (i, d) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() { c.label(d, ty(Font::Bold, 14.0).center(), cell(i as u32, 0.0), p.ink) }
    for d in 1..=days {
        let k = lead + d - 1;
        let b = cell(k, 1.0 + (k / 7) as f32);
        if d == n.d { c.circle(b.x + b.w / 2.0, b.y + b.h / 2.0, ch.min(28.0) / 2.0, p.ui.accent) }
        c.label_a(&d.to_string(), ty(if d == n.d { Font::Bold } else { Font::Medium }, 14.0).center(), b, if d == n.d { p.ui.on_accent } else { p.ink }, if d < n.d { 0.5 } else { 1.0 });
    }
}
fn sky_icon(p: &Pen, x: f32, y: f32, k: f32, icon: Sky) {
    let (c, a) = (p.c, p.ui.accent);
    let cloud = |dy: f32| c.at(0.0, dy, 0.0, 1.0, 1.0, || { c.rrect(r(8.0, 24.0, 58.0, 24.0), 12.0, p.ink, 1.0); c.circle(36.0, 25.0, 16.0, p.ink); c.circle(53.0, 32.0, 14.0, p.ink) });
    let sun = |x: f32, y: f32, q: f32| { c.circle(x, y, q, a); for i in 0..8 { c.at(x, y, i as f32 * PI / 4.0, 1.0, 1.0, || c.rrect(r(-1.8, -q - 9.0, 3.6, 6.0), 1.8, a, 1.0)) } };
    c.at(x, y, 0.0, k, k, || match icon {
        Sky::Sun => sun(38.0, 36.0, 17.0),
        Sky::Partly => { sun(52.0, 22.0, 11.0); cloud(8.0) }
        Sky::Cloud => cloud(8.0),
        Sky::Fog => { cloud(-2.0); for y in [54.0, 63.0] { c.rrect(r(12.0, y, 50.0, 4.0), 2.0, p.ink, 1.0) } }
        Sky::Rain => { cloud(-6.0); for (i, x) in [24.0, 38.0, 52.0].into_iter().enumerate() { c.at(x, 49.0 + (i % 2) as f32 * 5.0, 0.28, 1.0, 1.0, || c.rrect(r(0.0, 0.0, 4.0, 13.0), 2.0, a, 1.0)) } }
        Sky::Snow => { cloud(-6.0); for (i, x) in [24.0, 38.0, 52.0].into_iter().enumerate() { c.circle(x, 53.0 + (i % 2) as f32 * 8.0, 3.4, a) } }
        Sky::Storm => { cloud(-6.0); c.fill(&Path::poly(&[(40.0, 40.0), (28.0, 57.0), (37.0, 57.0), (33.0, 70.0), (47.0, 51.0), (38.0, 51.0), (43.0, 40.0)]), a) }
    });
}
fn weather(p: &Pen, w: &Widget, st: &State, e: &Env, hits: &mut Hits) {
    let c = p.c;
    let Some(city) = &st.city else { city_form(c, r(22.0, 20.0, p.w - 44.0, p.h - 40.0), &p.ui, p.ink, w.id, e, hits); return };
    let place = city.name.split(',').next().unwrap_or("");
    let Some(Some(f)) = &e.weather else {
        let s = if e.weather.is_some() { "No forecast right now. Ryuken will try again in 15 minutes.".into() } else { format!("Getting the weather for {place}") };
        c.text(&s, ty(Font::Medium, 17.0).wrap(), r(22.0, 80.0, p.w - 44.0, 90.0), p.ink);
        return;
    };
    let (icon, words) = sky(f.code);
    c.label(&format!("{}°", f.temp.round()), ty(Font::Poster, 62.0), r(22.0, 18.0, 190.0, 62.0), p.ink);
    sky_icon(p, 202.0, 12.0, 1.03, icon);
    c.text(&format!("{words} in {place}, {}° to {}°", f.low.round(), f.high.round()), ty(Font::Medium, 16.0), r(22.0, 92.0, p.w - 44.0, 24.0), p.ink);
    let (lo, hi) = f.hours.iter().fold((f64::MAX, f64::MIN), |a, h| (a.0.min(h.1), a.1.max(h.1)));
    for (i, h) in f.hours.iter().enumerate() {
        let x = 22.0 + i as f32 * (p.w - 44.0 - 26.0) / 5.0;
        let tall = 6.0 + ((h.1 - lo) / (hi - lo).max(1.0)) as f32 * 32.0;
        c.rrect(r(x, 176.0 - tall, 26.0, tall), 6.0, if i == 0 && w.material != Material::Bare { p.ui.accent } else { p.ink }, if i == 0 { 1.0 } else { 0.85 });
        c.label(&format!("{:02}", h.0), ty(Font::Semi, 13.0).center(), r(x - 6.0, 182.0, 38.0, 18.0), p.ink);
    }
}
/// A one-line text box. Returns nothing; clicking it starts an edit.
pub fn input(c: &Canvas, b: Rect, t: Type, ink: u32, owner: u32, field: Field, e: &Env, hint: &str, hits: &mut Hits) {
    let ed = e.edit.as_ref().filter(|x| x.owner == owner && x.field == field);
    match ed {
        Some(x) => {
            let cx = c.g.caret(&t, &x.text, 1e5, x.units()).0;
            let slide = (cx - b.w + 4.0).max(0.0);
            c.clip(b, || { c.label(&x.text, t, r(b.x - slide, b.y, 1e5, b.h), ink); c.rect(r(b.x + cx - slide, b.y + b.h / 2.0 - t.size * 0.6, 2.0, t.size * 1.2), ink, 1.0) });
        }
        None => c.label_a(hint, t, b, ink, 0.6),
    }
    hits.push((b, Act::Edit(field)));
}
pub fn city_form(c: &Canvas, b: Rect, ui: &Ui, ink: u32, owner: u32, e: &Env, hits: &mut Hits) {
    let results = e.finder.found.len().min(3) as f32;
    let tall = 26.0 + 42.0 + if results > 0.0 { results * 24.0 + 8.0 } else if e.finder.note.is_empty() { 0.0 } else { 44.0 };
    let y = b.y + if owner == 0 { 0.0 } else { ((b.h - tall) / 2.0).max(0.0) };
    c.label("Your city", ty(Font::Semi, 17.0), r(b.x, y, b.w, 20.0), ink);
    let row = r(b.x, y + 28.0, b.w, 40.0);
    c.frame(r(row.x + 1.0, row.y + 1.0, row.w - 74.0, 38.0), 10.0, ink, 2.0);
    let field = r(row.x + 14.0, row.y, row.w - 100.0, 40.0);
    input(c, field, ty(Font::Medium, 16.0), ink, owner, Field::City, e, "Lisbon", hits);
    let go = r(row.right() - 66.0, row.y, 66.0, 40.0);
    c.rrect(go, 10.0, ui.accent, 1.0);
    c.label("Find", ty(Font::Semi, 16.0).center(), go, ui.on_accent);
    hits.push((go, Act::FindCity));
    let y = row.bottom() + 8.0;
    if results == 0.0 && !e.finder.note.is_empty() { c.text(&e.finder.note, ty(Font::Medium, 14.0).wrap(), r(b.x, y, b.w, 40.0), ink); }
    for (i, city) in e.finder.found.iter().take(3).enumerate() { let q = r(b.x, y + i as f32 * 24.0, b.w, 24.0); c.label(&city.name, ty(Font::Semi, 14.0).under(), q, ink); hits.push((q, Act::PickCity(city.clone()))) }
}
fn system(p: &Pen, s: Option<[f32; 3]>) {
    let c = p.c;
    let cw = (p.w - 36.0 - 24.0) / 3.0;
    for (i, name) in ["Processor", "Memory", "Disk"].iter().enumerate() {
        let v = s.map_or(0.0, |s| s[i]);
        let b = r(18.0 + i as f32 * (cw + 12.0), 18.0, cw, p.h - 36.0 - 26.0);
        c.rrect(b, 12.0, p.ink, 0.18);
        let level = b.h * (1.0 - v.max(0.04));
        let num = s.map_or("–".into(), |_| ((v * 100.0).round() as i32).to_string());
        let t = ty(Font::Poster, 30.0).center();
        let n = r(b.x, b.bottom() - 48.0, b.w, 40.0);
        c.label(&num, t, n, p.ink);
        // The number changes colour where the level crosses it, so it always reads.
        c.clip(r(b.x, b.y + level, b.w, b.h - level), || { c.rrect(b, 12.0, if v > 0.9 { p.ink } else { p.ui.accent }, 1.0); c.label(&num, t, n, if v > 0.9 { p.bg } else { p.ui.on_accent }) });
        c.label(name, ty(Font::Semi, 14.0).center(), r(b.x - 6.0, b.bottom() + 8.0, b.w + 12.0, 18.0), p.ink);
    }
}
fn media(p: &Pen, e: &Env, hits: &mut Hits) {
    let (c, s) = (p.c, e.song.as_ref());
    let seed = s.map_or("quiet", |s| &s.title).chars().fold(7u32, |a, c| a.wrapping_mul(31).wrapping_add(c as u32));
    c.at(65.0, 65.0, e.spin, 1.02, 1.02, || {
        c.circle(0.0, 0.0, 50.0, p.ink);
        for (i, q) in [44.0, 38.0, 32.0, 26.0].into_iter().enumerate() {
            let (col, w) = (if (seed >> i) & 1 == 1 { p.ui.accent } else { p.bg }, 1.0 + ((seed >> (i * 3)) % 4) as f32);
            let mut a = Path::new();
            let start = ((seed >> (i * 2)) % 6) as f32;
            for k in 0..3 { let from = start + k as f32 * 2.09; a.arc(0.0, 0.0, q, from, from + 0.8 + ((seed >> (i + k)) % 9) as f32 * 0.12, false); }
            c.stroke(&a, col, w);
        }
        c.circle(0.0, 0.0, 17.0, p.ui.accent);
        c.circle(0.0, 0.0, 4.0, p.bg);
    });
    let (x, w) = (134.0, p.w - 134.0 - 18.0);
    c.label(s.map_or("Nothing playing", |s| &s.title), ty(Font::Bold, 20.0), r(x, 18.0, w, 26.0), p.ink);
    c.label(s.map_or("Start a song in any app", |s| &s.artist), ty(Font::Medium, 16.0), r(x, 44.0, w, 22.0), p.ink);
    let playing = s.is_some_and(|s| s.playing);
    c.fade(if s.is_some() { 1.0 } else { 0.4 }, || for i in 0..3u8 {
        let b = r(x - 8.0 + i as f32 * 42.0, 76.0, 36.0, 34.0);
        c.at(b.x + 6.0, b.y + 5.0, 0.0, 1.0, 1.0, || match (i, playing) {
            (0, _) => { c.fill(&Path::poly(&[(19.0, 5.0), (19.0, 19.0), (9.0, 12.0)]), p.ink); c.rect(r(5.0, 5.0, 3.0, 14.0), p.ink, 1.0) }
            (1, true) => for x in [6.5, 13.5] { c.rect(r(x, 5.0, 4.0, 14.0), p.ink, 1.0) },
            (1, false) => c.fill(&Path::poly(&[(7.0, 4.5), (7.0, 19.5), (19.5, 12.0)]), p.ink),
            _ => { c.fill(&Path::poly(&[(5.0, 5.0), (5.0, 19.0), (15.0, 12.0)]), p.ink); c.rect(r(16.0, 5.0, 3.0, 14.0), p.ink, 1.0) }
        });
        if s.is_some() { hits.push((b, Act::Press(i))) }
    });
}
pub fn press(i: u8) -> Press { match i { 0 => Press::Prev, 1 => Press::Toggle, _ => Press::Next } }
fn sound(p: &Pen, e: &Env) {
    let step = (p.w - 36.0 + 5.0) / BANDS as f32;
    let tall = p.h - 28.0;
    for (i, v) in e.levels.iter().enumerate() {
        let h = (v * tall).max(step - 5.0);
        p.c.rrect(r(18.0 + i as f32 * step, (p.h - h) / 2.0, step - 5.0, h), 4.0, if i % 6 == 3 && p.bg != p.ui.bg { p.ui.accent } else { p.ink }, 1.0);
    }
}
pub const NOTE: Type = ty(Font::Medium, 23.0).wrap().lead(29.0);
fn note(p: &Pen, w: &Widget, e: &Env, hits: &mut Hits) {
    let (c, b) = (p.c, r(22.0, 18.0, p.w - 44.0, p.h - 36.0));
    let ed = e.edit.as_ref().filter(|x| x.owner == w.id && x.field == Field::Note);
    let text = ed.map_or(&w.options.text, |x| &x.text);
    if text.is_empty() && ed.is_none() { c.text_a("Write something down", NOTE, b, p.ink, 0.6); }
    let caret = ed.map(|x| c.g.caret(&NOTE, text, b.w, x.units()));
    let up = caret.map_or(0.0, |q| (q.1 + 29.0 - b.h).max(0.0));
    c.clip(b, || { c.text(text, NOTE, r(b.x, b.y - up, b.w, b.h + up), p.ink); if let Some(q) = caret { c.rect(r(b.x + q.0, b.y - up + q.1 + 2.0, 2.0, 25.0), p.ink, 1.0) } });
    hits.push((r(0.0, 0.0, p.w, p.h).inset(14.0), Act::Edit(Field::Note)));
}
pub const ROWS: usize = 4;
fn tasks(p: &Pen, w: &Widget, e: &Env, hits: &mut Hits) {
    let (c, all) = (p.c, &w.options.tasks);
    let left = all.iter().filter(|t| !t.done).count();
    let (num, big) = (left.to_string(), ty(Font::Poster, 44.0));
    c.label(&num, big, r(20.0, 18.0, 90.0, 42.0), p.ink);
    let x = 29.0 + c.g.measure(&big, &num, 200.0).0;
    c.label(if left == 1 { "thing left" } else { "things left" }, ty(Font::Semi, 17.0), r(x, 32.0, 120.0, 30.0), p.ink);
    if left < all.len() { let b = r(p.w - 20.0 - 76.0, 32.0, 76.0, 30.0); c.label("Clear done", ty(Font::Semi, 13.0).right().under(), b, p.ink); hits.push((b, Act::ClearDone)) }
    let from = e.scroll.get(&w.id).copied().unwrap_or(0).min(all.len().saturating_sub(ROWS));
    for (row, (i, t)) in all.iter().enumerate().skip(from).take(ROWS).enumerate() {
        let b = r(20.0, 74.0 + row as f32 * 40.0, p.w - 40.0, 40.0);
        let box_ = r(b.x, b.y + 9.0, 22.0, 22.0);
        if t.done { c.rrect(box_, 6.0, p.ui.accent, 1.0); let mut k = Path::new(); k.m(box_.x + 5.5, box_.y + 11.5).l(box_.x + 9.5, box_.y + 15.5).l(box_.x + 16.5, box_.y + 6.5); c.stroke(&k, p.ui.on_accent, 2.6) } else { c.frame(box_.inset(1.0), 5.0, p.ink, 2.0) }
        let t0 = ty(Font::Medium, 16.0);
        c.label_a(&t.text, if t.done { t0.strike() } else { t0 }, r(b.x + 32.0, b.y, b.w - 32.0, b.h), p.ink, if t.done { 0.6 } else { 1.0 });
        hits.push((b, Act::Toggle(i)));
    }
    // A thin rail says there is more to scroll to.
    if all.len() > ROWS { let (n, k) = (all.len() as f32, 156.0 / all.len() as f32); c.rrect(r(p.w - 11.0, 76.0 + from as f32 * k, 4.0, 156.0 * ROWS as f32 / n), 2.0, p.ink, 0.5) }
    c.rect(r(20.0, 246.0, p.w - 40.0, 2.0), p.ink, 1.0);
    input(c, r(22.0, 252.0, p.w - 44.0, 38.0), ty(Font::Medium, 16.0), p.ink, w.id, Field::Task, e, "Add a task", hits);
}
fn focus(p: &Pen, w: &Widget, e: &Env, hits: &mut Hits) {
    let (c, total) = (p.c, w.options.minutes.max(1) as f32 * 60.0);
    let t = e.timers.get(&w.id);
    let left = t.map_or(total, |t| t.left()).min(total);
    let (running, fresh, done) = (t.is_some_and(|t| t.end.is_some()) && left > 0.0, t.is_none(), left <= 0.0);
    let whole = r(0.0, 0.0, p.w, p.h);
    let fill = left / total * p.h;
    let draw = |ink: u32, hits: Option<&mut Hits>| {
        let secs = left.ceil() as u32;
        c.label(&if done { "Done".into() } else { format!("{}:{:02}", secs / 60, secs % 60) }, ty(Font::Poster, 52.0).center(), r(0.0, 66.0, p.w, 60.0), ink);
        let mut row: Vec<(&str, f32, Act)> = vec![];
        if fresh { row.push(("−5", 46.0, Act::Minutes(-5))) }
        if !done { row.push(if running { ("Pause", 72.0, Act::StartStop) } else if fresh { ("Start", 66.0, Act::StartStop) } else { ("Resume", 82.0, Act::StartStop) }) }
        if fresh { row.push(("+5", 46.0, Act::Minutes(5))) } else { row.push(("Reset", 68.0, Act::Reset)) }
        let wide: f32 = row.iter().map(|x| x.1 + 6.0).sum::<f32>() - 6.0;
        let mut x = (p.w - wide) / 2.0;
        let mut out = vec![];
        for (s, w, a) in row { let b = r(x, 142.0, w, 36.0); c.frame(b.inset(1.0), 17.0, ink, 2.0); c.label(s, ty(Font::Semi, 16.0).center(), b, ink); out.push((b, a)); x += w + 6.0 }
        if let Some(h) = hits { h.extend(out) }
    };
    draw(p.ink, Some(hits));
    if fill < p.h { c.clip(r(0.0, fill, p.w, p.h - fill), || { c.rrect(whole, 20.0, p.ui.accent, 1.0); draw(p.ui.on_accent, None) }) }
}
fn photo(p: &Pen, w: &Widget, hits: &mut Hits) {
    let c = p.c;
    if let Some(img) = w.options.photo.as_ref().and_then(|f| c.g.image(f, 900)) { let b = r(12.0, 12.0, p.w - 24.0, p.h - 52.0); c.round_clip(b, 8.0, || c.cover(&img, b, 1.0)); return }
    let b = r(12.0, 12.0, p.w - 24.0, p.h - 24.0);
    c.frame(b.inset(1.0), 9.0, p.ink, 2.0);
    c.label(if w.options.photo.is_some() { "Photo not found" } else { "Choose a photo" }, ty(Font::Semi, 16.0).center(), b, p.ink);
    hits.push((b, Act::Photo));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn typing_keeps_the_caret_on_whole_letters() {
        let mut e = Edit { owner: 1, field: Field::Note, text: String::new(), caret: 0 };
        for s in ["a", "é", "龍", "🐉"] { e.insert(s) }
        e.step(false); e.backspace(); assert_eq!(e.text, "aé🐉");
        e.delete(); assert_eq!(e.text, "aé"); assert_eq!(e.units(), 2);
        e.backspace(); e.backspace(); e.backspace(); assert_eq!((e.text.as_str(), e.caret), ("", 0));
        e.insert("🐉b"); e.set_units(2); assert_eq!(e.caret, 4);
    }
}
