//! Direct3D 11 for the shaders, Direct2D and DirectWrite for everything drawn with shapes and type.
use std::{cell::{Cell, RefCell}, collections::HashMap, f32::consts::PI, mem::ManuallyDrop, path::Path as FsPath};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::{Direct2D::{Common::*, *}, Direct3D::{Fxc::*, *}, Direct3D11::*, DirectWrite::*, Dxgi::{Common::*, *}, Imaging::*},
        System::Com::*,
    },
};
use windows_numerics::{Matrix3x2, Vector2};

pub const fn v(x: f32, y: f32) -> Vector2 { Vector2 { X: x, Y: y } }
pub fn rgba(hex: u32, a: f32) -> D2D1_COLOR_F { D2D1_COLOR_F { r: ((hex >> 16) & 255) as f32 / 255.0, g: ((hex >> 8) & 255) as f32 / 255.0, b: (hex & 255) as f32 / 255.0, a } }

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const fn r(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }
impl Rect {
    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
    pub fn inset(&self, d: f32) -> Rect { r(self.x + d, self.y + d, self.w - d * 2.0, self.h - d * 2.0) }
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    fn d2d(&self) -> D2D_RECT_F { D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Font { Poster, Pixel, Medium, Semi, Bold }
#[derive(Clone, Copy, PartialEq)]
pub enum Align { Left, Center, Right }

/// A picture to draw into: a swap chain's buffer or a texture of our own.
pub struct Target { pub tex: ID3D11Texture2D, rtv: ID3D11RenderTargetView, pub bmp: ID2D1Bitmap1, pub w: u32, pub h: u32 }

#[repr(C)]
#[derive(Default)]
pub struct Frame { pub r: [f32; 2], pub t: f32, pub _0: f32, pub m: [f32; 2], pub _1: [f32; 2], pub p: [f32; 3], pub _2: f32, pub pal: [[f32; 4]; 5] }

pub struct Gfx {
    pub d3d: ID3D11Device,
    pub ctx: ID3D11DeviceContext,
    pub dc: ID2D1DeviceContext,
    pub factory: ID2D1Factory1,
    pub dxgi: IDXGIFactory2,
    pub wic: IWICImagingFactory,
    dw: IDWriteFactory5,
    fonts: IDWriteFontCollection1,
    _loader: IDWriteInMemoryFontFileLoader,
    formats: RefCell<HashMap<(Font, u32), IDWriteTextFormat>>,
    round: ID2D1StrokeStyle1,
    brush: ID2D1SolidColorBrush,
    vs: ID3D11VertexShader,
    cb: ID3D11Buffer,
    shaders: RefCell<HashMap<&'static str, ID3D11PixelShader>>,
    images: RefCell<HashMap<String, Option<ID2D1Bitmap1>>>,
    /// No graphics card at all: every pixel is the processor's work.
    pub software: bool,
    pub adapter: String,
}

const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/DelaGothicOne.ttf"), include_bytes!("../assets/fonts/DotGothic16.ttf"),
    include_bytes!("../assets/fonts/FamiljenGrotesk-Medium.ttf"), include_bytes!("../assets/fonts/FamiljenGrotesk-SemiBold.ttf"), include_bytes!("../assets/fonts/FamiljenGrotesk-Bold.ttf"),
];

fn shader_source(id: &str) -> String {
    let body = match id {
        "tide" => include_str!("../shaders/tide.hlsl"), "papercut" => include_str!("../shaders/papercut.hlsl"), "rain" => include_str!("../shaders/rain.hlsl"),
        "valley" => include_str!("../shaders/valley.hlsl"), "silk" => include_str!("../shaders/silk.hlsl"), "mercury" => include_str!("../shaders/mercury.hlsl"),
        _ => include_str!("../shaders/train.hlsl"),
    };
    format!("{}{body}", include_str!("../shaders/common.hlsl"))
}

fn compile(src: &str, target: PCSTR) -> Result<Vec<u8>> {
    // Compiling takes a moment on an old processor, so keep the result.
    let key = src.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    let file = crate::state::State::folder().join("shaders").join(format!("{key:016x}.cso"));
    if let Ok(b) = std::fs::read(&file) { if b.starts_with(b"DXBC") { return Ok(b) } }
    let (mut code, mut err) = (None, None);
    let res = unsafe { D3DCompile(src.as_ptr() as _, src.len(), None, None, None, s!("main"), target, D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, Some(&mut err)) };
    if let Err(e) = res {
        if let Some(x) = err { let t = unsafe { std::slice::from_raw_parts(x.GetBufferPointer() as *const u8, x.GetBufferSize()) }; eprintln!("[shader] {}", String::from_utf8_lossy(t)) }
        return Err(e);
    }
    let c: ID3DBlob = code.unwrap();
    let bytes = unsafe { std::slice::from_raw_parts(c.GetBufferPointer() as *const u8, c.GetBufferSize()) }.to_vec();
    let _ = std::fs::create_dir_all(file.parent().unwrap()).and_then(|_| std::fs::write(&file, &bytes));
    Ok(bytes)
}
/// Safe to call off the main thread, to have a shader ready before it is needed.
pub fn precompile(id: &str) { let _ = compile(&shader_source(id), s!("ps_4_0")); }

impl Gfx {
    pub fn new() -> Result<Gfx> { unsafe {
        let make = |kind, flags| -> Result<(ID3D11Device, ID3D11DeviceContext)> {
            let (mut d, mut c) = (None, None);
            // Feature level 10 reaches graphics cards from 2007.
            D3D11CreateDevice(None, kind, HMODULE::default(), flags, Some(&[D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0]), D3D11_SDK_VERSION, Some(&mut d), None, Some(&mut c))?;
            Ok((d.unwrap(), c.unwrap()))
        };
        let (d3d, ctx) = {
            let base = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
            // Ask for video decoding too, but do without it on cards that have none.
            make(D3D_DRIVER_TYPE_HARDWARE, base | D3D11_CREATE_DEVICE_VIDEO_SUPPORT).or_else(|_| make(D3D_DRIVER_TYPE_HARDWARE, base)).or_else(|_| make(D3D_DRIVER_TYPE_WARP, base))?
        };
        let dev: IDXGIDevice1 = d3d.cast()?;
        let _ = dev.SetMaximumFrameLatency(1);
        let adapter: IDXGIAdapter1 = dev.GetAdapter()?.cast()?;
        let desc = adapter.GetDesc1()?;
        let name = String::from_utf16_lossy(desc.Description.split(|c| *c == 0).next().unwrap_or(&[]));
        let software = desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 || name.contains("Basic Render");
        let dxgi: IDXGIFactory2 = adapter.GetParent()?;

        let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dc = factory.CreateDevice(&dev)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let round = factory.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES1 { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_FLAT, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 2.0, ..Default::default() }, None)?;
        let brush = dc.CreateSolidColorBrush(&rgba(0, 1.0), None)?;

        let dw: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let loader = dw.CreateInMemoryFontFileLoader()?;
        dw.RegisterFontFileLoader(&loader)?;
        let b: IDWriteFontSetBuilder1 = dw.CreateFontSetBuilder()?;
        for f in FONTS { b.AddFontFile(&loader.CreateInMemoryFontFileReference(&dw, f.as_ptr() as _, f.len() as u32, None)?)? }
        let fonts = dw.CreateFontCollectionFromFontSet(&b.CreateFontSet()?)?;

        let code = compile("float4 main(uint i:SV_VertexID):SV_Position{return float4(i==2?3:-1,i==1?3:-1,0,1);}", s!("vs_4_0"))?;
        let mut vs = None;
        d3d.CreateVertexShader(&code, None, Some(&mut vs))?;
        let mut cb = None;
        d3d.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size_of::<Frame>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut cb))?;
        Ok(Gfx { wic: CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?, d3d, ctx, dc, factory, dxgi, dw, fonts, _loader: loader, formats: Default::default(), round, brush, vs: vs.unwrap(), cb: cb.unwrap(), shaders: Default::default(), images: Default::default(), software, adapter: name })
    } }

    /// Hand back memory the closed hub was using.
    pub fn trim(&self) { self.images.borrow_mut().clear(); unsafe { self.ctx.ClearState(); self.ctx.Flush(); if let Ok(d) = self.d3d.cast::<IDXGIDevice3>() { d.Trim() } } }
    pub fn wrap(&self, tex: ID3D11Texture2D) -> Result<Target> { unsafe {
        let mut d = D3D11_TEXTURE2D_DESC::default();
        tex.GetDesc(&mut d);
        let mut rtv = None;
        self.d3d.CreateRenderTargetView(&tex, None, Some(&mut rtv))?;
        let opt = if d.BindFlags & D3D11_BIND_SHADER_RESOURCE.0 as u32 != 0 { D2D1_BITMAP_OPTIONS_TARGET } else { D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW };
        let props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: d.Format, alphaMode: if opt == D2D1_BITMAP_OPTIONS_TARGET { D2D1_ALPHA_MODE_PREMULTIPLIED } else { D2D1_ALPHA_MODE_IGNORE } }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: opt, colorContext: ManuallyDrop::new(None) };
        let bmp = self.dc.CreateBitmapFromDxgiSurface(&tex.cast::<IDXGISurface>()?, Some(&props))?;
        Ok(Target { tex, rtv: rtv.unwrap(), bmp, w: d.Width, h: d.Height })
    } }
    pub fn texture(&self, w: u32, h: u32) -> Result<Target> { unsafe {
        let mut t = None;
        self.d3d.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Width: w.max(1), Height: h.max(1), MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, ..Default::default() }, None, Some(&mut t))?;
        self.wrap(t.unwrap())
    } }

    pub fn shade(&self, id: &'static str, t: &Target, f: &Frame) -> Result<()> { unsafe {
        if !self.shaders.borrow().contains_key(id) {
            let code = compile(&shader_source(id), s!("ps_4_0"))?;
            let mut ps = None;
            self.d3d.CreatePixelShader(&code, None, Some(&mut ps))?;
            self.shaders.borrow_mut().insert(id, ps.unwrap());
        }
        let c = &self.ctx;
        c.UpdateSubresource(&self.cb, 0, None, f as *const _ as _, 0, 0);
        c.OMSetRenderTargets(Some(&[Some(t.rtv.clone())]), None);
        c.OMSetBlendState(None, None, u32::MAX);
        c.OMSetDepthStencilState(None, 0);
        c.RSSetState(None);
        c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: t.w as f32, Height: t.h as f32, MaxDepth: 1.0, ..Default::default() }]));
        c.IASetInputLayout(None);
        c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        c.VSSetShader(&self.vs, None);
        c.GSSetShader(None, None);
        c.PSSetShader(&self.shaders.borrow()[id], None);
        c.PSSetConstantBuffers(0, Some(&[Some(self.cb.clone())]));
        c.Draw(3, 0);
        c.OMSetRenderTargets(Some(&[None]), None);
        Ok(())
    } }

    /// Draw shapes into a target. The closure gets a fresh canvas in the target's own pixels.
    pub fn draw(&self, t: &Target, clear: Option<D2D1_COLOR_F>, f: impl FnOnce(&Canvas)) -> Result<()> { unsafe {
        self.dc.SetTarget(&t.bmp);
        self.dc.BeginDraw();
        self.dc.SetTransform(&Matrix3x2::identity());
        if let Some(c) = clear { self.dc.Clear(Some(&c)) }
        f(&Canvas { g: self, m: Cell::new(Matrix3x2::identity()), alpha: Cell::new(1.0) });
        let res = self.dc.EndDraw(None, None);
        self.dc.SetTarget(None);
        res
    } }

    /// Copy a target's pixels back, as premultiplied BGRA rows.
    pub fn read(&self, t: &Target) -> Result<Vec<u8>> { unsafe {
        let mut d = D3D11_TEXTURE2D_DESC::default();
        t.tex.GetDesc(&mut d);
        (d.Usage, d.BindFlags, d.CPUAccessFlags, d.MiscFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
        let mut s = None;
        self.d3d.CreateTexture2D(&d, None, Some(&mut s))?;
        let s = s.unwrap();
        self.ctx.CopyResource(&s, &t.tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        self.ctx.Map(&s, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
        let mut out = Vec::with_capacity((t.w * t.h * 4) as usize);
        for y in 0..t.h { out.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add((y * m.RowPitch) as usize), t.w as usize * 4)) }
        self.ctx.Unmap(&s, 0);
        Ok(out)
    } }
    pub fn save_png(&self, t: &Target, path: &FsPath) -> Result<()> { unsafe {
        let px = self.read(t)?;
        let s = self.wic.CreateStream()?;
        s.InitializeFromFilename(&HSTRING::from(path), GENERIC_WRITE.0)?;
        let e = self.wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        e.Initialize(&s, WICBitmapEncoderNoCache)?;
        let (mut f, mut o) = (None, None);
        e.CreateNewFrame(&mut f, &mut o)?;
        let f = f.unwrap();
        f.Initialize(None)?;
        f.SetSize(t.w, t.h)?;
        let mut fmt = GUID_WICPixelFormat32bppBGRA;
        f.SetPixelFormat(&mut fmt)?;
        f.WritePixels(t.h, t.w * 4, &px)?;
        f.Commit()?;
        e.Commit()
    } }

    /// A picture from disk, shrunk on the way in so a 48-megapixel photo does not sit in memory whole.
    pub fn image(&self, path: &str, most: u32) -> Option<ID2D1Bitmap1> {
        let key = format!("{most}:{path}");
        if let Some(i) = self.images.borrow().get(&key) { return i.clone() }
        let load = || -> Result<ID2D1Bitmap1> { unsafe {
            let d = self.wic.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
            let f = d.GetFrame(0)?;
            let (mut w, mut h) = (0, 0);
            f.GetSize(&mut w, &mut h)?;
            let k = (most as f32 / w.max(h) as f32).min(1.0);
            let s = self.wic.CreateBitmapScaler()?;
            s.Initialize(&f, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1), WICBitmapInterpolationModeFant)?;
            let c = self.wic.CreateFormatConverter()?;
            c.Initialize(&s, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            self.dc.CreateBitmapFromWicBitmap(&c, None)
        } };
        let out = load().ok();
        let mut all = self.images.borrow_mut();
        if all.len() > 12 { all.clear() }
        all.insert(key, out.clone());
        out
    }

    fn format(&self, font: Font, size: f32) -> IDWriteTextFormat {
        self.formats.borrow_mut().entry((font, size.to_bits())).or_insert_with(|| unsafe {
            let (family, weight) = match font { Font::Poster => (w!("Ryuken Poster"), 400), Font::Pixel => (w!("Ryuken Pixel"), 400), Font::Medium => (w!("Ryuken UI"), 500), Font::Semi => (w!("Ryuken UI"), 600), Font::Bold => (w!("Ryuken UI"), 700) };
            self.dw.CreateTextFormat(family, &self.fonts, DWRITE_FONT_WEIGHT(weight), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("")).expect("text format")
        }).clone()
    }
    pub fn layout(&self, t: &Type, s: &str, w: f32, h: f32) -> IDWriteTextLayout { unsafe {
        let text: Vec<u16> = s.encode_utf16().collect();
        let l = self.dw.CreateTextLayout(&text, &self.format(t.font, t.size), w.max(0.0), h.max(0.0)).expect("text layout");
        let _ = l.SetWordWrapping(if t.wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP });
        let _ = l.SetTextAlignment(match t.align { Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING, Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER, Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING });
        if t.lead > 0.0 { let _ = l.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, t.lead, t.lead * 0.5 + t.size * 0.34); }
        let all = DWRITE_TEXT_RANGE { startPosition: 0, length: text.len() as u32 };
        if t.track != 0.0 { if let Ok(l1) = l.cast::<IDWriteTextLayout1>() { let _ = l1.SetCharacterSpacing(0.0, t.track * t.size, 0.0, all); } }
        if t.strike { let _ = l.SetStrikethrough(true, all); }
        if t.under { let _ = l.SetUnderline(true, all); }
        if !t.wrap { if let Ok(sign) = self.dw.CreateEllipsisTrimmingSign(&self.format(t.font, t.size)) { let _ = l.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &sign); } }
        l
    } }
    /// Where the caret sits before a given UTF-16 position: x, y and height.
    pub fn caret(&self, t: &Type, s: &str, w: f32, at: u32) -> (f32, f32, f32) { unsafe {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        let _ = self.layout(t, s, w, 1e5).HitTestTextPosition(at, false, &mut x, &mut y, &mut m);
        (x, y, m.height)
    } }
    /// The UTF-16 position nearest a point.
    pub fn index_at(&self, t: &Type, s: &str, w: f32, x: f32, y: f32) -> u32 { unsafe {
        let (mut trail, mut inside, mut m) = (BOOL(0), BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        let _ = self.layout(t, s, w, 1e5).HitTestPoint(x, y, &mut trail, &mut inside, &mut m);
        m.textPosition + if trail.as_bool() { m.length } else { 0 }
    } }
    pub fn measure(&self, t: &Type, s: &str, w: f32) -> (f32, f32) { let mut m = DWRITE_TEXT_METRICS::default(); unsafe { let _ = self.layout(t, s, w, 1e5).GetMetrics(&mut m); } (m.widthIncludingTrailingWhitespace, m.height) }
}

/// How a run of text is set.
#[derive(Clone, Copy)]
pub struct Type { pub font: Font, pub size: f32, pub align: Align, pub wrap: bool, pub track: f32, /** Line height in pixels; 0 keeps the font's own. */ pub lead: f32, pub strike: bool, pub under: bool }
pub const fn ty(font: Font, size: f32) -> Type { Type { font, size, align: Align::Left, wrap: false, track: 0.0, lead: 0.0, strike: false, under: false } }
impl Type {
    pub const fn center(mut self) -> Self { self.align = Align::Center; self }
    pub const fn right(mut self) -> Self { self.align = Align::Right; self }
    pub const fn wrap(mut self) -> Self { self.wrap = true; self }
    pub const fn track(mut self, v: f32) -> Self { self.track = v; self }
    pub const fn lead(mut self, v: f32) -> Self { self.lead = v; self }
    pub const fn strike(mut self) -> Self { self.strike = true; self }
    pub const fn under(mut self) -> Self { self.under = true; self }
}

enum Seg { Move(Vector2), Line(Vector2), Curve(Vector2, Vector2, Vector2), Close }
#[derive(Default)]
pub struct Path { segs: Vec<Seg>, at: Vector2 }
impl Path {
    pub fn new() -> Path { Path::default() }
    pub fn m(&mut self, x: f32, y: f32) -> &mut Self { self.at = v(x, y); self.segs.push(Seg::Move(self.at)); self }
    pub fn l(&mut self, x: f32, y: f32) -> &mut Self { self.at = v(x, y); self.segs.push(Seg::Line(self.at)); self }
    pub fn c(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) -> &mut Self { self.at = v(x, y); self.segs.push(Seg::Curve(v(a, b), v(c, d), self.at)); self }
    pub fn q(&mut self, a: f32, b: f32, x: f32, y: f32) -> &mut Self {
        let p = self.at;
        self.c(p.X + (a - p.X) * 2.0 / 3.0, p.Y + (b - p.Y) * 2.0 / 3.0, x + (a - x) * 2.0 / 3.0, y + (b - y) * 2.0 / 3.0, x, y)
    }
    pub fn z(&mut self) -> &mut Self { self.segs.push(Seg::Close); self }
    /// An arc from one angle to another, signed: joins the current figure when `join`, or starts a new one.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, join: bool) -> &mut Self {
        let n = ((a1 - a0).abs() / (PI / 2.0)).ceil().max(1.0);
        let st = (a1 - a0) / n;
        let k = 4.0 / 3.0 * (st / 4.0).tan() * r;
        let mut a = a0;
        let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
        if join { self.l(x, y); } else { self.m(x, y); }
        for _ in 0..n as i32 {
            let b = a + st;
            let (x0, y0, x1, y1) = (cx + a.cos() * r, cy + a.sin() * r, cx + b.cos() * r, cy + b.sin() * r);
            self.c(x0 - a.sin() * k, y0 + a.cos() * k, x1 + b.sin() * k, y1 - b.cos() * k, x1, y1);
            a = b;
        }
        self
    }
    pub fn poly(pts: &[(f32, f32)]) -> Path { let mut p = Path::new(); p.m(pts[0].0, pts[0].1); for q in &pts[1..] { p.l(q.0, q.1); } p.z(); p }
}

/// Somewhere to draw. Colours are plain hex; opacity and transforms nest through closures.
pub struct Canvas<'a> { pub g: &'a Gfx, m: Cell<Matrix3x2>, alpha: Cell<f32> }
impl Canvas<'_> {
    pub fn with(&self, m: Matrix3x2, f: impl FnOnce()) { let old = self.m.get(); self.set(m * old); f(); self.set(old) }
    fn set(&self, m: Matrix3x2) { self.m.set(m); unsafe { self.g.dc.SetTransform(&m) } }
    /// Move, turn and scale, in that reading order.
    pub fn at(&self, x: f32, y: f32, turn: f32, sx: f32, sy: f32, f: impl FnOnce()) { self.with(place(x, y, turn, sx, sy), f) }
    pub fn fade(&self, a: f32, f: impl FnOnce()) { let old = self.alpha.get(); self.alpha.set(old * a); f(); self.alpha.set(old) }
    fn ink(&self, hex: u32, a: f32) -> &ID2D1SolidColorBrush { unsafe { self.g.brush.SetColor(&rgba(hex, a * self.alpha.get())) } &self.g.brush }
    fn geo(&self, p: &Path, filled: bool) -> ID2D1PathGeometry1 { unsafe {
        let g = self.g.factory.CreatePathGeometry().expect("geometry");
        let s = g.Open().expect("geometry");
        s.SetFillMode(D2D1_FILL_MODE_WINDING);
        let mut open = false;
        for seg in &p.segs {
            match seg {
                Seg::Move(a) => { if open { s.EndFigure(D2D1_FIGURE_END_OPEN) } s.BeginFigure(*a, if filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW }); open = true }
                Seg::Line(a) => s.AddLine(*a),
                Seg::Curve(a, b, c) => s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: *a, point2: *b, point3: *c }),
                Seg::Close => { if open { s.EndFigure(D2D1_FIGURE_END_CLOSED) } open = false }
            }
        }
        if open { s.EndFigure(D2D1_FIGURE_END_OPEN) }
        let _ = s.Close();
        g
    } }
    pub fn fill(&self, p: &Path, hex: u32) { self.fill_a(p, hex, 1.0) }
    pub fn fill_a(&self, p: &Path, hex: u32, a: f32) { if !p.segs.is_empty() { unsafe { self.g.dc.FillGeometry(&self.geo(p, true), self.ink(hex, a), None) } } }
    pub fn stroke(&self, p: &Path, hex: u32, w: f32) { if !p.segs.is_empty() { unsafe { self.g.dc.DrawGeometry(&self.geo(p, false), self.ink(hex, 1.0), w, &self.g.round) } } }
    /// Fill then outline, building the shape once.
    pub fn both(&self, p: &Path, hex: u32, line: u32, w: f32) { unsafe { let g = self.geo(p, true); self.g.dc.FillGeometry(&g, self.ink(hex, 1.0), None); self.g.dc.DrawGeometry(&g, self.ink(line, 1.0), w, &self.g.round) } }
    pub fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, hex: u32, w: f32) { unsafe { self.g.dc.DrawLine(v(x0, y0), v(x1, y1), self.ink(hex, 1.0), w, &self.g.round) } }
    pub fn rect(&self, b: Rect, hex: u32, a: f32) { unsafe { self.g.dc.FillRectangle(&b.d2d(), self.ink(hex, a)) } }
    pub fn rrect(&self, b: Rect, rad: f32, hex: u32, a: f32) { let rad = rad.min(b.w / 2.0).min(b.h / 2.0); unsafe { self.g.dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: rad, radiusY: rad }, self.ink(hex, a)) } }
    pub fn frame(&self, b: Rect, rad: f32, hex: u32, w: f32) { unsafe { self.g.dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: b.d2d(), radiusX: rad, radiusY: rad }, self.ink(hex, 1.0), w, None) } }
    pub fn circle(&self, x: f32, y: f32, rad: f32, hex: u32) { self.oval(x, y, rad, rad, hex) }
    pub fn oval(&self, x: f32, y: f32, rx: f32, ry: f32, hex: u32) { unsafe { self.g.dc.FillEllipse(&D2D1_ELLIPSE { point: v(x, y), radiusX: rx, radiusY: ry }, self.ink(hex, 1.0)) } }
    pub fn ring(&self, x: f32, y: f32, rad: f32, hex: u32, w: f32) { unsafe { self.g.dc.DrawEllipse(&D2D1_ELLIPSE { point: v(x, y), radiusX: rad, radiusY: rad }, self.ink(hex, 1.0), w, None) } }
    /// Colour running from one point to another across a rectangle.
    pub fn wash(&self, b: Rect, from: (f32, f32), to: (f32, f32), stops: &[(f32, u32, f32)]) { unsafe {
        let s: Vec<_> = stops.iter().map(|s| D2D1_GRADIENT_STOP { position: s.0, color: rgba(s.1, s.2 * self.alpha.get()) }).collect();
        let rt: &ID2D1RenderTarget = &self.g.dc;
        let Ok(c) = rt.CreateGradientStopCollection(&s, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
        if let Ok(br) = rt.CreateLinearGradientBrush(&D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v(from.0, from.1), endPoint: v(to.0, to.1) }, None, &c) { rt.FillRectangle(&b.d2d(), &br) }
    } }
    pub fn glow(&self, b: Rect, cx: f32, cy: f32, rad: f32, inner: u32, outer: u32) { unsafe {
        let rt: &ID2D1RenderTarget = &self.g.dc;
        let Ok(c) = rt.CreateGradientStopCollection(&[D2D1_GRADIENT_STOP { position: 0.0, color: rgba(inner, 1.0) }, D2D1_GRADIENT_STOP { position: 1.0, color: rgba(outer, 1.0) }], D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
        if let Ok(br) = rt.CreateRadialGradientBrush(&D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: v(cx, cy), gradientOriginOffset: v(0.0, 0.0), radiusX: rad, radiusY: rad }, None, &c) { rt.FillRectangle(&b.d2d(), &br) }
    } }
    /// Fill a box with a picture, cropping whichever side is too long.
    pub fn cover(&self, bmp: &ID2D1Bitmap1, b: Rect, a: f32) { unsafe {
        let s = bmp.GetSize();
        let k = (b.w / s.width).max(b.h / s.height);
        let (w, h) = (b.w / k, b.h / k);
        let src = r((s.width - w) / 2.0, (s.height - h) / 2.0, w, h).d2d();
        self.g.dc.DrawBitmap(bmp, Some(&b.d2d()), a * self.alpha.get(), D2D1_INTERPOLATION_MODE_LINEAR, Some(&src), None)
    } }
    pub fn clip(&self, b: Rect, f: impl FnOnce()) { unsafe { self.g.dc.PushAxisAlignedClip(&b.d2d(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); f(); self.g.dc.PopAxisAlignedClip() } }
    pub fn clip_path(&self, p: &Path, f: impl FnOnce()) { unsafe {
        let g: ID2D1Geometry = self.geo(p, true).into();
        let big = D2D_RECT_F { left: -1e6, top: -1e6, right: 1e6, bottom: 1e6 };
        let mut l = D2D1_LAYER_PARAMETERS1 { contentBounds: big, geometricMask: ManuallyDrop::new(Some(g)), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: Matrix3x2::identity(), opacity: 1.0, opacityBrush: ManuallyDrop::new(None), layerOptions: D2D1_LAYER_OPTIONS1_NONE };
        self.g.dc.PushLayer(&l, None);
        ManuallyDrop::drop(&mut l.geometricMask);
        f();
        self.g.dc.PopLayer()
    } }
    pub fn round_clip(&self, b: Rect, rad: f32, f: impl FnOnce()) { self.clip_path(&rounded(b, rad), f) }
    /// Text in a box, from its top. Returns the height it took.
    pub fn text(&self, s: &str, t: Type, b: Rect, hex: u32) -> f32 { self.text_a(s, t, b, hex, 1.0) }
    pub fn text_a(&self, s: &str, t: Type, b: Rect, hex: u32, a: f32) -> f32 { unsafe {
        let l = self.g.layout(&t, s, b.w, b.h);
        self.g.dc.DrawTextLayout(v(b.x, b.y), &l, self.ink(hex, a), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT | D2D1_DRAW_TEXT_OPTIONS_CLIP);
        let mut m = DWRITE_TEXT_METRICS::default();
        let _ = l.GetMetrics(&mut m);
        m.height
    } }
    /// One line, centred top to bottom in its box by the height of a capital letter.
    pub fn label(&self, s: &str, t: Type, b: Rect, hex: u32) { self.label_a(s, t, b, hex, 1.0) }
    pub fn label_a(&self, s: &str, t: Type, b: Rect, hex: u32, a: f32) { unsafe {
        let l = self.g.layout(&t, s, b.w, 1e4);
        let mut m = [DWRITE_LINE_METRICS::default()];
        let mut n = 0;
        let base = if l.GetLineMetrics(Some(&mut m), &mut n).is_ok() || n > 0 { m[0].baseline } else { t.size };
        let cap = match t.font { Font::Poster => 0.76, Font::Pixel => 0.75, _ => 0.7 } * t.size;
        self.g.dc.DrawTextLayout(v(b.x, b.y + (b.h + cap) / 2.0 - base), &l, self.ink(hex, a), D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
    } }
}
pub fn place(x: f32, y: f32, turn: f32, sx: f32, sy: f32) -> Matrix3x2 { let (s, c) = turn.sin_cos(); Matrix3x2 { M11: c * sx, M12: s * sx, M21: -s * sy, M22: c * sy, M31: x, M32: y } }
pub fn rounded(b: Rect, rad: f32) -> Path {
    let mut p = Path::new();
    p.arc(b.x + rad, b.y + rad, rad, -PI, -PI / 2.0, false).arc(b.right() - rad, b.y + rad, rad, -PI / 2.0, 0.0, true).arc(b.right() - rad, b.bottom() - rad, rad, 0.0, PI / 2.0, true).arc(b.x + rad, b.bottom() - rad, rad, PI / 2.0, PI, true).z();
    p
}

#[cfg(test)]
mod tests {
    /// Other compilers are more forgiving than the one in Windows.
    #[test]
    fn every_shader_compiles() { for s in &crate::scenes::defs::SCENES { if crate::scenes::Live::new(s).is_shader() { super::compile(&super::shader_source(s.id), windows::core::s!("ps_4_0")).unwrap_or_else(|e| panic!("{}: {e}", s.id)); } } }
}
