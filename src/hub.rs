//! The control window. It is drawn afresh from the settings each time something changes, and freed when closed.
use crate::{app::{make_window, HubClean as Clean}, feeds::BANDS, gfx::*, scenes::{chain::mix, defs::{Scene, Ui, SCENES}, Live}, state::*, system::{self, Screen}, video::is_video, wall::swap_chain, widgets::{self, *}};
use std::{collections::HashMap, f32::consts::PI, path::Path as FsPath, time::{Duration, Instant}};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Dwm::*, Dxgi::{Common::*, *}}, UI::{Controls::MARGINS, WindowsAndMessaging::*}}};

pub enum Cmd { Set(Box<dyn FnOnce(&mut State)>), Offer(String, Box<dyn FnOnce(&mut State)>), PickWallpaper, PickPhoto(u32), Clean(Clean), Act(Act), Bar(u8) }
#[derive(Clone, Copy, PartialEq)]
pub enum Key { Tab(bool), Go, Left, Right, Up, Down, Delete }
#[derive(Clone, Copy, PartialEq)]
enum Tab { Scenes, Widgets, Desktop, Settings }
const TABS: [(Tab, &str); 4] = [(Tab::Scenes, "Scenes"), (Tab::Widgets, "Widgets"), (Tab::Desktop, "Desktop"), (Tab::Settings, "Settings")];
const PANELS: usize = SCENES.len() + 1;

/// Pointer, keyboard and what they are holding, kept between frames.
#[derive(Default)]
pub struct Mem { pub mouse: (f32, f32), pub down: bool, pub pressed: bool, pub released: bool, pub double: bool, pub wheel: f32, pub key: Option<Key>, /** Show where the keyboard is. */ pub ring: bool, active: u64, focus: u64, order: Vec<u64>, hand: bool, scroll: f32, grab: Option<(u32, f32, f32, f32, f32)> }
impl Mem { pub fn cursor(&self) -> PCWSTR { if self.hand { IDC_HAND } else { IDC_ARROW } } }

pub struct Hub { pub hwnd: HWND, scale: f32, chain: IDXGISwapChain1, target: Option<Target>, size: (u32, u32), pub mem: Mem, tab: Tab, open: usize, opened: Instant, flex: [f32; PANELS], stills: HashMap<&'static str, (String, Target)>, live: Option<(usize, Live, Target)>, skin: Ui, undo: Option<(String, State, Instant)>, pub clean: Clean, sample: Env, sel: Option<u32>, pub dirty: bool, moving: bool, last: Instant }

fn blend(a: &Ui, b: &Ui, t: f32) -> Ui { Ui { bg: mix(a.bg, b.bg, t), panel: mix(a.panel, b.panel, t), ink: mix(a.ink, b.ink, t), accent: mix(a.accent, b.accent, t), on_accent: mix(a.on_accent, b.on_accent, t), bare: mix(a.bare, b.bare, t) } }
fn same(a: &Ui, b: &Ui) -> bool { (a.bg, a.panel, a.ink, a.accent, a.on_accent) == (b.bg, b.panel, b.ink, b.accent, b.on_accent) }
fn id_of(s: &str, n: usize) -> u64 { s.bytes().fold(0xcbf29ce484222325 ^ n as u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) | 1 }

/// One frame's worth of controls.
struct Desk<'a> { c: &'a Canvas<'a>, m: &'a mut Mem, u: Ui, st: &'a State, env: &'a Env, out: Vec<Cmd> }

const HEAD: crate::gfx::Type = ty(Font::Poster, 30.0);
const BODY: crate::gfx::Type = ty(Font::Medium, 17.0).wrap().lead(23.0);
const SEMI: crate::gfx::Type = ty(Font::Semi, 16.0);

impl Desk<'_> {
    /// Track a control. Returns whether the pointer is on it and whether it was just used.
    fn hit(&mut self, id: u64, b: Rect) -> (bool, bool) {
        self.m.order.push(id);
        let over = b.has(self.m.mouse.0, self.m.mouse.1) && (self.m.active == 0 || self.m.active == id);
        if over { self.m.hand = true }
        if over && self.m.pressed { self.m.active = id; self.m.focus = id }
        let used = (over && self.m.released && self.m.active == id) || (self.m.focus == id && self.m.key == Some(Key::Go));
        (over, used)
    }
    fn ring(&self, id: u64, b: Rect, rad: f32) { if self.m.ring && self.m.focus == id { self.c.frame(b.inset(-3.0), rad + 3.0, self.u.accent, 3.0) } }
    fn set(&mut self, f: impl FnOnce(&mut State) + 'static) { self.out.push(Cmd::Set(Box::new(f))) }
    fn button(&mut self, s: &str, b: Rect, main: bool, on: bool) -> bool {
        let id = id_of(s, b.x as usize);
        let (over, used) = if on { self.hit(id, b) } else { (false, false) };
        let (c, u) = (self.c, self.u);
        let ink = if !on { c.rrect(b, 12.0, u.ink, 1.0); u.panel } else if main { c.rrect(b, 12.0, if over { mix(u.accent, u.ink, 0.14) } else { u.accent }, 1.0); u.on_accent } else { if over { c.rrect(b, 12.0, u.ink, 0.1) } c.frame(b.inset(1.0), 11.0, u.ink, 2.0); u.ink };
        c.label(s, ty(Font::Bold, 17.0).center(), b, ink);
        self.ring(id, b, 12.0);
        used
    }
    fn link(&mut self, s: &str, x: f32, y: f32) -> bool {
        let w = self.c.g.measure(&SEMI, s, 400.0).0;
        let b = r(x, y, w + 2.0, 26.0);
        let (id, k) = (id_of(s, y as usize), self.hit(id_of(s, y as usize), b));
        self.c.label(s, SEMI.under(), b, self.u.ink);
        self.ring(id, b, 6.0);
        k.1
    }
    /// Returns the new value while it is being dragged.
    fn slider(&mut self, s: &str, b: Rect, label: f32, v: f32) -> Option<f32> {
        let id = id_of(s, b.y as usize);
        let t = r(b.x + label, b.y, b.w - label, b.h);
        self.hit(id, t.inset(-4.0));
        let (c, u) = (self.c, self.u);
        c.label(s, SEMI, r(b.x, b.y, label - 8.0, b.h), u.ink);
        let mid = b.y + b.h / 2.0;
        c.rrect(r(t.x, mid - 4.0, t.w, 8.0), 4.0, u.ink, 0.24);
        c.rrect(r(t.x, mid - 4.0, t.w * v, 8.0), 4.0, u.ink, 1.0);
        let k = r(t.x + (t.w - 12.0) * v, mid - 12.0, 12.0, 24.0);
        c.rrect(k.inset(-3.0), 6.0, u.bg, 1.0);
        c.rrect(k, 4.0, u.accent, 1.0);
        self.ring(id, k, 4.0);
        let n = if self.m.active == id && self.m.down { ((self.m.mouse.0 - t.x - 6.0) / (t.w - 12.0)).clamp(0.0, 1.0) } else if self.m.focus == id { match self.m.key { Some(Key::Left) => (v - 0.05).max(0.0), Some(Key::Right) => (v + 0.05).min(1.0), _ => v } } else { v };
        (n != v).then_some(n)
    }
    fn switch(&mut self, s: &str, note: &str, b: Rect, on: bool) -> bool {
        let id = id_of(s, b.x as usize);
        let (_, used) = self.hit(id, b);
        let (c, u) = (self.c, self.u);
        let w = b.w - 68.0;
        if note.is_empty() { c.label(s, ty(Font::Semi, 17.0), r(b.x, b.y, w, b.h), u.ink) } else { c.label(s, ty(Font::Semi, 17.0), r(b.x, b.y, w, 24.0), u.ink); c.text(note, ty(Font::Medium, 15.0).wrap().lead(19.0), r(b.x, b.y + 25.0, w, b.h - 25.0), u.ink); }
        let k = r(b.right() - 48.0, if note.is_empty() { b.y + b.h / 2.0 - 14.0 } else { b.y + 2.0 }, 48.0, 28.0);
        c.rrect(k, 9.0, if on { u.accent } else { u.ink }, if on { 1.0 } else { 0.26 });
        c.rrect(r(k.x + if on { 24.0 } else { 4.0 }, k.y + 4.0, 20.0, 20.0), 6.0, if on { u.on_accent } else { u.panel }, 1.0);
        self.ring(id, k, 9.0);
        used
    }
    /// A row of alternatives. Returns the one just picked.
    fn choice(&mut self, s: &str, x: f32, y: f32, inline: bool, names: &[&str], at: usize) -> Option<usize> {
        let (c, u) = (self.c, self.u);
        let lw = if inline { 72.0 } else { 0.0 };
        c.label(s, SEMI, r(x, y, 240.0, if inline { 38.0 } else { 24.0 }), u.ink);
        let y = if inline { y } else { y + 30.0 };
        let wide: Vec<f32> = names.iter().map(|n| c.g.measure(&SEMI, n, 300.0).0 + 22.0).collect();
        c.rrect(r(x + lw, y, wide.iter().sum::<f32>() + 6.0, 38.0), 10.0, u.ink, 0.13);
        let (mut q, mut out) = (x + lw + 3.0, None);
        for (i, (n, w)) in names.iter().zip(wide).enumerate() {
            let (id, b) = (id_of(n, y as usize + x as usize * 7), r(q, y + 3.0, w, 32.0));
            let (over, used) = self.hit(id, b);
            if i == at { c.rrect(b, 8.0, u.panel, 1.0) } else if over { c.rrect(b, 8.0, u.ink, 0.1) }
            c.label(n, SEMI.center(), b, u.ink);
            self.ring(id, b, 8.0);
            if used && i != at { out = Some(i) }
            q += w;
        }
        out
    }
    fn about(&self, name: &str, text: &str, x: f32, y: f32, w: f32) { self.c.label(name, HEAD, r(x, y, w, 34.0), self.u.ink); self.c.text(text, BODY, r(x, y + 42.0, w, 76.0), self.u.ink); }
}

pub fn mark(c: &Canvas, x: f32, y: f32, size: f32, u: &Ui) {
    c.at(x, y, 0.0, size / 48.0, size / 48.0, || {
        c.circle(24.0, 24.0, 23.0, u.accent);
        let mut p = Path::new();
        p.m(35.0, 13.0).c(26.0, 7.0, 12.0, 12.0, 12.0, 20.0).c(12.0, 29.0, 33.0, 24.0, 33.0, 31.0).c(33.0, 36.0, 24.0, 37.0, 16.0, 33.0);
        c.stroke(&p, u.on_accent, 6.4);
        c.fill(&Path::poly(&[(33.0, 6.0), (35.6, 11.2), (41.0, 9.0), (39.6, 14.6), (44.0, 17.8), (37.4, 19.4), (31.2, 15.4)]), u.on_accent);
    })
}

impl Hub {
    pub fn open(g: &Gfx, s: &Screen, st: &State) -> Result<Hub> { unsafe {
        crate::app::warm();
        let (ww, wh) = (s.work.right - s.work.left, s.work.bottom - s.work.top);
        let (w, h) = (((1240.0 * s.dpi) as i32).min(ww - 24), ((800.0 * s.dpi) as i32).min(wh - 24));
        let hwnd = make_window(w!("RyukenHub"), WS_OVERLAPPEDWINDOW, WS_EX_APPWINDOW, s.work.left + (ww - w) / 2, s.work.top + (wh - h) / 2, w, h)?;
        let _ = DwmExtendFrameIntoClientArea(hwnd, &MARGINS { cyTopHeight: 1, ..Default::default() });
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
        let mut hub = Self::build(hwnd, swap_chain(g, hwnd, w as u32, h as u32)?, st);
        hub.clean = system::clean();
        let _ = ShowWindow(hwnd, SW_SHOW);
        Ok(hub)
    } }
    fn build(hwnd: HWND, chain: IDXGISwapChain1, st: &State) -> Hub {
        let open = SCENES.iter().position(|s| s.id == st.scene).unwrap_or(PANELS - 1);
        let now = Instant::now();
        let mut flex = [1.0; PANELS];
        flex[open] = 11.5;
        Hub { hwnd, scale: 1.0, chain, target: None, size: (0, 0), mem: Mem { mouse: (-1.0, -1.0), ..Default::default() }, tab: Tab::Scenes, open, opened: now, flex, stills: HashMap::new(), live: None, skin: st.ui(), undo: None, clean: Clean::default(), sample: sample(), sel: None, dirty: true, moving: false, last: now }
    }
    pub fn unit(&self, x: i32, y: i32) -> (f32, f32) { (x as f32 / self.scale, y as f32 / self.scale) }
    pub fn shows_widgets(&self) -> bool { self.tab == Tab::Widgets }
    pub fn offer(&mut self, text: String, old: State) { self.undo = Some((text, old, Instant::now() + Duration::from_secs(7))); self.dirty = true }
    pub fn due(&self) -> Option<Instant> { if unsafe { IsIconic(self.hwnd) }.as_bool() { None } else if self.dirty { Some(self.last) } else if self.moving { Some(self.last + Duration::from_millis(16)) } else if self.live.is_some() { Some(self.last + Duration::from_millis(33)) } else { self.undo.as_ref().map(|u| u.2) } }

    pub fn frame(&mut self, g: &Gfx, st: &State, env: &Env, desk: (f32, f32)) -> Result<Vec<Cmd>> { unsafe {
        let mut b = RECT::default();
        GetClientRect(self.hwnd, &mut b)?;
        let size = (b.right.max(1) as u32, b.bottom.max(1) as u32);
        if self.size != size || self.target.is_none() {
            self.target = None;
            g.ctx.ClearState();
            g.ctx.Flush();
            self.chain.ResizeBuffers(1, size.0, size.1, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?;
            self.target = Some(g.wrap(self.chain.GetBuffer(0)?)?);
            self.size = size;
        }
        let dpi = windows::Win32::UI::HiDpi::GetDpiForWindow(self.hwnd) as f32 / 96.0;
        // Shrink the whole hub rather than cut it off on a small screen.
        self.scale = dpi.min(size.0 as f32 / 1000.0).min(size.1 as f32 / 640.0);
        let t = self.target.take().unwrap();
        let out = self.paint(g, &t, st, env, desk);
        self.target = Some(t);
        self.chain.Present(0, DXGI_PRESENT(0)).ok()?;
        out
    } }

    fn still_key(st: &State, s: &'static Scene) -> String { format!("{:?}{:?}", st.variants.get(s.id), st.params.get(s.id)) }
    /// Scenes are pictured one per frame, so the window opens at once and fills in.
    fn stills(&mut self, g: &Gfx, st: &State, all: bool) -> Result<bool> {
        let mut order: Vec<usize> = (0..SCENES.len()).collect();
        order.sort_by_key(|i| i.abs_diff(self.open));
        if let Some(i) = SCENES.iter().position(|s| s.id == st.scene) { order.insert(0, i) }
        for i in order {
            let s = &SCENES[i];
            let key = Self::still_key(st, s);
            if self.stills.get(s.id).is_some_and(|x| x.0 == key) { continue }
            let t = match self.stills.remove(s.id) { Some(x) => x.1, None => g.texture(960, 540)? };
            // A scene that cannot be drawn leaves its panel blank; the rest carries on.
            if let Err(e) = Live::new(s).draw(g, &t, st, 0.0) { eprintln!("[scene] {}: {e}", s.id); if all { return Err(e) } }
            self.stills.insert(s.id, (key, t));
            if !all { return Ok(true) }
        }
        Ok(false)
    }

    fn paint(&mut self, g: &Gfx, t: &Target, st: &State, env: &Env, desk: (f32, f32)) -> Result<Vec<Cmd>> {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.05);
        self.last = now;
        self.dirty = false;
        let more = self.stills(g, st, false)?;
        // The hub wears whatever scene is open in front of you.
        let wear = if self.tab != Tab::Scenes { st.ui() } else if self.open < SCENES.len() { st.ui_for(SCENES[self.open].id) } else { st.ui_for(if st.custom.is_some() { CUSTOM } else { &st.scene }) };
        let k = 1.0 - (-dt * 10.0).exp();
        let mut moving = more;
        if !same(&self.skin, &wear) { let next = blend(&self.skin, &wear, k); self.skin = if same(&next, &self.skin) { wear } else { next }; moving = true }
        // Let the panel finish unfolding before the real thing starts moving inside it.
        let want = self.tab == Tab::Scenes && self.open < SCENES.len() && !st.paused && st.motion != Motion::Still && !g.software;
        if !want || self.live.as_ref().is_some_and(|l| l.0 != self.open) { self.live = None }
        if want && self.live.is_none() { if self.opened.elapsed().as_millis() > 450 { self.live = Some((self.open, Live::new(&SCENES[self.open]), g.texture(960, 540)?)) } else { moving = true } }
        if let Some((_, l, t)) = &mut self.live { let _ = l.draw(g, t, st, dt.min(0.034)); }
        if self.undo.as_ref().is_some_and(|u| u.2 <= now) { self.undo = None }

        let z = self.scale;
        let (w, h) = (t.w as f32 / z, t.h as f32 / z);
        let mut mem = std::mem::take(&mut self.mem);
        mem.order.clear();
        mem.hand = false;
        let mut out = vec![];
        let skin = self.skin;
        g.draw(t, Some(rgba(skin.bg, 1.0)), |c| c.at(0.0, 0.0, 0.0, z, z, || {
            let mut d = Desk { c, m: &mut mem, u: skin, st, env, out: vec![] };
            moving |= match self.tab { Tab::Scenes => self.scenes(&mut d, w, h, dt), Tab::Widgets => { self.widgets(&mut d, w, h, desk); false } Tab::Desktop => { self.desktop(&mut d, w, h); false } Tab::Settings => { settings(&mut d, w); false } };
            self.bar(&mut d, w);
            self.toast(&mut d, w, h);
            out = std::mem::take(&mut d.out);
        }))?;
        if let Some(Key::Tab(back)) = mem.key { let n = mem.order.len().max(1); let i = mem.order.iter().position(|x| *x == mem.focus); mem.focus = mem.order.get(match (i, back) { (None, false) => 0, (None, true) => n - 1, (Some(i), false) => (i + 1) % n, (Some(i), true) => (i + n - 1) % n }).copied().unwrap_or(0); moving = true }
        if mem.released { mem.active = 0; mem.grab = None }
        (mem.pressed, mem.released, mem.double, mem.wheel, mem.key) = (false, false, false, 0.0, None);
        self.mem = mem;
        self.moving = moving;
        Ok(out)
    }

    fn bar(&mut self, d: &mut Desk, w: f32) {
        let (c, u) = (d.c, d.u);
        mark(c, 24.0, 14.0, 32.0, &u);
        c.label("Ryuken", ty(Font::Poster, 21.0), r(67.0, 14.0, 110.0, 32.0), u.ink);
        let mut x = 190.0;
        for (t, name) in TABS {
            let tt = ty(Font::Semi, 17.0);
            let b = r(x, 11.0, c.g.measure(&tt, name, 200.0).0 + 28.0, 38.0);
            let id = id_of(name, 1);
            let (over, used) = d.hit(id, b);
            if t == self.tab { c.rrect(b, 10.0, u.ink, 1.0) } else if over { c.rrect(b, 10.0, u.ink, 0.1) }
            c.label(name, tt.center(), b, if t == self.tab { u.panel } else { u.ink });
            d.ring(id, b, 10.0);
            if used && t != self.tab { self.tab = t; self.dirty = true; self.opened = Instant::now(); if t == Tab::Desktop { self.clean = system::clean() } }
            x += b.w + 4.0;
        }
        let paused = d.st.paused;
        let (s, b) = (if paused { "Resume motion" } else { "Pause motion" }, r(w - 144.0 - 150.0, 11.0, 134.0, 38.0));
        let id = id_of("pause", 1);
        let (over, used) = d.hit(id, b);
        if over { c.rrect(b, 10.0, u.ink, 0.1) }
        c.label(s, SEMI.center(), b, u.ink);
        d.ring(id, b, 10.0);
        if used { d.set(|s| s.paused ^= true) }
        for i in 0..3u8 {
            let b = r(w - 144.0 + i as f32 * 48.0, 0.0, 48.0, 60.0);
            let (over, used) = d.hit(id_of("window", i as usize), b);
            let ink = if i == 2 && over { c.rect(b, 0xc42b1c, 1.0); 0xffffff } else { if over { c.rect(b, u.ink, 0.14) } u.ink };
            let (x, y) = (b.x + 18.0, 24.0);
            match i { 0 => c.line(x + 1.0, y + 6.0, x + 11.0, y + 6.0, ink, 1.4), 1 => c.frame(r(x + 1.5, y + 1.5, 9.0, 9.0), 0.0, ink, 1.4), _ => { c.line(x + 1.5, y + 1.5, x + 10.5, y + 10.5, ink, 1.4); c.line(x + 10.5, y + 1.5, x + 1.5, y + 10.5, ink, 1.4) } }
            d.ring(id_of("window", i as usize), b.inset(6.0), 6.0);
            if used { d.out.push(Cmd::Bar(i)) }
        }
        if d.m.pressed && d.m.active == 0 && d.m.mouse.1 < 60.0 { let twice = d.m.double; d.m.down = false; d.out.push(Cmd::Bar(if twice { 1 } else { 9 })) }
    }

    // ---- Scenes: a folding screen. One panel stands open, the rest are folded beside it.

    fn scenes(&mut self, d: &mut Desk, w: f32, h: f32, dt: f32) -> bool {
        let (c, u) = (d.c, d.u);
        let area = r(24.0, 68.0, w - 48.0, h - 68.0 - 178.0);
        let id = id_of("byobu", 0);
        d.m.order.push(id);
        if d.m.focus == id { let go = match d.m.key { Some(Key::Left) => PANELS - 1, Some(Key::Right) => 1, _ => 0 }; if go > 0 { self.unfold((self.open + go) % PANELS) } }
        let total: f32 = self.flex.iter().sum();
        let (mut x, mut over, mut moving) = (area.x, None, false);
        const Z: f32 = 20.0;
        for i in 0..PANELS {
            let b = r(x, area.y, self.flex[i] / total * area.w, area.h);
            x += b.w;
            if b.has(d.m.mouse.0, d.m.mouse.1) && d.m.active == 0 { over = Some(i) }
            let (l, rr) = if i % 2 == 0 { (0.0, Z) } else { (Z, 0.0) };
            let shape = Path::poly(&[(b.x, b.y + l), (b.right() + 0.5, b.y + rr), (b.right() + 0.5, b.bottom() - rr), (b.x, b.bottom() - l)]);
            let on = i == self.open;
            c.clip_path(&shape, || {
                c.rect(b, u.panel, 1.0);
                if let Some(s) = SCENES.get(i) {
                    if let Some((_, t)) = self.stills.get(s.id) { c.cover(&t.bmp, b, 1.0) }
                    if let Some((k, _, t)) = &self.live { if *k == i { c.cover(&t.bmp, b, 1.0) } }
                } else if let Some(img) = d.st.custom.as_ref().filter(|p| !is_video(p)).and_then(|p| c.g.image(p, 1280)) { c.cover(&img, b, 1.0) } else { for k in 0..((b.w + b.h) / 24.0) as i32 { let q = b.x - b.h + k as f32 * 24.0; c.line(q, b.bottom(), q + b.h, b.y, mix(u.panel, u.ink, 0.18), 2.0) } }
                let k = if on { 0.25 } else { 1.0 };
                let stops = if i % 2 == 0 { [(0.0, 0xffffff, 0.12 * k), (0.3, 0, 0.0), (1.0, 0, 0.3 * k)] } else { [(0.0, 0, 0.34 * k), (0.7, 0, 0.0), (1.0, 0xffffff, 0.1 * k)] };
                c.wash(b, (b.x, 0.0), (b.right(), 0.0), &stops);
            });
            let show = 1.0 - ((self.flex[i] - 1.8) / 2.0).clamp(0.0, 1.0);
            if show > 0.0 {
                let name = SCENES.get(i).map_or("Your own", |s| s.name);
                let used = d.st.scene == SCENES.get(i).map_or(CUSTOM, |s| s.id);
                let tt = ty(Font::Poster, 19.0).center();
                let tall = c.g.measure(&tt, name, 400.0).0 + 28.0;
                c.fade(show, || c.at(b.x + b.w / 2.0 + 17.5, b.bottom() - 38.0 - tall, PI / 2.0, 1.0, 1.0, || { let q = r(0.0, 0.0, tall, 35.0); c.rect(q, if used { u.accent } else { u.panel }, 1.0); c.label(name, tt, q, if used { u.on_accent } else { u.ink }) }));
            }
            if on && d.m.ring && d.m.focus == id { c.frame(r(b.x + 8.0, b.y + 28.0, b.w - 16.0, b.h - 56.0), 0.0, u.ink, 6.0); c.frame(r(b.x + 8.0, b.y + 28.0, b.w - 16.0, b.h - 56.0), 0.0, u.panel, 3.0) }
        }
        if let Some(i) = over { if i != self.open { d.m.hand = true } if d.m.pressed { d.m.active = id; d.m.focus = id; self.unfold(i) } }
        let k = 1.0 - (-dt * 11.0).exp();
        for i in 0..PANELS {
            let to = if i == self.open { 11.5 } else if over == Some(i) { 1.6 } else { 1.0 };
            if (self.flex[i] - to).abs() > 0.01 { self.flex[i] += (to - self.flex[i]) * k; moving = true } else { self.flex[i] = to }
        }
        let y = h - 158.0;
        if self.open < SCENES.len() { scene_controls(d, &SCENES[self.open], w, y) } else { own_file(d, w, y) }
        moving
    }
    fn unfold(&mut self, i: usize) { if i != self.open { self.open = i; self.opened = Instant::now(); self.live = None; self.dirty = true } }

    // ---- Widgets: your desktop in miniature, with a tray to add from.

    fn widgets(&mut self, d: &mut Desk, w: f32, h: f32, desk: (f32, f32)) {
        let (c, u) = (d.c, d.u);
        let wide = if w > 1100.0 { 344.0 } else { 186.0 };
        let stage = r(24.0, 68.0, w - wide - 48.0, h - 68.0 - 172.0);
        let z = (stage.w / desk.0).min(stage.h / desk.1);
        let mini = r(stage.x + (stage.w - desk.0 * z) / 2.0, stage.y + (stage.h - desk.1 * z) / 2.0, desk.0 * z, desk.1 * z);
        c.round_clip(mini, 10.0, || {
            c.rect(mini, u.panel, 1.0);
            self.backdrop(d, mini);
            for q in &d.st.widgets { let (x, y) = q.origin(desk.0, desk.1); c.at(mini.x + x * z, mini.y + y * z, 0.0, z * q.scale, z * q.scale, || widgets::paint(c, q, d.st, d.env, &mut vec![])) }
        });
        // Topmost first, as they are stacked.
        for q in d.st.widgets.iter().rev() {
            let ((x, y), (a, b)) = (q.origin(desk.0, desk.1), q.size());
            let box_ = r(mini.x + x * z, mini.y + y * z, a * q.scale * z, b * q.scale * z);
            let id = id_of("placed", q.id as usize);
            let had = d.m.active;
            d.hit(id, box_);
            if had == 0 && d.m.active == id { self.sel = Some(q.id); self.dirty = true; d.m.grab = Some((q.id, d.m.mouse.0, d.m.mouse.1, q.fx, q.fy)) }
            if d.m.focus == id {
                if d.m.ring { self.sel = Some(q.id) }
                let room = q.room(desk.0, desk.1);
                let (n, step) = (q.id, match d.m.key { Some(Key::Left) => (-16.0, 0.0), Some(Key::Right) => (16.0, 0.0), Some(Key::Up) => (0.0, -16.0), Some(Key::Down) => (0.0, 16.0), _ => (0.0, 0.0) });
                if step != (0.0, 0.0) { d.set(move |s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == n) { w.fx += step.0 / room.0; w.fy += step.1 / room.1; w.tidy() }) }
                if d.m.key == Some(Key::Delete) { self.sel = None; remove(d, q) }
            }
            if self.sel == Some(q.id) { c.frame(box_.inset(-6.0), 12.0, u.accent, 3.0) }
        }
        if let Some((n, mx, my, fx, fy)) = d.m.grab {
            let (dx, dy) = ((d.m.mouse.0 - mx) / z, (d.m.mouse.1 - my) / z);
            if d.m.down && dx.hypot(dy) > 4.0 { d.set(move |s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == n) { let r = w.room(desk.0, desk.1); w.fx = snap(fx + dx / r.0, r.0); w.fy = snap(fy + dy / r.1, r.1) }) }
        }
        if d.m.pressed && d.m.active == 0 && mini.has(d.m.mouse.0, d.m.mouse.1) { self.sel = None; self.dirty = true }
        self.tray(d, r(w - wide - 4.0, 60.0, wide, h - 60.0), desk);
        self.inspect(d, w - wide, h - 160.0);
    }
    fn backdrop(&self, d: &Desk, b: Rect) {
        if let Some((_, t)) = SCENES.iter().find(|s| s.id == d.st.scene).and_then(|s| self.stills.get(s.id)) { d.c.cover(&t.bmp, b, 1.0) } else if let Some(i) = d.st.custom.as_ref().filter(|p| !is_video(p)).and_then(|p| d.c.g.image(p, 1280)) { d.c.cover(&i, b, 1.0) } else { d.c.rect(b, mix(d.u.bg, 0, 0.4), 1.0) }
    }
    fn tray(&mut self, d: &mut Desk, b: Rect, desk: (f32, f32)) {
        let (c, u) = (d.c, d.u);
        let cols = if b.w > 300.0 { 2 } else { 1 };
        let (cw, ch) = ((b.w - 20.0) / cols as f32, 148.0);
        let tall = KINDS.len().div_ceil(cols) as f32 * ch + 16.0;
        if b.has(d.m.mouse.0, d.m.mouse.1) { d.m.scroll -= d.m.wheel * 60.0 }
        // Keep whatever the keyboard is on in sight.
        if d.m.ring { if let Some(i) = KINDS.iter().position(|k| id_of(k.name, 77) == d.m.focus) { let y = (i / cols) as f32 * ch; d.m.scroll = d.m.scroll.clamp((y + ch - b.h).max(0.0), y) } }
        d.m.scroll = d.m.scroll.clamp(0.0, (tall - b.h).max(0.0));
        let up = d.m.scroll;
        self.sample.now = d.env.now.clone();
        self.sample.stats = d.env.stats.or(self.sample.stats);
        self.sample.weather = d.env.weather.clone();
        let sample = &self.sample;
        let mut hint: Option<(&str, Rect)> = None;
        c.clip(b, || for (i, k) in KINDS.iter().enumerate() {
            let q = r(b.x + (i % cols) as f32 * cw, b.y + 6.0 + (i / cols) as f32 * ch - up, cw - 6.0, ch - 4.0);
            if q.bottom() < b.y || q.y > b.bottom() { d.m.order.push(id_of(k.name, 77)); continue }
            let id = id_of(k.name, 77);
            let (over, used) = d.hit(id, q);
            if over { c.rrect(q, 14.0, u.ink, 0.12) }
            let z = (132.0 / k.w).min(92.0 / k.h);
            let mut one = Widget::new(9000 + i as u32, k.kind, 0.0, 0.0);
            match k.kind { Kind::Note => one.options.text = "Call the framer about Thursday".into(), Kind::Tasks => one.options.tasks = vec![Task { text: "Water the fern".into(), done: true }, Task { text: "Send the invoice".into(), done: false }], _ => {} }
            let mut plain = State::clone(d.st);
            // Bare widgets sit on the hub here, not on the wallpaper.
            if one.material == Material::Bare { one.material = Material::Solid }
            plain.widgets.clear();
            c.at(q.x + (q.w - k.w * z) / 2.0, q.y + 12.0 + (96.0 - k.h * z) / 2.0, 0.0, z, z, || widgets::paint(c, &one, &plain, sample, &mut vec![]));
            c.label(k.name, SEMI.center(), r(q.x, q.bottom() - 32.0, q.w, 24.0), u.ink);
            d.ring(id, q.inset(3.0), 11.0);
            if over && d.m.active == 0 { hint = Some((k.about, q)) }
            if used { let kind = k.kind; self.sel = Some(d.st.next_id()); d.set(move |s| { s.add(kind, desk.0, desk.1); }) }
        });
        if let Some((s, q)) = hint { let t = ty(Font::Semi, 14.0); let tw = c.g.measure(&t, s, 400.0).0 + 20.0; let p = r((q.x + (q.w - tw) / 2.0).min(b.right() - tw), (q.bottom() - 6.0).min(b.bottom() - 32.0), tw, 28.0); c.rrect(p, 8.0, u.ink, 1.0); c.label(s, t.center(), p, u.panel) }
        if tall > b.h { c.rrect(r(b.right() - 8.0, b.y + up / tall * b.h + 4.0, 4.0, b.h * b.h / tall - 8.0), 2.0, u.ink, 0.4) }
    }
    fn inspect(&mut self, d: &mut Desk, w: f32, y: f32) {
        let end = w - 24.0;
        if let Some(q) = self.sel.and_then(|i| d.st.widgets.iter().find(|q| q.id == i)) {
            let (n, info) = (q.id, q.kind.info());
            let mut x = 24.0;
            d.c.label(info.name, HEAD, r(x, y + 26.0, 230.0, 34.0), d.u.ink);
            if d.link("Remove", x, y + 76.0) { self.sel = None; remove(d, q) }
            x += (d.c.g.measure(&HEAD, info.name, 400.0).0 + 34.0).max(130.0);
            let mut row = y + if q.kind == Kind::Clock && !q.is_dial() || q.kind == Kind::Photo { 22.0 } else { 48.0 };
            if q.kind == Kind::Clock {
                const F: [Face; 4] = [Face::Poster, Face::Dial, Face::Words, Face::Pixel];
                if let Some(i) = d.choice("Face", x, row, true, &["Poster", "Dial", "Words", "Pixel"], F.iter().position(|f| *f == q.options.face).unwrap()) { change(d, n, move |w| w.options.face = F[i]) }
                row += 50.0;
            }
            if q.kind == Kind::Photo { if d.link(if q.options.photo.is_some() { "Change photo" } else { "Choose a photo" }, x, row + 6.0) { d.out.push(Cmd::PickPhoto(n)) } row += 50.0 }
            if !q.is_dial() {
                const M: [Material; 3] = [Material::Solid, Material::Contrast, Material::Bare];
                if let Some(i) = d.choice("Backing", x, row, true, &["Light", "Bold", "None"], M.iter().position(|m| *m == q.material).unwrap()) { change(d, n, move |w| w.material = M[i]) }
            }
            let sx = x + if q.kind == Kind::Clock { 376.0 } else { 290.0 };
            let room = end - 210.0 - sx;
            if room > 120.0 { if let Some(v) = d.slider("Size", r(sx, y + 53.0, room, 28.0), 44.0, (q.scale - 0.6) / 1.4) { change(d, n, move |w| w.scale = ((0.6 + v * 1.4) * 20.0).round() / 20.0) } }
        } else if d.st.widgets.is_empty() { d.about("Nothing here yet", "Add a widget from the tray and it lands on your desktop.", 24.0, y + 26.0, 420.0) }
        else { d.about("Drag to arrange", "Pick a widget to change its look, or add one from the tray.", 24.0, y + 26.0, 420.0) }
        let x = end - 184.0;
        if d.switch("Show widgets", "", r(x, y + 26.0, 184.0, 36.0), d.st.widgets_on) { d.set(|s| s.widgets_on ^= true) }
        if d.switch("Lock in place", "", r(x, y + 70.0, 184.0, 36.0), d.st.locked) { d.set(|s| s.locked ^= true) }
    }

    // ---- Desktop: put the clutter away.

    fn desktop(&mut self, d: &mut Desk, w: f32, h: f32) {
        let (c, u, k) = (d.c, d.u, self.clean);
        let mw = ((w - 112.0) * 0.6).min((h - 120.0) * 1.6);
        let m = r(24.0, 60.0 + (h - 60.0 - mw / 1.6) / 2.0 - 10.0, mw, mw / 1.6);
        c.round_clip(m, 10.0, || {
            self.backdrop(d, m);
            if !k.icons { for i in 0..13 {
                let (x, y) = (m.x + 34.0 + (i / 6) as f32 * 62.0, m.y + m.h * (0.04 + (i % 6) as f32 * 0.142));
                c.rrect(r(x, y, 26.0, 26.0), 6.0, [0xf6c445, 0xf6c445, 0x3d8bfd, 0xffffff, 0x2fa36b][[0, 0, 2, 3, 4, 2, 0, 3, 2, 4, 0, 3, 0][i as usize]], 1.0);
                c.rrect(r(x - 4.0, y + 31.0, 34.0, 5.0), 2.5, 0xffffff, 1.0);
            } }
            if !k.taskbar { let b = r(m.x, m.bottom() - m.h * 0.09, m.w, m.h * 0.09); c.rect(b, if k.dark { 0x1f2229 } else { 0xf3f4f7 }, 1.0); let s = b.h * 0.56; for i in 0..7 { c.rrect(r(m.x + m.w / 2.0 + (i as f32 - 3.5) * s * 1.5, b.y + b.h * 0.22, s, s), 5.0, if i == 0 { 0x2272e8 } else { 0x7c8798 }, 1.0) } }
        });
        let (x, y) = (m.right() + 48.0, (h - 400.0) / 2.0 + 20.0);
        let q = w - x - 40.0;
        let head = ty(Font::Poster, 38.0).wrap().lead(44.0);
        let mut y = y + c.text("Put the clutter away", head, r(x, y, q, 100.0), u.ink) + 12.0;
        y += c.text("These change Windows itself and stay as you leave them. Flip one back any time.", BODY, r(x, y, q, 90.0), u.ink) + 18.0;
        for (i, (s, note, on)) in [("Hide desktop icons", "Your files stay in the Desktop folder.", k.icons), ("Tuck the taskbar away", "It slides back when you touch the bottom edge.", k.taskbar), ("Dark mode", "For Windows and the apps that follow it.", k.dark)].into_iter().enumerate() {
            if d.switch(s, note, r(x, y, q, 62.0), on) { let mut n = k; match i { 0 => n.icons ^= true, 1 => n.taskbar ^= true, _ => n.dark ^= true } d.out.push(Cmd::Clean(n)) }
            y += 72.0;
        }
        let all = k.icons && k.taskbar;
        if d.button(if all { "Bring everything back" } else { "Clear the desktop" }, r(x, y + 4.0, 230.0, 48.0), true, true) { d.out.push(Cmd::Clean(Clean { icons: !all, taskbar: !all, dark: k.dark })) }
    }
    fn toast(&mut self, d: &mut Desk, w: f32, h: f32) {
        let Some((text, old, _)) = &self.undo else { return };
        let t = ty(Font::Semi, 16.0);
        let tw = d.c.g.measure(&t, text, 700.0).0;
        let b = r((w - tw - 104.0) / 2.0, h - if self.tab == Tab::Scenes { 246.0 } else { 68.0 }, tw + 104.0, 48.0);
        d.c.rrect(b, 12.0, d.u.ink, 1.0);
        d.c.label(text, t, r(b.x + 20.0, b.y, tw + 4.0, b.h), d.u.panel);
        let k = r(b.right() - 68.0, b.y + 4.0, 60.0, 40.0);
        let id = id_of("undo", 0);
        let (_, used) = d.hit(id, k);
        d.c.label("Undo", ty(Font::Bold, 16.0).under().center(), k, d.u.panel);
        d.ring(id, k.inset(5.0), 6.0);
        if used { let o = old.clone(); d.set(move |s| { s.scene = o.scene; s.widgets = o.widgets; s.wallpaper_on = o.wallpaper_on; s.widgets_on = o.widgets_on }); self.undo = None; self.dirty = true }
    }
}

fn change(d: &mut Desk, id: u32, f: impl FnOnce(&mut Widget) + 'static) { d.set(move |s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == id) { f(w); w.tidy() }) }
fn remove(d: &mut Desk, w: &Widget) { let id = w.id; d.out.push(Cmd::Offer(format!("{} removed", w.kind.info().name), Box::new(move |s| s.widgets.retain(|w| w.id != id)))) }

fn scene_controls(d: &mut Desk, s: &'static Scene, w: f32, y: f32) {
    let (c, u) = (d.c, d.u);
    let left = ((w - 56.0) * 0.25).max(200.0);
    d.about(s.name, s.about, 28.0, y + 22.0, left);
    let mut x = 28.0 + left + 28.0;
    let chosen = d.st.variants.get(s.id).copied().unwrap_or(0);
    let wide = s.variants.iter().map(|v| c.g.measure(&SEMI, v.name, 300.0).0).fold(0.0, f32::max) + 68.0 + 12.0 + 20.0;
    for (i, v) in s.variants.iter().enumerate() {
        let b = r(x, y + 20.0 + i as f32 * 38.0, wide, 34.0);
        let id = id_of(v.name, 5);
        let (over, used) = d.hit(id, b);
        if i == chosen { c.rrect(b, 10.0, u.panel, 1.0) } else if over { c.rrect(b, 10.0, u.ink, 0.1) }
        c.round_clip(r(b.x + 5.0, b.y + 5.0, 68.0, 24.0), 6.0, || for k in 0..4 { c.rect(r(b.x + 5.0 + k as f32 * 17.0, b.y + 5.0, 17.5, 24.0), v.c[k], 1.0) });
        c.label(v.name, SEMI, r(b.x + 85.0, b.y, wide - 85.0, b.h), u.ink);
        d.ring(id, b, 10.0);
        if used { d.set(move |st| { st.variants.insert(s.id.into(), i); }) }
    }
    x += wide + 32.0;
    let acts = w - 28.0 - 214.0;
    let vals = d.st.scene_params(s);
    for (i, p) in s.params.iter().enumerate() {
        if let Some(v) = d.slider(p.0, r(x, y + 20.0 + i as f32 * 32.0, acts - 36.0 - x, 28.0), 96.0, vals[i]) { d.set(move |st| { let mut a = vals; a[i] = v; st.params.insert(s.id.into(), a); }) }
    }
    if vals != s.params.map(|p| p.1) && d.link("Reset", x, y + 116.0) { d.set(move |st| { st.params.remove(s.id); }) }
    let used = d.st.scene == s.id && d.st.wallpaper_on;
    if d.button(if used { "On your desktop" } else { "Set as wallpaper" }, r(acts, y + 22.0, 214.0, 48.0), true, !used) { d.out.push(Cmd::Offer(format!("{} is your wallpaper", s.name), Box::new(move |st| { st.scene = s.id.into(); st.wallpaper_on = true }))) }
    if d.button("Set with its widgets", r(acts, y + 78.0, 214.0, 48.0), false, true) { d.out.push(Cmd::Offer(format!("{} and its widgets are set", s.name), Box::new(move |st| { st.scene = s.id.into(); st.wallpaper_on = true; st.widgets_on = true; st.use_look(s) }))) }
}
fn own_file(d: &mut Desk, w: f32, y: f32) {
    let name = d.st.custom.as_ref().map(|p| p.rsplit(['\\', '/']).next().unwrap_or(p).to_string());
    d.about("Your own", name.as_deref().unwrap_or("Any picture, or a video that loops."), 28.0, y + 22.0, 520.0);
    let x = w - 28.0 - 224.0;
    let has = name.is_some();
    if has {
        let used = d.st.scene == CUSTOM && d.st.wallpaper_on;
        if d.button(if used { "On your desktop" } else { "Set as wallpaper" }, r(x, y + 22.0, 224.0, 48.0), true, !used) { d.out.push(Cmd::Offer("Your file is the wallpaper".into(), Box::new(|s| { s.scene = CUSTOM.into(); s.wallpaper_on = true }))) }
    }
    if d.button(if has { "Choose another file" } else { "Choose a file" }, r(x, y + if has { 78.0 } else { 50.0 }, 224.0, 48.0), !has, true) { d.out.push(Cmd::PickWallpaper) }
}

fn settings(d: &mut Desk, w: f32) {
    let st = d.st;
    let col = (w - 80.0 - 112.0) / 3.0;
    let x = |i: usize| 40.0 + i as f32 * (col + 56.0);
    let big = ty(Font::Poster, 26.0);
    for (i, s) in ["Wallpaper", "Save power", "Time and weather"].iter().enumerate() { d.c.label(s, big, r(x(i), 96.0, col, 30.0), d.u.ink) }
    if d.switch("Show the wallpaper", "", r(x(0), 146.0, col, 36.0), st.wallpaper_on) { d.set(|s| s.wallpaper_on ^= true) }
    const R: [Rotate; 3] = [Rotate::Never, Rotate::Hour, Rotate::Day];
    if let Some(i) = d.choice("Change scene", x(0), 200.0, false, &["Never", "Every hour", "Every day"], R.iter().position(|r| *r == st.rotate).unwrap()) { d.set(move |s| s.rotate = R[i]) }
    const M: [Motion; 4] = [Motion::Still, Motion::Light, Motion::Balanced, Motion::Smooth];
    if let Some(i) = d.choice("Motion", x(0), 290.0, false, &["Still", "Light", "Balanced", "Smooth"], M.iter().position(|m| *m == st.motion).unwrap()) { d.set(move |s| s.motion = M[i]) }
    let note = match st.motion { Motion::Still => "One picture, no motion. Uses nothing once it is drawn.", Motion::Light => "15 frames a second. Kindest to older PCs and batteries.", Motion::Balanced => "30 frames a second. Eases off by itself if your PC is busy.", Motion::Smooth => "60 frames a second, for a PC with room to spare." };
    d.c.text(note, ty(Font::Medium, 15.0).wrap().lead(19.0), r(x(0), 366.0, col, 60.0), d.u.ink);
    if d.switch("Rest behind full windows", "Motion stops when an app covers the desktop, games included.", r(x(1), 150.0, col, 68.0), st.pause_covered) { d.set(|s| s.pause_covered ^= true) }
    if d.switch("Rest on battery", "", r(x(1), 232.0, col, 36.0), st.pause_battery) { d.set(|s| s.pause_battery ^= true) }
    if d.switch("Start with Windows", "Opens quietly in the tray.", r(x(1), 286.0, col, 50.0), st.autostart) { d.set(|s| s.autostart ^= true) }
    if d.switch("24-hour clock", "", r(x(2), 146.0, col, 36.0), st.clock24) { d.set(|s| s.clock24 ^= true) }
    if let Some(i) = d.choice("Temperature", x(2), 200.0, false, &["Celsius", "Fahrenheit"], st.fahrenheit as usize) { d.set(move |s| s.fahrenheit = i == 1) }
    if let Some(c) = &st.city {
        d.c.label("Your city", SEMI, r(x(2), 290.0, col, 24.0), d.u.ink);
        d.c.label(&c.name, ty(Font::Medium, 17.0), r(x(2), 316.0, col, 26.0), d.u.ink);
        if d.link("Change city", x(2), 346.0) { d.set(|s| s.city = None) }
    } else {
        let mut hits = vec![];
        widgets::city_form(d.c, r(x(2), 290.0, col, 170.0), &d.u, d.u.ink, 0, d.env, &mut hits);
        for (i, (b, a)) in hits.into_iter().enumerate() { let id = id_of("city", i); let used = d.hit(id, b).1; d.ring(id, b, 10.0); if used { d.out.push(Cmd::Act(a)) } }
    }
}

/// What the tray's little widgets show.
fn sample() -> Env { Env { levels: std::array::from_fn(|i| { let x = i as f32 / BANDS as f32; (0.25 + 0.6 * (x * 9.0).sin().abs()) * (1.0 - x * 0.45) }), stats: Some([0.38, 0.62, 0.5]), ..Default::default() } }

/// Draw every scene and every page of the hub to PNG files, without opening a window.
pub fn render_all(dir: &FsPath) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let g = Gfx::new()?;
    eprintln!("[graphics] {} software={}", g.adapter, g.software);
    let mut st = State::default();
    let mut env = Env { now: system::now(), ..sample() };
    env.song = Some(crate::feeds::Song { title: "Plastic Love".into(), artist: "Mariya Takeuchi 竹内まりや".into(), playing: true });
    env.weather = Some(Some(crate::facts::Forecast { temp: 18.4, code: 2, high: 21.0, low: 12.0, hours: vec![(9, 14.0), (11, 17.0), (13, 20.0), (15, 21.0), (17, 19.0), (19, 16.0)] }));
    st.city = Some(City { name: "Lisbon, PT".into(), lat: 0.0, lon: 0.0 });
    let t = g.texture(1920, 1080)?;
    for s in &SCENES {
        let start = Instant::now();
        let mut l = Live::new(s);
        for _ in 0..3 { l.draw(&g, &t, &st, 1.0 / 30.0)? }
        g.read(&t)?;
        eprintln!("[scene] {} {:.1} ms a frame", s.id, start.elapsed().as_secs_f32() * 1000.0 / 3.0);
        st.scene = s.id.into();
        st.use_look(s);
        g.draw(&t, None, |c| for w in &st.widgets { let z = layout_zoom(1920.0, 1032.0, 1.0); let (x, y) = w.origin(1920.0 / z, 1032.0 / z); c.at(x * z, y * z, 0.0, z * w.scale, z * w.scale, || widgets::paint(c, w, &st, &env, &mut vec![])) })?;
        g.save_png(&t, &dir.join(format!("scene-{}.png", s.id)))?;
    }
    let t = g.texture(1240, 800)?;
    st = State { city: st.city, ..Default::default() };
    let hwnd = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WS_POPUP, 0, 0, 64, 64, None, None, None, None)? };
    let mut h = Hub::build(hwnd, swap_chain(&g, hwnd, 64, 64)?, &st);
    h.stills(&g, &st, true)?;
    for (tab, name) in TABS {
        h.tab = tab;
        if tab == Tab::Settings { st.city = None }
        if tab == Tab::Widgets { h.sel = Some(1) }
        for _ in 0..2 { h.paint(&g, &t, &st, &env, (1500.0, 850.0))?; }
        g.save_png(&t, &dir.join(format!("hub-{}.png", name.to_lowercase())))?;
    }
    st.widgets.clear();
    for (i, k) in KINDS.iter().enumerate() { let mut w = Widget::new(i as u32 + 1, k.kind, 0.0, 0.0); w.options.text = "Milk, matches, one very good pear".into(); w.options.tasks = (0..6).map(|i| Task { text: format!("Task number {}", i + 1), done: i < 2 }).collect(); st.widgets.push(w) }
    st.city = Some(City { name: "Lisbon, PT".into(), lat: 0.0, lon: 0.0 });
    let sheet = g.texture(1700, 1000)?;
    for (m, name) in [(Material::Solid, "light"), (Material::Contrast, "bold"), (Material::Bare, "none")] {
        g.draw(&sheet, Some(rgba(st.ui().bg, 1.0)), |c| for (i, w) in st.widgets.iter().enumerate() { let mut w = w.clone(); w.material = m; c.at(20.0 + (i % 4) as f32 * 420.0, 20.0 + (i / 4) as f32 * 325.0, 0.0, 1.0, 1.0, || widgets::paint(c, &w, &st, &env, &mut vec![])) })?;
        g.save_png(&sheet, &dir.join(format!("widgets-{name}.png")))?;
    }
    unsafe { DestroyWindow(hwnd) }
}
