//! One wallpaper window per screen, behind the desktop icons.
use crate::{app::make_window, gfx::*, governor::Governor, scenes::Live, state::*, system::{self, Screen}, video::*};
use std::time::{Duration, Instant};
use windows::{core::*, Win32::{Foundation::*, Graphics::{Direct3D11::*, DirectComposition::*, Dxgi::{Common::*, *}}, UI::WindowsAndMessaging::*}};

enum Show { Live(Live), Video(Video), Picture(String) }
struct Watch { gap: ID3D11Query, from: ID3D11Query, to: ID3D11Query, busy: bool, cpu: f32 }
pub struct Wall { pub hwnd: HWND, pub screen: Screen, chain: IDXGISwapChain1, comp: Option<Comp>, target: Option<Target>, gov: Governor, motion: Motion, show: Show, what: String, watch: Vec<Watch>, pub next: Instant, last: Instant, pub playing: bool, pub dirty: bool, pub drawn: u32 }

/// A swap chain that stretches whatever we draw to the window, so a slow machine can draw fewer pixels.
pub fn swap_chain(g: &Gfx, h: HWND, w: u32, hh: u32) -> Result<IDXGISwapChain1> { unsafe {
    let d = DXGI_SWAP_CHAIN_DESC1 { Width: w.max(1), Height: hh.max(1), Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 1, Scaling: DXGI_SCALING_STRETCH, SwapEffect: DXGI_SWAP_EFFECT_DISCARD, AlphaMode: DXGI_ALPHA_MODE_UNSPECIFIED, ..Default::default() };
    let c = g.dxgi.CreateSwapChainForHwnd(&g.d3d, h, &d, None, None)?;
    let _ = g.dxgi.MakeWindowAssociation(h, DXGI_MWA_NO_ALT_ENTER | DXGI_MWA_NO_WINDOW_CHANGES);
    Ok(c)
} }

/// Windows 11 24H2 composes the desktop without ordinary window surfaces, so there the picture is handed to the compositor directly.
struct Comp { dev: IDCompositionDevice, _target: IDCompositionTarget, pic: IDCompositionVisual }
impl Comp {
    fn new(g: &Gfx, h: HWND, w: u32, hh: u32) -> Result<(Comp, IDXGISwapChain1)> { unsafe {
        let d = DXGI_SWAP_CHAIN_DESC1 { Width: w, Height: hh, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2, Scaling: DXGI_SCALING_STRETCH, SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, AlphaMode: DXGI_ALPHA_MODE_IGNORE, ..Default::default() };
        let chain = g.dxgi.CreateSwapChainForComposition(&g.d3d, &d, None)?;
        let dev: IDCompositionDevice = DCompositionCreateDevice(&g.d3d.cast::<IDXGIDevice>()?)?;
        let target = dev.CreateTargetForHwnd(h, true)?;
        let pic = dev.CreateVisual()?;
        pic.SetContent(&chain)?;
        pic.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR)?;
        target.SetRoot(&pic)?;
        Ok((Comp { dev, _target: target, pic }, chain))
    } }
    /// Stretch the picture over the window.
    fn fit(&self, x: f32, y: f32) -> Result<()> { unsafe { self.pic.SetTransform2(&windows_numerics::Matrix3x2::scale(x, y))?; self.dev.Commit() } }
}

/// Without a graphics card, begin low and climb: the dragon and the pond are shapes and cheap, the rest work out every pixel.
fn start(g: &Gfx, st: &State) -> usize { if !g.software { 0 } else if matches!(st.scene.as_str(), "ryu" | "koi") { 4 } else { 5 } }

impl Wall {
    pub fn new(g: &Gfx, st: &State, screen: Screen) -> Result<Wall> {
        let a = screen.area;
        let hwnd = make_window(w!("RyukenWall"), WS_POPUP, WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, a.left, a.top, a.right - a.left, a.bottom - a.top)?;
        let how = system::attach(hwnd, a);
        eprintln!("[wallpaper] screen {}x{} attached: {how}", a.right - a.left, a.bottom - a.top);
        let (w, h) = Self::size(&screen, st.motion, 1.0);
        let (comp, chain) = match if how == "raised" { Comp::new(g, hwnd, w, h).inspect_err(|e| eprintln!("[wallpaper] {e}")).ok() } else { None } { Some((c, s)) => (Some(c), s), None => (None, swap_chain(g, hwnd, w, h)?) };
        let query = |q| -> Result<ID3D11Query> { let mut o = None; unsafe { g.d3d.CreateQuery(&D3D11_QUERY_DESC { Query: q, MiscFlags: 0 }, Some(&mut o))? }; Ok(o.unwrap()) };
        // Some old drivers cannot time themselves; the processor's clock still counts then.
        let watch = (0..3).map_while(|_| Some(Watch { gap: query(D3D11_QUERY_TIMESTAMP_DISJOINT).ok()?, from: query(D3D11_QUERY_TIMESTAMP).ok()?, to: query(D3D11_QUERY_TIMESTAMP).ok()?, busy: false, cpu: 0.0 })).collect();
        let now = Instant::now();
        let mut x = Wall { hwnd, screen, chain, comp, target: None, gov: Governor::new(st.motion.fps(), start(g, st)), motion: st.motion, show: Show::Picture(String::new()), what: String::new(), watch, next: now, last: now, playing: false, dirty: true, drawn: 0 };
        x.follow(g, st);
        Ok(x)
    }
    /// Pixels to draw: the screen's own, up to a limit, times the governor's share.
    fn size(s: &Screen, m: Motion, share: f32) -> (u32, u32) {
        let (w, h) = ((s.area.right - s.area.left) as f32, (s.area.bottom - s.area.top) as f32);
        let most = match m { Motion::Light => 720.0, Motion::Balanced => 1080.0, _ => 1440.0 };
        let k = (most / w.min(h)).min(1.0) * share;
        (((w * k) as u32).max(64), ((h * k) as u32).max(64))
    }
    /// Catch up with the settings.
    pub fn follow(&mut self, g: &Gfx, st: &State) {
        let what = if st.scene == CUSTOM { st.custom.clone().unwrap_or_default() } else { st.scene.clone() };
        if what != self.what {
            self.show = match scene(&st.scene) {
                Some(s) => Show::Live(Live::new(s)),
                None if is_video(&what) => Video::open(g, &what).map(Show::Video).unwrap_or_else(|e| { eprintln!("[video] {e}"); Show::Picture(String::new()) }),
                None => Show::Picture(what.clone()),
            };
            self.what = what;
            self.gov = Governor::new(st.motion.fps(), start(g, st));
            self.target = None;
        }
        if self.motion != st.motion { self.motion = st.motion; self.gov = Governor::new(st.motion.fps(), start(g, st)); self.target = None }
        self.dirty = true;
    }
    pub fn moves(&self) -> bool { !matches!(self.show, Show::Picture(_)) && !self.gov.still }
    pub fn play(&mut self, on: bool) { if on != self.playing { self.playing = on; let n = Instant::now(); (self.next, self.last) = (n, n); if let Show::Video(v) = &self.show { v.play(on) } } }
    pub fn point(&mut self, x: i32, y: i32, click: bool) {
        let a = self.screen.area;
        if x < a.left || y < a.top || x >= a.right || y >= a.bottom { return }
        if let Show::Live(l) = &mut self.show { let (u, v) = ((x - a.left) as f32 / (a.right - a.left) as f32, (y - a.top) as f32 / (a.bottom - a.top) as f32); l.point(u, v); if click { l.ripple(u, v) } }
    }
    pub fn due(&self) -> Option<Instant> { if self.dirty { Some(self.last) } else if self.playing && self.moves() { Some(self.next) } else { None } }
    pub fn note(&self) -> String { format!("{} frames, {:.0}% size, {:.0} a second{}", self.drawn, self.gov.scale() * 100.0, 1.0 / self.gov.interval(), if self.gov.still { ", still" } else { "" }) }

    pub fn frame(&mut self, g: &Gfx, st: &State) -> Result<()> { unsafe {
        let now = Instant::now();
        let dt = if self.playing { (now - self.last).as_secs_f32().min(0.1) } else { 0.0 };
        self.last = now;
        let gap = Duration::from_secs_f32(self.gov.interval());
        self.next = if self.next + gap > now { self.next + gap } else { now + gap };
        self.dirty = false;
        if self.target.is_none() {
            let (w, h) = if matches!(self.show, Show::Picture(_)) { Self::size(&self.screen, Motion::Smooth, 1.0) } else { Self::size(&self.screen, self.motion, self.gov.scale()) };
            g.ctx.ClearState();
            g.ctx.Flush();
            self.chain.ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?;
            self.target = Some(g.wrap(self.chain.GetBuffer(0)?)?);
            if let Some(c) = &self.comp { let a = self.screen.area; c.fit((a.right - a.left) as f32 / w as f32, (a.bottom - a.top) as f32 / h as f32)? }
        }
        let mut cost = None;
        for q in &mut self.watch { if q.busy {
            let (mut d, mut a, mut b) = (D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default(), 0u64, 0u64);
            let peek = D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32;
            if g.ctx.GetData(&q.gap, Some(&mut d as *mut _ as _), size_of_val(&d) as u32, peek).is_ok() && d.Frequency > 0
                && g.ctx.GetData(&q.from, Some(&mut a as *mut _ as _), 8, peek).is_ok() && g.ctx.GetData(&q.to, Some(&mut b as *mut _ as _), 8, peek).is_ok() {
                q.busy = false;
                if !d.Disjoint.as_bool() && b >= a { cost = Some(((b - a) as f64 / d.Frequency as f64) as f32 + q.cpu) }
            }
        } }
        let t = self.target.as_ref().unwrap();
        let slot = self.watch.iter().position(|q| !q.busy);
        if let Some(i) = slot { g.ctx.Begin(&self.watch[i].gap); g.ctx.End(&self.watch[i].from) }
        let fresh = match &mut self.show {
            Show::Live(l) => { l.draw(g, t, st, dt)?; true }
            Show::Video(v) => { let ok = v.frame(t); if !ok && self.drawn == 0 { g.draw(t, Some(rgba(0, 1.0)), |_| {})? } ok }
            Show::Picture(p) => { let img = g.image(p, 2560); let ui = st.ui(); g.draw(t, Some(rgba(ui.bg, 1.0)), |c| if let Some(i) = &img { c.cover(i, r(0.0, 0.0, t.w as f32, t.h as f32), 1.0) })?; true }
        };
        if let Some(i) = slot { g.ctx.End(&self.watch[i].to); g.ctx.End(&self.watch[i].gap) }
        if fresh || self.drawn == 0 { self.chain.Present(0, DXGI_PRESENT(0)).ok()?; self.drawn += 1 }
        let cpu = now.elapsed().as_secs_f32();
        if let Some(i) = slot { let q = &mut self.watch[i]; q.busy = true; q.cpu = cpu }
        if self.watch.is_empty() { cost = Some(cpu) }
        if let (Some(c), Show::Live(_), true) = (cost, &self.show, self.playing) { if self.gov.spent(c) { self.target = None } }
        Ok(())
    } }
}
impl Drop for Wall { fn drop(&mut self) { unsafe { let _ = DestroyWindow(self.hwnd); } } }
