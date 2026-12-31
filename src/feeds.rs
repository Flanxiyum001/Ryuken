//! Slow or blocking work, each on its own thread and only while something on screen needs it:
//! the song that is playing, sound levels, the weather, and Windows' file picker.
use crate::{facts::*, state::City};
use std::{sync::{atomic::{AtomicBool, Ordering}, mpsc::*, Arc}, thread, time::{Duration, Instant}};
use windows::{
    core::*, Media::Control::*,
    Win32::{Foundation::*, Media::Audio::*, Networking::WinHttp::*, System::Com::*, UI::{Shell::{Common::COMDLG_FILTERSPEC, *}, WindowsAndMessaging::PostMessageW}},
};

pub const WM_FEED: u32 = 0x8001;
pub const BANDS: usize = 32;
#[derive(Clone, PartialEq, Debug)]
pub struct Song { pub title: String, pub artist: String, pub playing: bool }
#[derive(Clone, Copy, Debug)]
pub enum Press { Prev, Toggle, Next }
pub enum Pick { Wallpaper, Photo(u32) }
pub enum News { Song(Option<Song>), Levels([f32; BANDS]), Weather(Option<Forecast>), Cities(String, Option<Vec<City>>), Picked(Pick, String) }

/// Sends news to the main thread and wakes it.
#[derive(Clone)]
pub struct Post { tx: Sender<News>, hwnd: isize }
impl Post {
    pub fn new(tx: Sender<News>, h: HWND) -> Post { Post { tx, hwnd: h.0 as isize } }
    fn send(&self, n: News) -> bool { let ok = self.tx.send(n).is_ok(); unsafe { let _ = PostMessageW(Some(HWND(self.hwnd as _)), WM_FEED, WPARAM(0), LPARAM(0)); } ok }
}
fn mta() { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } }

/// Watches whatever Windows is playing until the returned sender is dropped.
pub fn songs(post: Post) -> Sender<Press> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        mta();
        let Ok(m) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync().and_then(|a| a.get()) else { return };
        let mut last = None;
        loop {
            let session = m.GetCurrentSession().ok();
            let song = session.as_ref().and_then(|s| {
                let p = s.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
                let playing = s.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
                Some(Song { title: p.Title().ok()?.to_string(), artist: p.Artist().map(|a| a.to_string()).unwrap_or_default(), playing })
            }).filter(|s| !s.title.is_empty());
            if last.as_ref() != Some(&song) { if !post.send(News::Song(song.clone())) { return } last = Some(song) }
            match rx.recv_timeout(Duration::from_millis(1500)) {
                Ok(p) => { if let Some(s) = session { let _ = match p { Press::Prev => s.TrySkipPreviousAsync(), Press::Toggle => s.TryTogglePlayPauseAsync(), Press::Next => s.TrySkipNextAsync() }.and_then(|a| a.get()); } thread::sleep(Duration::from_millis(250)) }
                Err(RecvTimeoutError::Timeout) => {}
                Err(_) => return,
            }
        }
    });
    tx
}

pub fn weather(post: Post, city: City, fahrenheit: bool) { thread::spawn(move || { mta(); post.send(News::Weather(get(&forecast_url(&city, fahrenheit)).and_then(|t| read_forecast(&t)))) }); }
pub fn cities(post: Post, name: String) { thread::spawn(move || { mta(); let found = get(&city_url(&name)).and_then(|t| read_cities(&t)); post.send(News::Cities(name, found)) }); }
/// An https page as text. Tries twice, since the first request after waking from sleep often fails.
fn get(url: &str) -> Option<String> { (0..2).find_map(|n| { if n > 0 { thread::sleep(Duration::from_millis(600)) } fetch(url).map_err(|e| eprintln!("[web] {e}")).ok() }) }
fn fetch(url: &str) -> Result<String> { unsafe {
    struct Net(*mut core::ffi::c_void);
    impl Drop for Net { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
    let open = |h: *mut core::ffi::c_void| if h.is_null() { Err(Error::from_win32()) } else { Ok(Net(h)) };
    let (host, path) = url.trim_start_matches("https://").split_once('/').unwrap_or((url, ""));
    let session = open(WinHttpOpen(w!("Ryuken"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
    WinHttpSetTimeouts(session.0, 6000, 6000, 6000, 9000)?;
    let server = open(WinHttpConnect(session.0, &HSTRING::from(host), 443, 0))?;
    let ask = open(WinHttpOpenRequest(server.0, w!("GET"), &HSTRING::from(format!("/{path}")), None, None, std::ptr::null(), WINHTTP_FLAG_SECURE))?;
    WinHttpSendRequest(ask.0, None, None, 0, 0, 0)?;
    WinHttpReceiveResponse(ask.0, std::ptr::null_mut())?;
    let (mut code, mut n) = (0u32, 4u32);
    WinHttpQueryHeaders(ask.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut())?;
    if code != 200 { return Err(Error::new(E_FAIL, format!("the server answered {code}"))) }
    let (mut all, mut part) = (vec![], [0u8; 8192]);
    loop { WinHttpReadData(ask.0, part.as_mut_ptr() as _, part.len() as u32, &mut n)?; if n == 0 || all.len() > 1 << 20 { break } all.extend_from_slice(&part[..n as usize]) }
    Ok(String::from_utf8_lossy(&all).into_owned())
} }

pub fn pick(post: Post, owner: HWND, what: Pick) {
    let owner = owner.0 as isize;
    thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let go = || -> Result<String> {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let (name, spec) = match what { Pick::Wallpaper => (w!("Pictures and videos"), w!("*.jpg;*.jpeg;*.png;*.bmp;*.gif;*.webp;*.tif;*.tiff;*.mp4;*.m4v;*.mov;*.wmv;*.webm")), Pick::Photo(_) => (w!("Pictures"), w!("*.jpg;*.jpeg;*.png;*.bmp;*.gif;*.webp;*.tif;*.tiff")) };
            d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: name, pszSpec: spec }])?;
            d.Show(if owner == 0 { None } else { Some(HWND(owner as _)) })?;
            let p = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let s = p.to_string()?;
            CoTaskMemFree(Some(p.0 as _));
            Ok(s)
        };
        if let Ok(p) = go() { post.send(News::Picked(what, p)); }
    });
}

/// Listens to what the speakers play until `stop` is set. Sends nothing while it is quiet.
pub fn sound(post: Post) -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    thread::spawn(move || { mta(); while !s.load(Ordering::Relaxed) { if let Err(e) = listen(&post, &s) { eprintln!("[sound] {e}") } for _ in 0..30 { if s.load(Ordering::Relaxed) { return } thread::sleep(Duration::from_millis(100)) } } });
    stop
}
const N: usize = 1024;
fn listen(post: &Post, stop: &AtomicBool) -> Result<()> { unsafe {
    let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let dev = all.GetDefaultAudioEndpoint(eRender, eConsole)?;
    let id = dev.GetId()?;
    let client: IAudioClient = dev.Activate(CLSCTX_ALL, None)?;
    let f = client.GetMixFormat()?;
    let (ch, rate, bits) = ((*f).nChannels as usize, (*f).nSamplesPerSec as f32, (*f).wBitsPerSample);
    client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, f, None)?;
    CoTaskMemFree(Some(f as _));
    if bits != 32 { return Ok(()) }
    let cap: IAudioCaptureClient = client.GetService()?;
    client.Start()?;
    let (mut ring, mut at, mut out, mut quiet, mut check) = (vec![0f32; N], 0, [0f32; BANDS], true, Instant::now());
    while !stop.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(if quiet { 100 } else { 40 }));
        while cap.GetNextPacketSize()? > 0 {
            let (mut p, mut n, mut flags) = (std::ptr::null_mut(), 0, 0);
            cap.GetBuffer(&mut p, &mut n, &mut flags, None, None)?;
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            for i in 0..n as usize { ring[at] = if silent { 0.0 } else { (0..ch).map(|c| *(p as *const f32).add(i * ch + c)).sum::<f32>() / ch as f32 }; at = (at + 1) % N }
            cap.ReleaseBuffer(n)?;
        }
        let new = bands(&ring, at, rate);
        for (o, v) in out.iter_mut().zip(new) { *o = v.max(*o * 0.8) }
        let hush = out.iter().all(|v| *v < 0.02);
        if hush { out = [0.0; BANDS]; ring.fill(0.0) }
        if !(hush && quiet) && !post.send(News::Levels(out)) { return Ok(()) }
        quiet = hush;
        // Follow along when the user switches to headphones.
        if check.elapsed().as_secs() >= 3 { check = Instant::now(); if all.GetDefaultAudioEndpoint(eRender, eConsole)?.GetId()?.to_string().ok() != id.to_string().ok() { return Ok(()) } }
    }
    Ok(())
} }
/// Loudness in 32 bands from bass to treble, each 0 to 1.
pub fn bands(ring: &[f32], at: usize, rate: f32) -> [f32; BANDS] {
    use std::f32::consts::PI;
    let (mut re, mut im) = (vec![0f32; N], vec![0f32; N]);
    for i in 0..N { let j = (i as u32).reverse_bits() >> (32 - N.trailing_zeros()); re[j as usize] = ring[(at + i) % N] * (0.5 - 0.5 * (2.0 * PI * i as f32 / N as f32).cos()) }
    let mut len = 2;
    while len <= N {
        for k in 0..len / 2 {
            let (s, c) = (-2.0 * PI * k as f32 / len as f32).sin_cos();
            for a in (k..N).step_by(len) { let b = a + len / 2; let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c); (re[b], im[b]) = (re[a] - x, im[a] - y); re[a] += x; im[a] += y }
        }
        len *= 2;
    }
    std::array::from_fn(|i| {
        let hz = |i: usize| 45.0 * (14000f32 / 45.0).powf(i as f32 / BANDS as f32);
        let bin = |f: f32| f / rate * N as f32;
        let (a, b) = (bin(hz(i)), bin(hz(i + 1)));
        let peak = (a as usize..=(b as usize).max(a as usize)).filter(|k| *k > 0 && *k < N / 2).map(|k| re[k].hypot(im[k])).fold(0.0, f32::max) / (N as f32 / 4.0);
        // Decibels, with the treble lifted because music has less of it.
        ((20.0 * peak.max(1e-6).log10() + 62.0 + i as f32 * 0.45) / 60.0).clamp(0.0, 1.0)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_low_note_lights_the_low_bars() { let r: Vec<f32> = (0..N).map(|i| (i as f32 * 200.0 * 6.2832 / 48000.0).sin()).collect(); let b = bands(&r, 0, 48000.0); let top = (0..BANDS).max_by(|a, c| b[*a].total_cmp(&b[*c])).unwrap(); assert!((6..12).contains(&top), "{top}"); assert!(b[27] < b[top] * 0.5); assert_eq!(bands(&vec![0.0; N], 0, 48000.0), [0.0; BANDS]) }
}
