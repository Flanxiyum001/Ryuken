//! Everything asked of Windows itself: the desktop's own windows, clean-up switches, start-up and the gauges.
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        Storage::FileSystem::GetDiskFreeSpaceExW,
        System::{Power::*, Registry::*, SystemInformation::*, Threading::GetSystemTimes},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};
use windows::Win32::Globalization::GetDateFormatEx;

pub fn class_of(h: HWND) -> String { let mut b = [0u16; 128]; let n = unsafe { GetClassNameW(h, &mut b) }; String::from_utf16_lossy(&b[..n as usize]) }
fn progman() -> Option<HWND> { unsafe { FindWindowW(w!("Progman"), None).ok() } }
fn child(parent: Option<HWND>, after: Option<HWND>, class: PCWSTR) -> Option<HWND> { unsafe { FindWindowExW(parent, after, class, None).ok() } }

/// The window that holds the desktop icons. It hangs off Progman, or off a WorkerW once one has been spawned.
fn icon_host() -> Option<(HWND, HWND)> {
    let p = progman()?;
    if let Some(v) = child(Some(p), None, w!("SHELLDLL_DefView")) { return Some((v, p)) }
    let mut h = child(None, None, w!("WorkerW"));
    while let Some(x) = h { if let Some(v) = child(Some(x), None, w!("SHELLDLL_DefView")) { return Some((v, x)) } h = child(None, Some(x), w!("WorkerW")) }
    None
}

/// Put a window behind the desktop icons. Returns the layout it found, for the log.
pub fn attach(h: HWND, area: RECT) -> &'static str { unsafe {
    let (ww, hh) = (area.right - area.left, area.bottom - area.top);
    let (x, y) = (area.left - GetSystemMetrics(SM_XVIRTUALSCREEN), area.top - GetSystemMetrics(SM_YVIRTUALSCREEN));
    let show = SWP_NOACTIVATE | SWP_SHOWWINDOW;
    let Some(p) = progman() else { let _ = SetWindowPos(h, Some(HWND_BOTTOM), area.left, area.top, ww, hh, show); return "bare" };
    for l in [0, 1] { SendMessageTimeoutW(p, 0x052c, WPARAM(0xd), LPARAM(l), SMTO_NORMAL, 1000, None); }
    let host = icon_host();
    // Windows 11 24H2 composes the desktop inside Progman itself; before that, a spare WorkerW sits behind the icons.
    let raised = GetWindowLongPtrW(p, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP.0 != 0;
    let style = GetWindowLongPtrW(h, GWL_STYLE) as u32;
    SetWindowLongPtrW(h, GWL_STYLE, ((style & !WS_POPUP.0) | WS_CHILD.0) as isize);
    if let (true, Some((view, _))) = (raised, host) {
        if std::env::var("RY").as_deref() != Ok("plain") { SetWindowLongPtrW(h, GWL_EXSTYLE, GetWindowLongPtrW(h, GWL_EXSTYLE) | WS_EX_LAYERED.0 as isize);
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA); }
        let _ = SetParent(h, Some(p));
        let _ = SetWindowPos(h, Some(view), x, y, ww, hh, show);
        if let Some(w) = child(Some(p), None, w!("WorkerW")) { let _ = SetWindowPos(w, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
        return "raised";
    }
    let worker = host.filter(|q| q.1 != p).and_then(|q| child(None, Some(q.1), w!("WorkerW")));
    let _ = SetParent(h, Some(worker.unwrap_or(p)));
    let _ = SetWindowPos(h, Some(if worker.is_some() { HWND_TOP } else { HWND_BOTTOM }), x, y, ww, hh, show);
    if worker.is_some() { "worker" } else { "progman" }
} }
/// Widgets belong to the desktop, so they stay under every app and survive Win+D.
pub fn pin(h: HWND) { unsafe {
    if let Some((_, parent)) = icon_host() { SetWindowLongPtrW(h, GWLP_HWNDPARENT, parent.0 as isize); }
    let _ = SetWindowPos(h, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
} }
pub fn repaint_wallpaper() { unsafe { let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); } }

#[derive(Clone, Copy, PartialEq)]
pub struct Screen { pub area: RECT, pub work: RECT, pub primary: bool, pub dpi: f32 }
pub fn screens() -> Vec<Screen> { unsafe {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dx, mut dy) = (96, 96);
        let _ = windows::Win32::UI::HiDpi::GetDpiForMonitor(m, windows::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        if GetMonitorInfoW(m, &mut i).as_bool() { (*(l.0 as *mut Vec<Screen>)).push(Screen { area: i.rcMonitor, work: i.rcWork, primary: i.dwFlags & 1 != 0, dpi: dx as f32 / 96.0 }) }
        TRUE
    }
    let mut v: Vec<Screen> = vec![];
    let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut v as *mut _ as isize));
    v.sort_by_key(|s| !s.primary);
    v
} }

/// For each screen: does an app cover all of it, so nobody can see the wallpaper?
pub fn covered(screens: &[Screen]) -> Vec<bool> { unsafe {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        let (screens, out) = &mut *(l.0 as *mut (&[Screen], Vec<bool>));
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() { return TRUE }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        // Glass overlays cover the screen without hiding it.
        if ex & (WS_EX_TRANSPARENT.0 | WS_EX_LAYERED.0 | WS_EX_TOOLWINDOW.0) != 0 { return TRUE }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
        if cloaked != 0 { return TRUE }
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        for (s, o) in screens.iter().zip(out.iter_mut()) {
            if !*o && r.left <= s.work.left + 2 && r.top <= s.work.top + 2 && r.right >= s.work.right - 2 && r.bottom >= s.work.bottom - 2 {
                *o = !matches!(class_of(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow" | "XamlExplorerHostIslandWindow" | "RyukenWall" | "RyukenWidget");
            }
        }
        TRUE
    }
    let mut data = (screens, vec![false; screens.len()]);
    let _ = EnumWindows(Some(each), LPARAM(&mut data as *mut _ as isize));
    data.1
} }
pub fn on_desktop(p: POINT) -> bool { matches!(class_of(unsafe { WindowFromPoint(p) }).as_str(), "Progman" | "WorkerW" | "SHELLDLL_DefView" | "SysListView32" | "RyukenWall") }
pub fn on_battery() -> bool { let mut s = SYSTEM_POWER_STATUS::default(); unsafe { GetSystemPowerStatus(&mut s).is_ok() && s.ACLineStatus == 0 } }

// ---- Clean desktop

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Clean { pub icons: bool, pub taskbar: bool, pub dark: bool }
const THEME: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
fn bar(state: isize) -> APPBARDATA { APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.unwrap_or_default(), lParam: LPARAM(state), ..Default::default() } }
pub fn clean() -> Clean { unsafe {
    let list = icon_host().and_then(|h| child(Some(h.0), None, w!("SysListView32")));
    let (mut v, mut n) = (1u32, 4u32);
    let _ = RegGetValueW(HKEY_CURRENT_USER, THEME, w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n));
    Clean { icons: list.is_some_and(|l| !IsWindowVisible(l).as_bool()), taskbar: SHAppBarMessage(ABM_GETSTATE, &mut bar(0)) & 1 == 1, dark: v == 0 }
} }
pub fn set_clean(want: Clean) { unsafe {
    let now = clean();
    // The same command as View, Show desktop icons in the desktop's own menu.
    if want.icons != now.icons { if let Some(h) = icon_host() { SendMessageTimeoutW(h.0, WM_COMMAND, WPARAM(0x7402), LPARAM(0), SMTO_NORMAL, 1000, None); } }
    if want.taskbar != now.taskbar { SHAppBarMessage(ABM_SETSTATE, &mut bar(want.taskbar as isize)); }
    if want.dark != now.dark {
        let v = !want.dark as u32;
        for name in [w!("AppsUseLightTheme"), w!("SystemUsesLightTheme")] { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, THEME, name, REG_DWORD.0, Some(&v as *const _ as _), 4); }
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(w!("ImmersiveColorSet").as_ptr() as isize), SMTO_ABORTIFHUNG, 300, None);
    }
} }
pub fn set_autostart(on: bool) { unsafe {
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
    if on {
        let Ok(exe) = std::env::current_exe() else { return };
        let v: Vec<u16> = format!("\"{}\" --hidden\0", exe.display()).encode_utf16().collect();
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, key, w!("Ryuken"), REG_SZ.0, Some(v.as_ptr() as _), v.len() as u32 * 2);
    } else { let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, key, w!("Ryuken")); }
} }

// ---- Gauges and dates

#[derive(Default)]
pub struct Gauges { last: (u64, u64) }
impl Gauges {
    /// Processor, memory and system disk, each 0 to 1.
    pub fn read(&mut self) -> [f32; 3] { unsafe {
        let (mut idle, mut kernel, mut user) = Default::default();
        let _ = GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user));
        let n = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        // Kernel time already counts idle time.
        let (busy, all) = ((n(kernel) + n(user)).saturating_sub(n(idle)), n(kernel) + n(user));
        let (db, da) = (busy.saturating_sub(self.last.0), all.saturating_sub(self.last.1));
        self.last = (busy, all);
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        let _ = GlobalMemoryStatusEx(&mut m);
        let (mut free, mut total) = (0, 0);
        let mut dir = [0u16; 260];
        GetWindowsDirectoryW(Some(&mut dir));
        dir[3] = 0;
        let _ = GetDiskFreeSpaceExW(PCWSTR(dir.as_ptr()), None, Some(&mut total), Some(&mut free));
        [if da > 0 { (db as f32 / da as f32).clamp(0.0, 1.0) } else { 0.0 }, m.dwMemoryLoad as f32 / 100.0, if total > 0 { 1.0 - free as f32 / total as f32 } else { 0.0 }]
    } }
}
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Now { pub y: i32, pub mo: u32, pub d: u32, pub h: u32, pub m: u32, pub s: u32, pub ms: u32, pub weekday: String, pub month: String, pub date: String }
pub fn now() -> Now { unsafe {
    let t = GetLocalTime();
    let f = |p: PCWSTR| { let mut b = [0u16; 80]; let n = GetDateFormatEx(PCWSTR::null(), Default::default(), Some(&t), p, Some(&mut b), None); String::from_utf16_lossy(&b[..(n - 1).max(0) as usize]) };
    Now { y: t.wYear as i32, mo: t.wMonth as u32, d: t.wDay as u32, h: t.wHour as u32, m: t.wMinute as u32, s: t.wSecond as u32, ms: t.wMilliseconds as u32, weekday: f(w!("dddd")), month: f(w!("MMMM")), date: f(w!("d MMMM")) }
} }
