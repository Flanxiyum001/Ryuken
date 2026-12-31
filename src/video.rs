//! A looping, silent video, decoded by Windows (on the graphics card where it can).
use crate::gfx::*;
use windows::{core::*, Win32::{Foundation::*, Graphics::{Direct3D11::*, Dxgi::Common::*}, Media::MediaFoundation::*, System::{Com::*, LibraryLoader::*}}};

#[implement(IMFMediaEngineNotify)]
struct Quiet;
impl IMFMediaEngineNotify_Impl for Quiet_Impl { fn EventNotify(&self, event: u32, p1: usize, _p2: u32) -> Result<()> { if event == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 { eprintln!("[video] error {p1}") } Ok(()) } }

pub struct Video { engine: IMFMediaEngine, _manager: IMFDXGIDeviceManager }
pub fn is_video(path: &str) -> bool { let p = path.to_lowercase(); [".mp4", ".m4v", ".mov", ".wmv", ".webm"].iter().any(|e| p.ends_with(e)) }

impl Video {
    pub fn open(g: &Gfx, path: &str) -> Result<Video> { unsafe {
        // Windows N editions ship without mfplat.dll, so look it up instead of linking to it.
        let lib = LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let find = |n| GetProcAddress(lib, n).ok_or(Error::from(E_NOTIMPL));
        let start: extern "system" fn(u32, u32) -> HRESULT = std::mem::transmute(find(s!("MFStartup"))?);
        let attrs: extern "system" fn(*mut Option<IMFAttributes>, u32) -> HRESULT = std::mem::transmute(find(s!("MFCreateAttributes"))?);
        let manager: extern "system" fn(*mut u32, *mut Option<IMFDXGIDeviceManager>) -> HRESULT = std::mem::transmute(find(s!("MFCreateDXGIDeviceManager"))?);
        start(MF_VERSION, 0).ok()?;
        let _ = g.d3d.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
        let (mut token, mut m, mut a) = (0, None, None);
        manager(&mut token, &mut m).ok()?;
        let m: IMFDXGIDeviceManager = m.unwrap();
        m.ResetDevice(&g.d3d, token)?;
        attrs(&mut a, 3).ok()?;
        let a = a.unwrap();
        let notify: IMFMediaEngineNotify = Quiet.into();
        a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)?;
        a.SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, &m)?;
        a.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;
        let f: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
        let e = f.CreateInstance(0, &a)?;
        e.SetMuted(true)?;
        e.SetLoop(true)?;
        e.SetAutoPlay(true)?;
        e.SetSource(&BSTR::from(path))?;
        Ok(Video { engine: e, _manager: m })
    } }
    pub fn play(&self, on: bool) { unsafe { let _ = if on { self.engine.Play() } else { self.engine.Pause() }; } }
    /// Copy the newest frame into the target, cropped to fill it. False when there is nothing new.
    pub fn frame(&self, t: &Target) -> bool { unsafe {
        if self.engine.OnVideoStreamTick().is_err() { return false }
        let (mut w, mut h) = (0u32, 0u32);
        if self.engine.GetNativeVideoSize(Some(&mut w), Some(&mut h)).is_err() || w == 0 || h == 0 { return false }
        let (a, b) = (w as f32 / h as f32, t.w as f32 / t.h as f32);
        let (cx, cy) = if a > b { ((1.0 - b / a) / 2.0, 0.0) } else { (0.0, (1.0 - a / b) / 2.0) };
        let src = MFVideoNormalizedRect { left: cx, top: cy, right: 1.0 - cx, bottom: 1.0 - cy };
        self.engine.TransferVideoFrame(&t.tex, Some(&src), &RECT { left: 0, top: 0, right: t.w as i32, bottom: t.h as i32 }, None).is_ok()
    } }
}
impl Drop for Video { fn drop(&mut self) { unsafe { let _ = self.engine.Shutdown(); } } }
