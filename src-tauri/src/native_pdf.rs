//! Native PDF drawing — the operating system's own PDF renderer, like PlanSwift.
//!
//! * macOS: Core Graphics (the engine behind Preview). The page is drawn with exactly the
//!   transform TakeoffDesk asks for, so the drawing lines up with the takeoff to the pixel.
//! * Windows: Windows.Data.Pdf (built into Windows 10 and 11).
//!
//! Both decode embedded pictures only at the size they are shown, so heavy drawings
//! (hundreds of 1200-dpi images inside one sheet) draw quickly and use little memory.
//! If anything fails, TakeoffDesk falls back to its built-in PDF engine.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use tauri::ipc::{InvokeBody, Request, Response};

fn header(request: &Request, name: &str) -> Option<String> {
    request.headers().get(name).and_then(|v| v.to_str().ok()).map(|s| s.to_string())
}

// ------------------------------------------------------------------------------------------
// macOS — Core Graphics through its C interface
// ------------------------------------------------------------------------------------------
#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::c_void;
    type Ref = *const c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGSize {
        width: f64,
        height: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGAffineTransform {
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        tx: f64,
        ty: f64,
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFDataCreate(alloc: Ref, bytes: *const u8, len: isize) -> Ref;
        fn CFRelease(cf: Ref);
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGDataProviderCreateWithCFData(data: Ref) -> Ref;
        fn CGDataProviderRelease(p: Ref);
        fn CGPDFDocumentCreateWithProvider(p: Ref) -> Ref;
        fn CGPDFDocumentRelease(d: Ref);
        fn CGPDFDocumentGetNumberOfPages(d: Ref) -> usize;
        fn CGPDFDocumentGetPage(d: Ref, n: usize) -> Ref;
        fn CGPDFPageGetBoxRect(p: Ref, box_: i32) -> CGRect;
        fn CGPDFPageGetRotationAngle(p: Ref) -> i32;
        fn CGColorSpaceCreateDeviceRGB() -> Ref;
        fn CGColorSpaceRelease(c: Ref);
        fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bpc: usize, bpr: usize, cs: Ref, info: u32) -> Ref;
        fn CGContextRelease(c: Ref);
        fn CGContextSetRGBFillColor(c: Ref, r: f64, g: f64, b: f64, a: f64);
        fn CGContextFillRect(c: Ref, r: CGRect);
        fn CGContextConcatCTM(c: Ref, t: CGAffineTransform);
        fn CGContextDrawPDFPage(c: Ref, p: Ref);
        fn CGContextSetInterpolationQuality(c: Ref, q: i32);
    }

    pub struct Doc(Ref);
    unsafe impl Send for Doc {}
    unsafe impl Sync for Doc {}
    impl Drop for Doc {
        fn drop(&mut self) {
            unsafe { CGPDFDocumentRelease(self.0) }
        }
    }

    pub fn open(bytes: &[u8]) -> Result<(Doc, Vec<[f64; 3]>), String> {
        unsafe {
            let data = CFDataCreate(std::ptr::null(), bytes.as_ptr(), bytes.len() as isize);
            if data.is_null() {
                return Err("out of memory".into());
            }
            let prov = CGDataProviderCreateWithCFData(data);
            CFRelease(data);
            if prov.is_null() {
                return Err("cannot read PDF".into());
            }
            let doc = CGPDFDocumentCreateWithProvider(prov);
            CGDataProviderRelease(prov);
            if doc.is_null() {
                return Err("not a PDF the system can read".into());
            }
            let n = CGPDFDocumentGetNumberOfPages(doc);
            let mut pages = vec![];
            for i in 1..=n {
                let p = CGPDFDocumentGetPage(doc, i);
                if p.is_null() {
                    pages.push([0.0, 0.0, 0.0]);
                    continue;
                }
                let r = CGPDFPageGetBoxRect(p, 1); // crop box
                pages.push([r.size.width, r.size.height, CGPDFPageGetRotationAngle(p) as f64]);
            }
            Ok((Doc(doc), pages))
        }
    }

    /// m maps PDF user space to image pixels with (0,0) at the top-left, y down.
    pub fn render(doc: &Doc, page: usize, w: usize, h: usize, m: [f64; 6], _rect: [f64; 4], _rot: i32) -> Result<Vec<u8>, String> {
        unsafe {
            let p = CGPDFDocumentGetPage(doc.0, page);
            if p.is_null() {
                return Err("no such page".into());
            }
            let mut buf = vec![0u8; w * h * 4];
            let cs = CGColorSpaceCreateDeviceRGB();
            // kCGImageAlphaPremultipliedLast: bytes R G B A
            let ctx = CGBitmapContextCreate(buf.as_mut_ptr() as *mut c_void, w, h, 8, w * 4, cs, 1);
            CGColorSpaceRelease(cs);
            if ctx.is_null() {
                return Err("picture too large".into());
            }
            CGContextSetRGBFillColor(ctx, 1.0, 1.0, 1.0, 1.0);
            CGContextFillRect(ctx, CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: w as f64, height: h as f64 } });
            CGContextSetInterpolationQuality(ctx, 3); // high
            // Core Graphics puts (0,0) at the bottom-left: flip y.
            CGContextConcatCTM(ctx, CGAffineTransform { a: m[0], b: -m[1], c: m[2], d: -m[3], tx: m[4], ty: h as f64 - m[5] });
            CGContextDrawPDFPage(ctx, p);
            CGContextRelease(ctx);
            let mut out = Vec::with_capacity(12 + buf.len());
            out.extend_from_slice(b"RGBA");
            out.extend_from_slice(&(w as u32).to_le_bytes());
            out.extend_from_slice(&(h as u32).to_le_bytes());
            out.extend_from_slice(&buf);
            Ok(out)
        }
    }

    pub fn prepare_thread() {}
}

// ------------------------------------------------------------------------------------------
// Windows — Windows.Data.Pdf
// ------------------------------------------------------------------------------------------
#[cfg(target_os = "windows")]
mod imp {
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Foundation::Rect;
    use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};
    use windows::UI::Color;
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    fn e<T>(r: windows::core::Result<T>) -> Result<T, String> {
        r.map_err(|x| x.message().to_string())
    }

    pub struct Doc(PdfDocument);
    unsafe impl Send for Doc {}
    unsafe impl Sync for Doc {}

    pub fn prepare_thread() {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
    }

    pub fn open(bytes: &[u8]) -> Result<(Doc, Vec<[f64; 3]>), String> {
        prepare_thread();
        let s = e(InMemoryRandomAccessStream::new())?;
        let w = e(DataWriter::CreateDataWriter(&s))?;
        e(w.WriteBytes(bytes))?;
        e(e(w.StoreAsync())?.get())?;
        e(e(w.FlushAsync())?.get())?;
        let _ = w.DetachStream();
        e(s.Seek(0))?;
        let doc = e(e(PdfDocument::LoadFromStreamAsync(&s))?.get())?;
        let n = e(doc.PageCount())?;
        let mut pages = vec![];
        for i in 0..n {
            let p = e(doc.GetPage(i))?;
            let sz = e(p.Size())?; // DIPs (1/96 inch), as displayed
            let rot = e(p.Rotation()).map(|r| r.0 as f64 * 90.0).unwrap_or(0.0);
            pages.push([sz.Width as f64 * 72.0 / 96.0, sz.Height as f64 * 72.0 / 96.0, rot]);
        }
        Ok((Doc(doc), pages))
    }

    /// rect: the part of the page to draw, in points of the page as displayed (top-left origin).
    pub fn render(doc: &Doc, page: usize, w: usize, h: usize, _m: [f64; 6], rect: [f64; 4], rot: i32) -> Result<Vec<u8>, String> {
        if rot != 0 {
            return Err("rotated pages use the built-in engine".into());
        }
        prepare_thread();
        let p = e(doc.0.GetPage(page as u32 - 1))?;
        let o = e(PdfPageRenderOptions::new())?;
        let k = 96.0 / 72.0;
        e(o.SetSourceRect(Rect { X: (rect[0] * k) as f32, Y: (rect[1] * k) as f32, Width: (rect[2] * k) as f32, Height: (rect[3] * k) as f32 }))?;
        e(o.SetDestinationWidth(w as u32))?;
        e(o.SetDestinationHeight(h as u32))?;
        e(o.SetBackgroundColor(Color { A: 255, R: 255, G: 255, B: 255 }))?;
        let out = e(InMemoryRandomAccessStream::new())?;
        e(e(p.RenderWithOptionsToStreamAsync(&out, &o))?.get())?;
        let n = e(out.Size())? as u32;
        let input = e(out.GetInputStreamAt(0))?;
        let r = e(DataReader::CreateDataReader(&input))?;
        e(e(r.LoadAsync(n))?.get())?;
        let mut png = vec![0u8; n as usize];
        e(r.ReadBytes(&mut png))?;
        let mut v = Vec::with_capacity(4 + png.len());
        v.extend_from_slice(b"PNG\0");
        v.extend_from_slice(&png);
        Ok(v)
    }
}

// ------------------------------------------------------------------------------------------
// Other systems: not available (the built-in engine is used)
// ------------------------------------------------------------------------------------------
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod imp {
    pub struct Doc;
    pub fn open(_b: &[u8]) -> Result<(Doc, Vec<[f64; 3]>), String> {
        Err("not available".into())
    }
    pub fn render(_d: &Doc, _p: usize, _w: usize, _h: usize, _m: [f64; 6], _r: [f64; 4], _rot: i32) -> Result<Vec<u8>, String> {
        Err("not available".into())
    }
    pub fn prepare_thread() {}
}

static DOCS: Mutex<Option<HashMap<String, Arc<Mutex<imp::Doc>>>>> = Mutex::new(None);

/// Body: the PDF bytes. Header x-key: the file id. Returns the page sizes the system sees.
#[tauri::command]
pub fn pdf_native_open(request: Request) -> Result<Value, String> {
    let InvokeBody::Raw(data) = request.body() else {
        return Err("expected PDF bytes".into());
    };
    let key = header(&request, "x-key").ok_or("missing key")?;
    let (doc, pages) = imp::open(data)?;
    let mut g = DOCS.lock().map_err(|_| "busy")?;
    g.get_or_insert_with(HashMap::new).insert(key, Arc::new(Mutex::new(doc)));
    Ok(json!({ "ok": true, "os": std::env::consts::OS, "pages": pages }))
}

#[tauri::command]
pub async fn pdf_native_render(key: String, page: usize, w: usize, h: usize, m: [f64; 6], rect: [f64; 4], rot: i32) -> Result<Response, String> {
    if w == 0 || h == 0 || w * h > 80_000_000 {
        return Err("bad size".into());
    }
    let doc = {
        let g = DOCS.lock().map_err(|_| "busy")?;
        g.as_ref().and_then(|m| m.get(&key).cloned()).ok_or("not open")?
    };
    let out = tauri::async_runtime::spawn_blocking(move || {
        imp::prepare_thread();
        let d = doc.lock().map_err(|_| "busy".to_string())?;
        imp::render(&d, page, w, h, m, rect, rot)
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(Response::new(out))
}

#[tauri::command]
pub fn pdf_native_close(key: Option<String>) -> bool {
    if let Ok(mut g) = DOCS.lock() {
        if let Some(m) = g.as_mut() {
            match key {
                Some(k) => {
                    m.remove(&k);
                }
                None => m.clear(),
            }
        }
    }
    true
}
