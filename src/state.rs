//! Everything the user has chosen, and how it is kept on disk.
use crate::scenes::defs::{Scene, Ui, Variant, SCENES};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Clock, Calendar, Weather, System, Media, Sound, Note, Tasks, Focus, Photo }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Material { Solid, Contrast, Bare }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Face { #[default] Poster, Dial, Words, Pixel }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rotate { #[default] Never, Hour, Day }
/// How much of the machine the wallpaper may use.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion { Still, Light, #[default] Balanced, Smooth }
impl Motion {
    pub fn fps(self) -> f32 { match self { Motion::Still => 0.0, Motion::Light => 15.0, Motion::Balanced => 30.0, Motion::Smooth => 60.0 } }
}

pub struct KindInfo { pub kind: Kind, pub name: &'static str, pub about: &'static str, pub w: f32, pub h: f32, pub material: Material }
const fn k(kind: Kind, name: &'static str, about: &'static str, w: f32, h: f32, material: Material) -> KindInfo { KindInfo { kind, name, about, w, h, material } }
pub static KINDS: [KindInfo; 10] = [
    k(Kind::Clock, "Clock", "Four faces, from poster to pixel", 400.0, 300.0, Material::Bare),
    k(Kind::Calendar, "Calendar", "This month at a glance", 280.0, 300.0, Material::Solid),
    k(Kind::Weather, "Weather", "Now and the next hours", 300.0, 220.0, Material::Solid),
    k(Kind::System, "System", "Processor, memory and disk", 300.0, 190.0, Material::Contrast),
    k(Kind::Media, "Now playing", "Whatever Windows is playing", 360.0, 130.0, Material::Solid),
    k(Kind::Sound, "Sound", "Moves with your speakers", 460.0, 150.0, Material::Bare),
    k(Kind::Note, "Note", "Click it and type", 260.0, 240.0, Material::Solid),
    k(Kind::Tasks, "Tasks", "A short list for today", 280.0, 300.0, Material::Solid),
    k(Kind::Focus, "Focus", "A timer that fills up", 220.0, 240.0, Material::Contrast),
    k(Kind::Photo, "Photo", "One picture you like", 240.0, 300.0, Material::Solid),
];
impl Kind { pub fn info(self) -> &'static KindInfo { KINDS.iter().find(|i| i.kind == self).unwrap() } }

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Task { pub text: String, pub done: bool }

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Options { pub face: Face, pub text: String, pub tasks: Vec<Task>, pub minutes: u32, pub photo: Option<String> }

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Widget {
    #[serde(default)]
    pub id: u32,
    pub kind: Kind,
    /// Position as a fraction of the free space, so layouts survive any screen size.
    pub fx: f32,
    pub fy: f32,
    pub scale: f32,
    pub material: Material,
    #[serde(default)]
    pub options: Options,
}
pub const MARGIN: f32 = 28.0;
impl Widget {
    pub fn new(id: u32, kind: Kind, fx: f32, fy: f32) -> Self {
        Widget { id, kind, fx, fy, scale: 1.0, material: kind.info().material, options: Options { minutes: 25, ..Default::default() } }
    }
    pub fn is_dial(&self) -> bool { self.kind == Kind::Clock && self.options.face == Face::Dial }
    pub fn size(&self) -> (f32, f32) { let i = self.kind.info(); (if self.is_dial() { i.h } else { i.w }, i.h) }
    /// Free space left over on a desktop of this size, never zero.
    pub fn room(&self, w: f32, h: f32) -> (f32, f32) {
        let (a, b) = self.size();
        ((w - MARGIN * 2.0 - a * self.scale).max(1.0), (h - MARGIN * 2.0 - b * self.scale).max(1.0))
    }
    pub fn origin(&self, w: f32, h: f32) -> (f32, f32) { let r = self.room(w, h); (MARGIN + self.fx * r.0, MARGIN + self.fy * r.1) }
    pub fn tidy(&mut self) {
        let n = |v: f32, a: f32, b: f32, d: f32| if v.is_finite() { v.clamp(a, b) } else { d };
        self.fx = n(self.fx, 0.0, 1.0, 0.5);
        self.fy = n(self.fy, 0.0, 1.0, 0.5);
        self.scale = n(self.scale, 0.6, 2.0, 1.0);
        self.options.minutes = self.options.minutes.clamp(5, 120);
    }
}
/// Edges and the centre line are sticky; everywhere else is free.
pub fn snap(f: f32, space: f32) -> f32 {
    let c = f.clamp(0.0, 1.0);
    [0.0, 0.5, 1.0].into_iter().find(|s| (c - s).abs() * space < 12.0).unwrap_or(c)
}
/// Widgets are drawn for a 1500 by 850 desktop and scaled to fit others.
pub fn layout_zoom(w: f32, h: f32, dpi: f32) -> f32 { (w / 1500.0).min(h / 850.0).clamp(0.55, 1.6 * dpi.max(1.0)) }

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct City { pub name: String, pub lat: f64, pub lon: f64 }

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub scene: String,
    pub variants: HashMap<String, usize>,
    pub params: HashMap<String, [f32; 3]>,
    pub custom: Option<String>,
    pub widgets: Vec<Widget>,
    pub wallpaper_on: bool,
    pub widgets_on: bool,
    pub locked: bool,
    pub paused: bool,
    pub motion: Motion,
    pub pause_covered: bool,
    pub pause_battery: bool,
    pub autostart: bool,
    pub rotate: Rotate,
    pub clock24: bool,
    pub fahrenheit: bool,
    pub city: Option<City>,
}
impl Default for State {
    fn default() -> Self {
        let mut s = State {
            scene: "ryu".into(), variants: HashMap::new(), params: HashMap::new(), custom: None, widgets: vec![],
            wallpaper_on: true, widgets_on: true, locked: false, paused: false, motion: Motion::Balanced, pause_covered: true, pause_battery: true,
            autostart: false, rotate: Rotate::Never, clock24: true, fahrenheit: false, city: None,
        };
        s.use_look(&SCENES[0]);
        s
    }
}
pub const CUSTOM: &str = "custom";

pub fn scene(id: &str) -> Option<&'static Scene> { SCENES.iter().find(|s| s.id == id) }

impl State {
    pub fn next_id(&self) -> u32 { self.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1 }
    pub fn variant(&self, s: &'static Scene) -> &'static Variant { s.variants.get(self.variants.get(s.id).copied().unwrap_or(0)).unwrap_or(&s.variants[0]) }
    pub fn scene_params(&self, s: &Scene) -> [f32; 3] { self.params.get(s.id).copied().unwrap_or(s.params.map(|p| p.1)) }
    /// A file of the user's own has no palette, so it borrows a neutral one.
    pub fn ui_for(&self, id: &str) -> Ui {
        match scene(id) { Some(s) => self.variant(s).ui, None => Ui { bare: 0xffffff, ..SCENES[2].variants[2].ui } }
    }
    pub fn ui(&self) -> Ui { self.ui_for(&self.scene) }
    pub fn use_look(&mut self, s: &Scene) {
        self.widgets = s.look.iter().enumerate().map(|(i, l)| {
            let mut w = Widget::new(i as u32 + 1, l.kind, l.fx, l.fy);
            w.scale = l.scale;
            w.options.face = l.face;
            if let Some(m) = l.material { w.material = m }
            if l.kind == Kind::Tasks { w.options.tasks = [("Pick a scene", true), ("Drag a widget somewhere", false), ("Hide the desktop icons", false)].map(|(t, done)| Task { text: t.into(), done }).into() }
            if l.kind == Kind::Note { w.options.text = "Click the water.".into() }
            w
        }).collect();
    }
    /// Add a widget where it covers nothing, on a desktop of this size. The right side fills first: icons live on the left.
    pub fn add(&mut self, kind: Kind, w: f32, h: f32) -> u32 {
        let id = self.next_id();
        let mut n = Widget::new(id, kind, 0.5, 0.5);
        let free = |n: &Widget| { let ((l, t), (a, b)) = (n.origin(w, h), n.size()); self.widgets.iter().all(|x| { let ((p, q), (c, d)) = (x.origin(w, h), x.size()); l >= p + c * x.scale + 12.0 || p >= l + a + 12.0 || t >= q + d * x.scale + 12.0 || q >= t + b + 12.0 }) };
        'spot: for x in (2..=20).rev() { for y in 0..=20 { (n.fx, n.fy) = (x as f32 / 20.0, y as f32 / 20.0); if free(&n) { break 'spot } } }
        if !free(&n) { (n.fx, n.fy) = (0.3 + (id % 4) as f32 * 0.13, 0.3 + (id % 3) as f32 * 0.17) }
        self.widgets.push(n);
        self.widgets_on = true;
        id
    }
    pub fn next_scene(&mut self) {
        let i = SCENES.iter().position(|s| s.id == self.scene).map_or(0, |i| (i + 1) % SCENES.len());
        self.scene = SCENES[i].id.into();
    }
    /// Read a saved file, dropping what this version cannot use rather than losing the rest.
    pub fn parse(text: &str) -> State {
        let Ok(serde_json::Value::Object(saved)) = serde_json::from_str(text) else { return State::default() };
        let mut all = serde_json::to_value(State::default()).unwrap();
        for (key, v) in saved {
            let old = all.get(&key).cloned();
            if old.is_none() { continue }
            if key == "widgets" {
                all[&key] = v.as_array().map(|a| a.iter().filter(|w| serde_json::from_value::<Widget>((*w).clone()).is_ok()).cloned().collect()).unwrap_or_else(|| old.unwrap());
                continue;
            }
            all[&key] = v;
            if serde_json::from_value::<State>(all.clone()).is_err() { all[&key] = old.unwrap() }
        }
        let mut s: State = serde_json::from_value(all).unwrap_or_default();
        if scene(&s.scene).is_none() && !(s.scene == CUSTOM && s.custom.is_some()) { s.scene = "ryu".into() }
        for p in s.params.values_mut() { for v in p.iter_mut() { *v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.5 } } }
        for (i, w) in s.widgets.iter_mut().enumerate() { w.id = i as u32 + 1; w.tidy() }
        s
    }
    pub fn folder() -> PathBuf { std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Ryuken") }
    pub fn load() -> State { std::fs::read_to_string(Self::folder().join("settings.json")).map(|t| Self::parse(&t)).unwrap_or_default() }
    pub fn save(&self) -> std::io::Result<()> {
        let dir = Self::folder();
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join("settings.tmp"), serde_json::to_string_pretty(self)?)?;
        std::fs::rename(dir.join("settings.tmp"), dir.join("settings.json"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lum(h: u32) -> f32 {
        let c = |s: u32| { let v = ((h >> s) & 255) as f32 / 255.0; if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
        0.2126 * c(16) + 0.7152 * c(8) + 0.0722 * c(0)
    }
    fn contrast(a: u32, b: u32) -> f32 { let (x, y) = (lum(a), lum(b)); (x.max(y) + 0.05) / (x.min(y) + 0.05) }

    #[test] fn survives_a_broken_file() { for t in ["", "4", "{", "[]", r#"{"scene":"nope","widgets":3,"motion":"warp"}"#] { assert_eq!(State::parse(t), State::default(), "{t}") } }
    #[test] fn round_trips() { let s = State::default(); assert_eq!(State::parse(&serde_json::to_string(&s).unwrap()), s) }
    #[test] fn keeps_good_widgets_when_one_is_bad() {
        let s = State::parse(r#"{"scene":"koi","widgets":[{"kind":"toaster"},{"kind":"note","fx":9,"fy":-2,"scale":40,"material":"solid","options":{"text":"hi"}}]}"#);
        assert_eq!((s.scene.as_str(), s.widgets.len()), ("koi", 1));
        let w = &s.widgets[0];
        assert_eq!((w.fx, w.fy, w.scale, w.options.text.as_str()), (1.0, 0.0, 2.0, "hi"));
    }
    #[test] fn custom_needs_its_file() { assert_eq!(State::parse(r#"{"scene":"custom"}"#).scene, "ryu") }
    #[test] fn next_visits_every_scene() { let mut s = State::default(); let mut n = 0; loop { s.next_scene(); n += 1; if s.scene == "ryu" { break } } assert_eq!(n, SCENES.len()) }
    #[test] fn text_is_readable_in_every_colourway() {
        for s in &SCENES { for v in &s.variants { let u = v.ui;
            assert!(contrast(u.ink, u.bg) >= 4.5 && contrast(u.ink, u.panel) >= 4.5 && contrast(u.on_accent, u.accent) >= 3.0, "{} {}", s.name, v.name) } }
    }
    #[test] fn new_widgets_find_a_free_spot() {
        let mut s = State::default(); s.widgets.clear();
        for k in [Kind::Clock, Kind::Weather, Kind::Note, Kind::System] { s.add(k, 1500.0, 850.0); }
        for (i, a) in s.widgets.iter().enumerate() { for b in &s.widgets[i + 1..] { let ((l, t), (p, q)) = (a.origin(1500.0, 850.0), b.origin(1500.0, 850.0)); let ((w, h), (c, d)) = (a.size(), b.size()); assert!(l >= p + c || p >= l + w || t >= q + d || q >= t + h) } }
    }
    #[test] fn looks_never_overlap() {
        for (sw, sh, dpi) in [(1024.0, 728.0, 1.0), (1366.0, 728.0, 1.0), (1920.0, 1032.0, 1.0), (3840.0, 2090.0, 1.5)] {
            let z = layout_zoom(sw, sh, dpi); let (w, h) = (sw / z, sh / z);
            for s in &SCENES {
                let mut st = State::default(); st.use_look(s);
                let b: Vec<_> = st.widgets.iter().map(|x| { let (l, t) = x.origin(w, h); let (a, c) = x.size(); (x.kind, l, t, l + a * x.scale, t + c * x.scale) }).collect();
                for (i, p) in b.iter().enumerate() { for q in &b[i + 1..] { assert!(p.1 >= q.3 || q.1 >= p.3 || p.2 >= q.4 || q.2 >= p.4, "{} at {sw}: {:?} on {:?}", s.name, p.0, q.0) } }
            }
        }
    }
}
