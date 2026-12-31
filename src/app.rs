//! The main thread: windows, messages, the tray, and deciding what needs drawing and when.
use crate::{facts, feeds::*, gfx::*, hub::{self, Cmd, Hub, Key}, scenes::defs::SCENES, state::*, system::{self, Clean, Gauges, Screen}, wall::Wall, widgets::{self, *}};
use std::{cell::RefCell, sync::{atomic::{AtomicBool, Ordering}, mpsc::*, Arc}, time::{Duration, Instant}};
use windows::{
    core::*,
    Win32::{
        Foundation::*, Graphics::{Direct2D::Common::D2D1_COLOR_F, Dxgi::{DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET}, Gdi::*},
        System::{Com::*, DataExchange::*, LibraryLoader::GetModuleHandleW, Memory::*, Ole::CF_UNICODETEXT, Power::*, SystemServices::GUID_CONSOLE_DISPLAY_STATE, Threading::*},
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
const WM_TRAY: u32 = 0x8002;
const WM_OPEN: u32 = 0x8003;
const LOOP_TIMER: usize = 7;

/// A widget's own small window. It is redrawn only when what it shows changes.
struct Pin { id: u32, hwnd: HWND, at: POINT, zoom: f32, target: Target, dc: HDC, dib: HBITMAP, old: HGDIOBJ, bits: *mut u8, hits: Hits, dirty: bool, size: (u32, u32) }
impl Drop for Pin { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.dib.into()); let _ = DeleteDC(self.dc); let _ = DestroyWindow(self.hwnd); } } }
struct Drag { id: u32, from: POINT, fx: f32, fy: f32, moved: bool }

pub struct App {
    g: Gfx, st: State, main: HWND, walls: Vec<Wall>, pins: Vec<Pin>, hub: Option<Hub>, env: Env, gauges: Gauges, screens: Vec<Screen>, covered: Vec<bool>,
    news: Receiver<News>, post: Post, songs: Option<Sender<Press>>, sound: Option<Arc<AtomicBool>>, drag: Option<Drag>, taskbar_made: u32,
    save_at: Option<Instant>, relayout_at: Option<Instant>, second_at: Instant, spin_at: Instant, stats_at: Instant, weather_at: Option<Instant>, weather_for: String,
    battery: bool, lit: bool, mouse: POINT, was_down: bool, period: String, quit: bool,
}

pub fn make_window(class: PCWSTR, style: WINDOW_STYLE, ex: WINDOW_EX_STYLE, x: i32, y: i32, w: i32, h: i32) -> Result<HWND> { unsafe { CreateWindowExW(ex, class, w!("Ryuken"), style, x, y, w, h, None, None, Some(GetModuleHandleW(None)?.into()), None) } }

pub fn run() -> Result<()> { unsafe {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    if let ["--render", dir] = args.iter().map(|s| s.as_str()).collect::<Vec<_>>()[..] { return hub::render_all(dir.as_ref()) }
    let hidden = args.iter().any(|a| a == "--hidden");
    let _one = CreateMutexW(None, true, w!("RyukenDesktop"))?;
    if GetLastError() == ERROR_ALREADY_EXISTS {
        if let Ok(h) = FindWindowW(w!("RyukenMain"), None) { let _ = AllowSetForegroundWindow(ASFW_ANY); let _ = PostMessageW(Some(h), if args.iter().any(|a| a == "--quit") { WM_CLOSE } else { WM_OPEN }, WPARAM(0), LPARAM(0)); }
        return Ok(());
    }
    if args.iter().any(|a| a == "--quit") { return Ok(()) }
    let inst = GetModuleHandleW(None)?;
    let icon = LoadIconW(Some(inst.into()), PCWSTR(1 as _)).unwrap_or_default();
    for name in [w!("RyukenMain"), w!("RyukenWall"), w!("RyukenWidget"), w!("RyukenHub")] {
        RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, style: CS_DBLCLKS, lpfnWndProc: Some(on_message), hInstance: inst.into(), hIcon: icon, lpszClassName: name, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
    }
    // A real (hidden) window, not a message-only one: Explorer's restart notice is a broadcast.
    let main = make_window(w!("RyukenMain"), WS_POPUP, WS_EX_TOOLWINDOW, 0, 0, 0, 0)?;
    let first = !State::folder().join("settings.json").exists();
    let (tx, news) = channel();
    let now = Instant::now();
    let mut app = App {
        g: Gfx::new()?, st: State::load(), main, walls: vec![], pins: vec![], hub: None, env: Env::default(), gauges: Gauges::default(), screens: vec![], covered: vec![],
        news, post: Post::new(tx, main), songs: None, sound: None, drag: None, taskbar_made: RegisterWindowMessageW(w!("TaskbarCreated")),
        save_at: None, relayout_at: None, second_at: now, spin_at: now, stats_at: now, weather_at: None, weather_for: String::new(),
        battery: system::on_battery(), lit: true, mouse: POINT::default(), was_down: false, period: String::new(), quit: false,
    };
    eprintln!("[graphics] {}{}", app.g.adapter, if app.g.software { " (no graphics card, drawing on the processor)" } else { "" });
    app.gauges.read();
    app.env.now = system::now();
    app.tray(NIM_ADD);
    app.layout();
    let _ = RegisterHotKey(Some(main), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'R' as u32);
    let _ = RegisterHotKey(Some(main), 2, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 'N' as u32);
    let _ = RegisterPowerSettingNotification(HANDLE(main.0), &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
    if first { let _ = app.st.save(); }
    if !hidden { app.open_hub() }
    APP.with(|a| *a.borrow_mut() = Some(app));

    // Ordinary timers wake at 64 Hz steps; this one keeps 30 frames a second even without raising the system clock.
    let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0).or_else(|_| CreateWaitableTimerExW(None, None, 0, TIMER_ALL_ACCESS.0))?;
    let mut m = MSG::default();
    loop {
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        let Some((due, quit)) = with(|a| { a.tick(); (a.due(), a.quit) }) else { continue };
        if quit { break }
        let wait = due.saturating_duration_since(Instant::now());
        if wait.is_zero() { continue }
        let _ = SetWaitableTimer(timer, &-((wait.as_nanos() / 100) as i64).max(1), 0, None, None, false);
        MsgWaitForMultipleObjectsEx(Some(&[timer]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
    }
    if let Some(mut a) = APP.with(|a| a.borrow_mut().take()) { a.close() }
    Ok(())
} }

fn with<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))) }

extern "system" fn on_message(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { unsafe {
    let class = system::class_of(h);
    let (is_hub, is_widget) = (class == "RyukenHub", class == "RyukenWidget");
    // These can arrive while the app is busy, so they need nothing but the window.
    match msg {
        WM_NCCALCSIZE if is_hub && wp.0 != 0 => {
            if IsZoomed(h).as_bool() { let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i); (*(lp.0 as *mut NCCALCSIZE_PARAMS)).rgrc[0] = i.rcWork }
            return LRESULT(0);
        }
        WM_NCHITTEST if is_hub => {
            let (mut b, x, y) = (RECT::default(), (lp.0 & 0xffff) as i16 as i32, (lp.0 >> 16 & 0xffff) as i16 as i32);
            let _ = GetWindowRect(h, &mut b);
            let e = if IsZoomed(h).as_bool() { 0 } else { 6 };
            let (l, t, r, d) = (x < b.left + e, y < b.top + e, x >= b.right - e, y >= b.bottom - e);
            return LRESULT(match (l, t, r, d) { (true, true, ..) => HTTOPLEFT, (_, true, true, _) => HTTOPRIGHT, (true, _, _, true) => HTBOTTOMLEFT, (_, _, true, true) => HTBOTTOMRIGHT, (true, ..) => HTLEFT, (_, true, ..) => HTTOP, (_, _, true, _) => HTRIGHT, (.., true) => HTBOTTOM, _ => HTCLIENT } as isize);
        }
        WM_GETMINMAXINFO if is_hub => { let k = GetDpiForWindow(h) as f32 / 96.0; (*(lp.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: (760.0 * k) as i32, y: (500.0 * k) as i32 }; return LRESULT(0) }
        // Widgets never rise above anything, even while you type in one.
        WM_WINDOWPOSCHANGING if is_widget => { let p = &mut *(lp.0 as *mut WINDOWPOS); if !p.flags.contains(SWP_NOZORDER) { p.hwndInsertAfter = HWND_BOTTOM } return LRESULT(0) }
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEACTIVATE if is_widget => return LRESULT(MA_NOACTIVATE as isize),
        // While Windows runs its own loop (moving a window, a menu), keep drawing from a timer.
        WM_ENTERSIZEMOVE | WM_ENTERMENULOOP => { SetTimer(Some(h), LOOP_TIMER, 33, None); }
        WM_EXITSIZEMOVE | WM_EXITMENULOOP => { let _ = KillTimer(Some(h), LOOP_TIMER); }
        WM_TIMER if wp.0 == LOOP_TIMER => { with(|a| a.tick()); return LRESULT(0) }
        WM_TRAY if matches!(lp.0 as u32 & 0xffff, WM_RBUTTONUP | WM_CONTEXTMENU) => { menu(h); return LRESULT(0) }
        _ => {}
    }
    with(|a| a.on(h, msg, wp, lp, is_hub, is_widget)).flatten().unwrap_or_else(|| DefWindowProcW(h, msg, wp, lp))
} }

fn menu(h: HWND) { unsafe {
    let Some((wall, wid, paused)) = with(|a| (a.st.wallpaper_on, a.st.widgets_on, a.st.paused)) else { return };
    let Ok(m) = CreatePopupMenu() else { return };
    let tick = |on: bool| if on { MF_STRING | MF_CHECKED } else { MF_STRING };
    for (id, text, f) in [(1, w!("Open Ryuken\tCtrl+Alt+R"), MF_STRING), (2, w!("Next scene\tCtrl+Alt+N"), MF_STRING), (0, w!(""), MF_SEPARATOR), (3, w!("Wallpaper"), tick(wall)), (4, w!("Widgets"), tick(wid)), (5, w!("Pause motion"), tick(paused)), (0, w!(""), MF_SEPARATOR), (6, w!("Quit Ryuken"), MF_STRING)] { let _ = AppendMenuW(m, f, id, text); }
    let _ = SetMenuDefaultItem(m, 1, 0);
    let mut p = POINT::default();
    let _ = GetCursorPos(&mut p);
    let _ = SetForegroundWindow(h);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, h, None).0;
    let _ = DestroyMenu(m);
    with(|a| match id { 1 => a.open_hub(), 2 => a.change(|s| s.next_scene()), 3 => a.change(|s| s.wallpaper_on ^= true), 4 => a.change(|s| s.widgets_on ^= true), 5 => a.change(|s| s.paused ^= true), 6 => a.quit = true, _ => {} });
} }

impl App {
    fn tray(&self, what: NOTIFY_ICON_MESSAGE) { unsafe {
        let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.main, uID: 1, uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP, uCallbackMessage: WM_TRAY, ..Default::default() };
        if let Ok(i) = GetModuleHandleW(None) { let _ = LoadImageW(Some(i.into()), PCWSTR(1 as _), IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_SHARED).map(|i| n.hIcon = HICON(i.0)); }
        for (o, c) in n.szTip.iter_mut().zip("Ryuken".encode_utf16()) { *o = c }
        let _ = Shell_NotifyIconW(what, &n);
    } }

    // ---- Settings changes

    pub fn change(&mut self, f: impl FnOnce(&mut State)) {
        let old = self.st.clone();
        f(&mut self.st);
        if self.st == old { return }
        self.save_at.get_or_insert(Instant::now() + Duration::from_millis(500));
        let s = &self.st;
        if s.autostart != old.autostart { system::set_autostart(s.autostart) }
        let look = (s.scene != old.scene, s.variants != old.variants, s.params != old.params, s.custom != old.custom);
        if s.wallpaper_on != old.wallpaper_on { self.build_walls() }
        else if look != (false, false, false, false) || s.motion != old.motion { for w in &mut self.walls { w.follow(&self.g, &self.st) } }
        let s = &self.st;
        if s.widgets != old.widgets || s.widgets_on != old.widgets_on || s.locked != old.locked || look.0 || look.1 || s.city != old.city || s.clock24 != old.clock24 || s.fahrenheit != old.fahrenheit { self.build_pins(Some(&old)) }
        self.weather();
        self.playing();
        if let Some(h) = &mut self.hub { h.dirty = true }
    }

    // ---- Windows on the desktop

    fn layout(&mut self) { self.screens = system::screens(); self.covered = vec![false; self.screens.len()]; self.build_walls(); self.build_pins(None); self.weather() }
    fn build_walls(&mut self) {
        self.walls.clear();
        if self.st.wallpaper_on { for s in &self.screens { match Wall::new(&self.g, &self.st, *s) { Ok(w) => self.walls.push(w), Err(e) => eprintln!("[wallpaper] {e}") } } }
        else { system::repaint_wallpaper() }
        self.playing();
    }
    /// Desktop size in widget units, and pixels per unit.
    fn desk(&self) -> (f32, f32, f32) {
        let Some(s) = self.screens.first() else { return (1500.0, 850.0, 1.0) };
        let (w, h) = ((s.work.right - s.work.left) as f32, (s.work.bottom - s.work.top) as f32);
        let z = layout_zoom(w, h, s.dpi);
        (w / z, h / z, z)
    }
    fn build_pins(&mut self, old: Option<&State>) {
        let on = self.st.widgets_on;
        let st = &self.st;
        self.pins.retain(|p| on && st.widgets.iter().any(|w| w.id == p.id));
        let Some(s) = self.screens.first().copied() else { return };
        let (dw, dh, z) = self.desk();
        if on { for w in &self.st.widgets {
            let ((x, y), (a, b)) = (w.origin(dw, dh), w.size());
            let at = POINT { x: s.work.left + (x * z).round() as i32, y: s.work.top + (y * z).round() as i32 };
            let zoom = w.scale * z;
            let size = ((a * zoom).ceil() as u32, (b * zoom).ceil() as u32);
            let same = old.is_some_and(|o| o.widgets.iter().find(|q| q.id == w.id).is_some_and(|q| q.kind == w.kind && q.material == w.material && q.options == w.options && q.scale == w.scale) && o.scene == self.st.scene && o.variants == self.st.variants && o.city == self.st.city && o.clock24 == self.st.clock24 && o.fahrenheit == self.st.fahrenheit && o.locked == self.st.locked);
            if let Some(p) = self.pins.iter_mut().find(|p| p.id == w.id && p.size == size) {
                if p.at != at { p.at = at; unsafe { let _ = SetWindowPos(p.hwnd, None, at.x, at.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); } }
                p.dirty |= !same;
                continue;
            }
            self.pins.retain(|p| p.id != w.id);
            match pin(&self.g, w.id, at, zoom, size) { Ok(p) => self.pins.push(p), Err(e) => eprintln!("[widget] {e}") }
        } }
        // Run only the feeds that something on screen is using.
        let uses = |k| on && self.st.widgets.iter().any(|w| w.kind == k);
        if !uses(Kind::Media) { self.songs = None } else if self.songs.is_none() { self.songs = Some(songs(self.post.clone())) }
        if !uses(Kind::Sound) { if let Some(s) = self.sound.take() { s.store(true, Ordering::Relaxed); self.env.levels = [0.0; BANDS] } } else if self.sound.is_none() { self.sound = Some(sound(self.post.clone())) }
        let ids: Vec<u32> = self.st.widgets.iter().map(|w| w.id).collect();
        self.env.timers.retain(|k, _| ids.contains(k));
        if self.env.edit.as_ref().is_some_and(|e| e.owner != 0 && !ids.contains(&e.owner)) { self.env.edit = None }
    }
    fn touch(&mut self, kinds: &[Kind]) {
        let hit = |w: &&Widget| kinds.contains(&w.kind);
        for w in self.st.widgets.iter().filter(hit) { if let Some(p) = self.pins.iter_mut().find(|p| p.id == w.id) { p.dirty = true } }
        if let Some(h) = &mut self.hub { h.dirty |= h.shows_widgets() }
    }
    fn draw_pin(&mut self, i: usize) -> Result<()> { unsafe {
        let p = &mut self.pins[i];
        p.dirty = false;
        let Some(w) = self.st.widgets.iter().find(|w| w.id == p.id) else { return Ok(()) };
        // One part in 255 of black: invisible, but the pointer can still grab it.
        let clear = if self.st.locked { D2D1_COLOR_F::default() } else { rgba(0, 1.0 / 255.0) };
        p.hits.clear();
        let (hits, st, env, z) = (&mut p.hits, &self.st, &self.env, p.zoom);
        self.g.draw(&p.target, Some(clear), |c| c.at(0.0, 0.0, 0.0, z, z, || widgets::paint(c, w, st, env, hits)))?;
        let px = self.g.read(&p.target)?;
        std::ptr::copy_nonoverlapping(px.as_ptr(), p.bits, px.len());
        let size = SIZE { cx: p.size.0 as i32, cy: p.size.1 as i32 };
        UpdateLayeredWindow(p.hwnd, None, Some(&p.at), Some(&size), Some(p.dc), Some(&POINT::default()), COLORREF(0), Some(&BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 }), ULW_ALPHA)
    } }

    // ---- Time

    fn playing(&mut self) {
        let blocked = self.st.paused || !self.lit || (self.st.pause_battery && self.battery);
        for w in &mut self.walls { let hid = self.st.pause_covered && self.screens.iter().position(|s| *s == w.screen).is_some_and(|i| self.covered.get(i) == Some(&true)); w.play(!blocked && !hid) }
    }
    fn hidden(&self) -> bool { !self.lit || self.covered.first() == Some(&true) }
    fn due(&self) -> Instant {
        let mut t = self.second_at;
        for w in &self.walls { if let Some(d) = w.due() { t = t.min(d) } }
        if self.spinning() { t = t.min(self.spin_at) }
        for d in [self.save_at, self.relayout_at, self.hub.as_ref().and_then(|h| h.due())].into_iter().flatten() { t = t.min(d) }
        if !self.hidden() && self.pins.iter().any(|p| p.dirty) { t = Instant::now() }
        t
    }
    fn spinning(&self) -> bool { self.env.song.as_ref().is_some_and(|s| s.playing) && self.st.motion != Motion::Still && !self.st.paused && !self.hidden() && self.songs.is_some() }

    fn tick(&mut self) {
        let now = Instant::now();
        while let Ok(n) = self.news.try_recv() { self.heard(n) }
        if now >= self.second_at { self.second(now) }
        if self.relayout_at.is_some_and(|t| now >= t) { self.relayout_at = None; self.layout() }
        if self.save_at.is_some_and(|t| now >= t) { self.save_at = None; if let Err(e) = self.st.save() { eprintln!("[settings] {e}") } }
        if self.spinning() && now >= self.spin_at { self.spin_at = now + Duration::from_millis(100); self.env.spin = (self.env.spin + 0.09) % 6.2832; self.touch(&[Kind::Media]) }
        let mut lost = false;
        if self.walls.iter().any(|w| w.playing) { self.pointer() }
        for i in 0..self.walls.len() { if self.walls[i].due().is_some_and(|t| t <= now) { lost |= self.failed(|a| a.walls[i].frame(&a.g, &a.st)) } }
        if !self.hidden() { for i in 0..self.pins.len() { if self.pins[i].dirty { lost |= self.failed(|a| a.draw_pin(i)) } } }
        if self.hub.as_ref().is_some_and(|h| h.due().is_some_and(|t| t <= now)) { lost |= self.failed(|a| a.hub_frame()) }
        if lost { self.recover() }
    }
    /// Run something that draws; true when the graphics card went away.
    fn failed(&mut self, f: impl FnOnce(&mut App) -> Result<()>) -> bool {
        let Err(e) = f(self) else { return false };
        eprintln!("[draw] {e}");
        [DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET, HRESULT(0x8899000Cu32 as i32)].contains(&e.code()) || unsafe { self.g.d3d.GetDeviceRemovedReason() }.is_err()
    }
    /// A driver update or a sleeping laptop can take the device; start again on a new one.
    fn recover(&mut self) {
        eprintln!("[graphics] device lost, starting again");
        self.walls.clear();
        self.pins.clear();
        let open = self.hub.take().is_some();
        match Gfx::new() { Ok(g) => { self.g = g; self.layout(); if open { self.open_hub() } } Err(e) => { eprintln!("[graphics] {e}"); self.relayout_at = Some(Instant::now() + Duration::from_secs(3)) } }
    }
    fn second(&mut self, now: Instant) {
        let (was, n) = (self.env.now.clone(), system::now());
        // Aim just past the next second so clocks turn on time.
        self.second_at = now + Duration::from_millis((1005 - n.ms as u64).max(20));
        if n.m != was.m || n.d != was.d { self.env.now = n.clone(); self.touch(&[Kind::Clock, Kind::Calendar]) }
        self.env.now = n.clone();
        let ticking: Vec<u32> = self.st.widgets.iter().filter(|w| (w.kind == Kind::Clock && matches!(w.options.face, Face::Pixel | Face::Dial)) || self.env.timers.get(&w.id).is_some_and(|t| t.end.is_some())).map(|w| w.id).collect();
        for p in &mut self.pins { p.dirty |= ticking.contains(&p.id) }
        for t in self.env.timers.values_mut() { if t.end.is_some_and(|e| e <= now) { *t = Timer { end: None, rest: 0.0 }; unsafe { let _ = windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK); } } }

        let c = if self.st.pause_covered || !self.pins.is_empty() { system::covered(&self.screens) } else { vec![false; self.screens.len()] };
        let b = system::on_battery();
        if c != self.covered || b != self.battery { self.covered = c; self.battery = b; self.playing() }
        if now >= self.stats_at && !self.hidden() && (self.st.widgets.iter().any(|w| w.kind == Kind::System) || self.hub.as_ref().is_some_and(|h| h.shows_widgets())) {
            self.stats_at = now + Duration::from_millis(1900);
            let s = self.gauges.read().map(|v| (v * 100.0).round() / 100.0);
            if self.env.stats != Some(s) { self.env.stats = Some(s); self.touch(&[Kind::System]) }
        }
        if self.weather_at.is_some_and(|t| now >= t) { self.weather_at = None; self.weather() }
        let period = match self.st.rotate { Rotate::Never => String::new(), Rotate::Hour => format!("h{}-{}-{}", n.mo, n.d, n.h), Rotate::Day => format!("d{}-{}", n.mo, n.d) };
        if period != self.period { let same = !self.period.is_empty() && period.get(..1) == self.period.get(..1); self.period = period; if same && self.st.scene != CUSTOM { self.change(|s| s.next_scene()) } }
        // Explorer restarting takes our windows down with it.
        let gone = |h: HWND| unsafe { !IsWindow(Some(h)).as_bool() };
        if self.relayout_at.is_none() && (self.walls.iter().any(|w| gone(w.hwnd)) || self.pins.iter().any(|p| gone(p.hwnd))) { self.relayout_at = Some(now + Duration::from_millis(1500)) }
    }
    fn weather(&mut self) {
        let Some(c) = &self.st.city else { self.weather_for.clear(); self.env.weather = None; return };
        let key = facts::forecast_url(c, self.st.fahrenheit);
        if key == self.weather_for && self.weather_at.is_some() { return }
        if key != self.weather_for { self.env.weather = None; self.weather_for = key }
        self.weather_at = Some(Instant::now() + Duration::from_secs(900));
        weather(self.post.clone(), c.clone(), self.st.fahrenheit);
    }
    fn heard(&mut self, n: News) {
        match n {
            News::Song(s) => { self.env.song = s; self.touch(&[Kind::Media]) }
            News::Levels(l) => if self.sound.is_some() { self.env.levels = l; if !self.hidden() { self.touch(&[Kind::Sound]) } },
            News::Weather(w) => { if w.is_none() { self.weather_at = Some(Instant::now() + Duration::from_secs(60)) } if w.is_some() || self.env.weather.is_none() { self.env.weather = Some(w) } self.touch(&[Kind::Weather]) }
            News::Cities(name, found) => {
                self.env.finder = match found { None => Finder { note: "Could not reach the weather service. Check your connection.".into(), found: vec![] }, Some(f) if f.is_empty() => Finder { note: format!("No city called “{name}”. Check the spelling."), found: vec![] }, Some(found) => Finder { note: String::new(), found } };
                self.touch(&[Kind::Weather]);
                if let Some(h) = &mut self.hub { h.dirty = true }
            }
            News::Picked(Pick::Wallpaper, p) => self.change(|s| { s.custom = Some(p); s.scene = CUSTOM.into(); s.wallpaper_on = true }),
            News::Picked(Pick::Photo(id), p) => self.change(|s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == id) { w.options.photo = Some(p) }),
        }
    }
    /// Windows behind the icons get no mouse messages, so look where the pointer is.
    fn pointer(&mut self) { unsafe {
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() { return }
        let down = GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0;
        let click = down && !self.was_down && system::on_desktop(p);
        self.was_down = down;
        if click || p != self.mouse { self.mouse = p; for w in &mut self.walls { w.point(p.x, p.y, click) } }
    } }

    // ---- The hub

    fn open_hub(&mut self) { unsafe {
        if let Some(h) = &self.hub { if IsIconic(h.hwnd).as_bool() { let _ = ShowWindow(h.hwnd, SW_RESTORE); } let _ = SetForegroundWindow(h.hwnd); return }
        let Some(s) = self.screens.first() else { return };
        match Hub::open(&self.g, s, &self.st) { Ok(h) => { let _ = SetForegroundWindow(h.hwnd); self.hub = Some(h) } Err(e) => eprintln!("[hub] {e}") }
    } }
    fn hub_frame(&mut self) -> Result<()> {
        let Some(mut h) = self.hub.take() else { return Ok(()) };
        let desk = self.desk();
        let res = h.frame(&self.g, &self.st, &self.env, (desk.0, desk.1));
        self.hub = Some(h);
        for c in res? { self.command(c) }
        Ok(())
    }
    fn command(&mut self, c: Cmd) {
        match c {
            Cmd::Set(f) => self.change(f),
            Cmd::Offer(text, f) => { let old = self.st.clone(); self.change(f); if let Some(h) = &mut self.hub { h.offer(text, old) } }
            Cmd::PickWallpaper => pick(self.post.clone(), self.hub_window(), Pick::Wallpaper),
            Cmd::PickPhoto(id) => pick(self.post.clone(), self.hub_window(), Pick::Photo(id)),
            Cmd::Clean(c) => { system::set_clean(c); if let Some(h) = &mut self.hub { h.clean = c; h.dirty = true } }
            Cmd::Act(a) => self.act(0, a, None),
            Cmd::Bar(b) => unsafe { let h = self.hub_window(); match b {
                0 => { let _ = ShowWindow(h, SW_MINIMIZE); }
                1 => { let _ = ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }); }
                2 => self.close_hub(),
                // Let Windows move it, so snapping works.
                _ => { let _ = ReleaseCapture(); let _ = PostMessageW(Some(h), WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0)); }
            } },
        }
    }
    fn hub_window(&self) -> HWND { self.hub.as_ref().map(|h| h.hwnd).unwrap_or_default() }
    fn close_hub(&mut self) { self.finish_edit(); if let Some(h) = self.hub.take() { unsafe { let _ = DestroyWindow(h.hwnd); } drop(h); self.g.trim() } }

    // ---- Widget buttons and typing

    fn act(&mut self, id: u32, a: Act, at: Option<(f32, f32)>) {
        let field = if let Act::Edit(f) = &a { Some(*f) } else { None };
        if field.is_none() && !matches!(a, Act::FindCity) { self.finish_edit() }
        let edit = |app: &mut App, f: &dyn Fn(&mut Widget)| app.change(|s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == id) { f(w); w.tidy() });
        match a {
            Act::Edit(f) => self.start_edit(id, f, at),
            Act::FindCity => { let t = self.env.edit.as_ref().filter(|e| e.field == Field::City).map(|e| e.text.trim().to_string()).unwrap_or_default(); if t.is_empty() { self.start_edit(id, Field::City, None) } else { self.env.finder = Finder { note: "Searching".into(), found: vec![] }; cities(self.post.clone(), t) } }
            Act::PickCity(c) => { self.env.finder = Finder::default(); self.change(|s| s.city = Some(c)) }
            Act::Press(k) => { if let Some(s) = &self.songs { let _ = s.send(widgets::press(k)); } }
            Act::Toggle(i) => edit(self, &|w| if let Some(t) = w.options.tasks.get_mut(i) { t.done ^= true }),
            Act::ClearDone => edit(self, &|w| w.options.tasks.retain(|t| !t.done)),
            Act::Minutes(d) => edit(self, &|w| w.options.minutes = (w.options.minutes as i32 + d).max(5) as u32),
            Act::StartStop => {
                let total = self.st.widgets.iter().find(|w| w.id == id).map_or(1500.0, |w| w.options.minutes as f32 * 60.0);
                let t = self.env.timers.entry(id).or_insert(Timer { end: None, rest: total });
                *t = if t.end.is_some() { Timer { end: None, rest: t.left() } } else { Timer { end: Some(Instant::now() + Duration::from_secs_f32(t.rest)), rest: t.rest } };
            }
            Act::Reset => { self.env.timers.remove(&id); }
            Act::Photo => pick(self.post.clone(), HWND::default(), Pick::Photo(id)),
        }
        for p in &mut self.pins { p.dirty |= p.id == id }
        if let Some(h) = &mut self.hub { h.dirty = true }
    }
    fn start_edit(&mut self, id: u32, field: Field, at: Option<(f32, f32)>) {
        if self.env.edit.as_ref().is_none_or(|e| e.owner != id || e.field != field) {
            self.finish_edit();
            let text = if field == Field::Note { self.st.widgets.iter().find(|w| w.id == id).map(|w| w.options.text.clone()).unwrap_or_default() } else { String::new() };
            self.env.edit = Some(Edit { owner: id, field, caret: text.len(), text });
        }
        if let (Some((x, y)), Field::Note, Some(e)) = (at, field, &mut self.env.edit) { let n = self.g.index_at(&widgets::NOTE, &e.text, 260.0 - 44.0, x - 22.0, y - 18.0); e.set_units(n) }
        if id != 0 { if let Some(p) = self.pins.iter().find(|p| p.id == id) { unsafe { let _ = SetForegroundWindow(p.hwnd); let _ = SetFocus(Some(p.hwnd)); } } }
    }
    fn finish_edit(&mut self) {
        let Some(e) = self.env.edit.take() else { return };
        match e.field {
            Field::Note => self.change(|s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == e.owner) { w.options.text = e.text.clone() }),
            Field::Task => self.add_task(e.owner, &e.text),
            Field::City => {}
        }
        for p in &mut self.pins { p.dirty |= p.id == e.owner }
        if let Some(h) = &mut self.hub { h.dirty = true }
    }
    fn add_task(&mut self, id: u32, text: &str) {
        let text = text.trim().to_string();
        if text.is_empty() { return }
        self.change(|s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == id) { w.options.tasks.push(Task { text, done: false }) });
        let n = self.st.widgets.iter().find(|w| w.id == id).map_or(0, |w| w.options.tasks.len());
        self.env.scroll.insert(id, n.saturating_sub(widgets::ROWS));
    }
    /// A key for whatever is being typed in. False when it is not for text.
    fn type_key(&mut self, msg: u32, wp: usize) -> bool { unsafe {
        let Some(e) = &mut self.env.edit else { return false };
        let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0;
        let mut done = false;
        match (msg, VIRTUAL_KEY(wp as u16)) {
            (WM_KEYDOWN, VK_LEFT) => e.step(false),
            (WM_KEYDOWN, VK_RIGHT) => e.step(true),
            (WM_KEYDOWN, VK_HOME) => e.caret = e.text[..e.caret].rfind('\n').map_or(0, |i| i + 1),
            (WM_KEYDOWN, VK_END) => e.caret += e.text[e.caret..].find('\n').unwrap_or(e.text.len() - e.caret),
            (WM_KEYDOWN, k @ (VK_UP | VK_DOWN)) if e.field == Field::Note => { let (x, y, h) = self.g.caret(&widgets::NOTE, &e.text, 216.0, e.units()); let n = self.g.index_at(&widgets::NOTE, &e.text, 216.0, x, y + h * if k == VK_UP { -0.5 } else { 1.5 }); e.set_units(n) }
            (WM_KEYDOWN, VK_DELETE) => e.delete(),
            (WM_KEYDOWN, VK_ESCAPE) => done = true,
            (WM_KEYDOWN, VIRTUAL_KEY(0x56)) if ctrl => { let mut t = clipboard().replace("\r\n", "\n"); if e.field != Field::Note { t = t.replace('\n', " ") } e.insert(&t) }
            (WM_KEYDOWN, _) => return false,
            (WM_CHAR, _) => match wp as u32 {
                8 => e.backspace(),
                13 => match e.field {
                    Field::Note => e.insert("\n"),
                    Field::Task => { let (id, t) = (e.owner, std::mem::take(&mut e.text)); e.caret = 0; self.add_task(id, &t) }
                    Field::City => { let id = e.owner; self.act(id, Act::FindCity, None) }
                },
                c if c < 32 || c == 127 => return true,
                c => { thread_local!(static HIGH: std::cell::Cell<u16> = const { std::cell::Cell::new(0) }); if (0xd800..0xdc00).contains(&c) { HIGH.set(c as u16) } else { let u = [HIGH.take(), c as u16]; let s = String::from_utf16_lossy(if u[0] == 0 { &u[1..] } else { &u }); e.insert(&s) } }
            },
            _ => return false,
        }
        if done { self.finish_edit() }
        let id = self.env.edit.as_ref().map(|e| e.owner);
        for p in &mut self.pins { p.dirty |= Some(p.id) == id }
        if let Some(h) = &mut self.hub { h.dirty = true }
        true
    } }

    // ---- Messages

    fn on(&mut self, h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, is_hub: bool, is_widget: bool) -> Option<LRESULT> { unsafe {
        let ok = Some(LRESULT(0));
        let (x, y) = ((lp.0 & 0xffff) as i16 as i32, (lp.0 >> 16 & 0xffff) as i16 as i32);
        match msg {
            WM_PAINT => { let mut p = PAINTSTRUCT::default(); BeginPaint(h, &mut p); let _ = EndPaint(h, &p); if is_hub { if let Some(q) = &mut self.hub { q.dirty = true } } for w in &mut self.walls { w.dirty |= w.hwnd == h } return ok }
            WM_CHAR | WM_KEYDOWN if (is_hub || is_widget) && self.type_key(msg, wp.0) => return ok,
            WM_KILLFOCUS if is_widget => { if self.env.edit.as_ref().is_some_and(|e| self.pins.iter().any(|p| p.id == e.owner && p.hwnd == h)) { self.finish_edit() } system::pin(h); return ok }
            _ if is_hub => return self.on_hub(msg, wp, x, y),
            _ if is_widget => return self.on_widget(h, msg, wp, x, y),
            WM_OPEN => self.open_hub(),
            WM_TRAY => { if matches!(lp.0 as u32 & 0xffff, WM_LBUTTONUP | NIN_SELECT) { self.open_hub() } }
            WM_HOTKEY => if wp.0 == 1 { self.open_hub() } else { self.change(|s| s.next_scene()) },
            WM_CLOSE | WM_ENDSESSION if msg == WM_CLOSE || wp.0 != 0 => { if msg == WM_ENDSESSION { self.finish_edit(); let _ = self.st.save(); } self.quit = true }
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE => { if msg == WM_DISPLAYCHANGE || system::screens() != self.screens { self.relayout_at = Some(Instant::now() + Duration::from_millis(700)) } return None }
            WM_POWERBROADCAST => {
                if wp.0 as u32 == PBT_POWERSETTINGCHANGE { let s = &*(lp.0 as *const POWERBROADCAST_SETTING); if s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE { self.lit = s.Data[0] != 0; self.playing() } }
                return Some(LRESULT(1));
            }
            m if m == self.taskbar_made => { self.tray(NIM_ADD); self.relayout_at = Some(Instant::now() + Duration::from_millis(1500)) }
            _ => return None,
        }
        ok
    } }
    fn on_hub(&mut self, msg: u32, wp: WPARAM, x: i32, y: i32) -> Option<LRESULT> { unsafe {
        let editing = self.env.edit.as_ref().is_some_and(|e| e.owner == 0);
        let q = self.hub.as_mut()?;
        match msg {
            WM_MOUSEMOVE => { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: q.hwnd, dwHoverTime: 0 }; let _ = TrackMouseEvent(&mut t); q.mem.mouse = q.unit(x, y); q.dirty = true }
            WM_MOUSELEAVE => { if !q.mem.down { q.mem.mouse = (-1.0, -1.0) } q.dirty = true }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                SetCapture(q.hwnd);
                q.mem.mouse = q.unit(x, y); q.mem.down = true; q.mem.pressed = true; q.mem.double = msg == WM_LBUTTONDBLCLK; q.mem.ring = false;
                if editing { self.finish_edit() }
                let _ = self.hub_frame();
            }
            WM_LBUTTONUP => { let _ = ReleaseCapture(); let q = self.hub.as_mut()?; q.mem.mouse = q.unit(x, y); q.mem.down = false; q.mem.released = true; let _ = self.hub_frame(); }
            WM_MOUSEWHEEL => { q.mem.wheel += (wp.0 >> 16) as i16 as f32 / 120.0; q.dirty = true }
            WM_KEYDOWN => {
                let k = match VIRTUAL_KEY(wp.0 as u16) { VK_TAB => Key::Tab(GetKeyState(VK_SHIFT.0 as i32) < 0), VK_RETURN | VK_SPACE => Key::Go, VK_LEFT => Key::Left, VK_RIGHT => Key::Right, VK_UP => Key::Up, VK_DOWN => Key::Down, VK_DELETE => Key::Delete, _ => return None };
                q.mem.key = Some(k); q.mem.ring = true;
                let _ = self.hub_frame();
            }
            WM_SIZE | WM_DPICHANGED => { q.dirty = true; return None }
            WM_CLOSE => self.close_hub(),
            WM_SETCURSOR if x == HTCLIENT as i32 => { let _ = SetCursor(LoadCursorW(None, q.mem.cursor()).ok()); return Some(LRESULT(1)) }
            _ => return None,
        }
        Some(LRESULT(0))
    } }
    fn on_widget(&mut self, h: HWND, msg: u32, wp: WPARAM, x: i32, y: i32) -> Option<LRESULT> { unsafe {
        let i = self.pins.iter().position(|p| p.hwnd == h)?;
        let (id, z) = (self.pins[i].id, self.pins[i].zoom);
        let at = (x as f32 / z, y as f32 / z);
        let act = |a: &App| a.pins[i].hits.iter().find(|q| q.0.has(at.0, at.1)).map(|q| q.1.clone());
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        match msg {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => { let w = self.st.widgets.iter().find(|w| w.id == id)?; self.drag = Some(Drag { id, from: p, fx: w.fx, fy: w.fy, moved: false }); SetCapture(h); }
            WM_MOUSEMOVE => {
                if self.st.locked { return None }
                let d = self.drag.as_mut().filter(|d| d.id == id)?;
                let (dx, dy) = ((p.x - d.from.x) as f32, (p.y - d.from.y) as f32);
                if !d.moved && dx.hypot(dy) < 5.0 { return None }
                d.moved = true;
                let (fx, fy) = (d.fx, d.fy);
                let (dw, dh, zoom) = self.desk();
                self.change(|s| if let Some(w) = s.widgets.iter_mut().find(|w| w.id == id) { let r = w.room(dw, dh); w.fx = snap(fx + dx / zoom / r.0, r.0); w.fy = snap(fy + dy / zoom / r.1, r.1) });
            }
            WM_LBUTTONUP => { let d = self.drag.take(); let _ = ReleaseCapture(); if d.is_some_and(|d| !d.moved) { match act(self) { Some(a) => self.act(id, a, Some(at)), None => self.finish_edit() } } }
            WM_CAPTURECHANGED => { if self.drag.as_ref().is_some_and(|d| d.moved) { self.drag = None } }
            WM_MOUSEWHEEL => {
                let n = self.st.widgets.iter().find(|w| w.id == id)?.options.tasks.len().saturating_sub(widgets::ROWS);
                let s = self.env.scroll.entry(id).or_insert(0);
                *s = (*s as i32 - ((wp.0 >> 16) as i16).signum() as i32).clamp(0, n as i32) as usize;
                self.pins[i].dirty = true;
            }
            WM_SETCURSOR => { let q = &self.pins[i]; let (a, b) = ((p.x - q.at.x) as f32 / z, (p.y - q.at.y) as f32 / z); let c = match q.hits.iter().find(|h| h.0.has(a, b)).map(|h| &h.1) { Some(Act::Edit(_)) => IDC_IBEAM, Some(_) => IDC_HAND, None if self.st.locked => IDC_ARROW, None => IDC_SIZEALL }; let _ = SetCursor(LoadCursorW(None, c).ok()); return Some(LRESULT(1)) }
            _ => return None,
        }
        Some(LRESULT(0))
    } }

    fn close(&mut self) {
        self.finish_edit();
        for w in &self.walls { eprintln!("[wallpaper] {}", w.note()) }
        if self.save_at.is_some() { let _ = self.st.save(); }
        self.tray(NIM_DELETE);
        if let Some(s) = &self.sound { s.store(true, Ordering::Relaxed) }
        self.hub = None;
        self.pins.clear();
        self.walls.clear();
        // Give the desktop its own picture back.
        system::repaint_wallpaper();
    }
}

fn pin(g: &Gfx, id: u32, at: POINT, zoom: f32, size: (u32, u32)) -> Result<Pin> { unsafe {
    let target = g.texture(size.0, size.1)?;
    let dc = CreateCompatibleDC(None);
    let mut bits = std::ptr::null_mut();
    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size.0 as i32, biHeight: -(size.1 as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
    let dib = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
    let old = SelectObject(dc, dib.into());
    let hwnd = make_window(w!("RyukenWidget"), WS_POPUP, WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, at.x, at.y, size.0 as i32, size.1 as i32)?;
    system::pin(hwnd);
    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    Ok(Pin { id, hwnd, at, zoom, target, dc, dib, old, bits: bits as _, hits: vec![], dirty: true, size })
} }
fn clipboard() -> String { unsafe {
    if OpenClipboard(None).is_err() { return String::new() }
    let s = GetClipboardData(CF_UNICODETEXT.0 as u32).ok().map(|h| { let g = HGLOBAL(h.0); let p = GlobalLock(g) as *const u16; let s = if p.is_null() { String::new() } else { PCWSTR(p).to_string().unwrap_or_default() }; let _ = GlobalUnlock(g); s }).unwrap_or_default();
    let _ = CloseClipboard();
    s
} }

/// Compile every shader ahead of time, off the main thread, so opening a scene never stalls.
pub fn warm() { std::thread::spawn(|| for s in &SCENES { if !matches!(s.id, "ryu" | "koi") { precompile(s.id) } }); }
pub type HubClean = Clean;
