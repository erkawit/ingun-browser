//! Printers: what they can do, and sending them pages as pictures.

use crate::{app::print::{Layout, Order}, pdf::Asker};
use serde_json::{Value, json};
use std::{mem::size_of, path::Path};
use tao::{platform::windows::WindowExtWindows, window::Window};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, PrintToPdfCompletedHandler};
use windows::{
    Win32::{
        Foundation::{GlobalFree, HWND},
        Graphics::{Gdi::*, Printing::*},
        Storage::Xps::*,
        UI::Controls::Dialogs::*,
    },
    core::{HSTRING, Interface, PCWSTR, PWSTR, Result, w},
};
use wry::{WebView, WebViewExtWindows};

pub const OWN_PRINT: bool = true;

/// Letters are sharp enough at this density, in dots per inch.
const SHARP: f64 = 600.0;
/// A page is drawn and sent in strips of this many pixels, so that little of it is in memory.
const STRIP: usize = 6_000_000;

/// The installed printers, the usual one first.
pub fn printers() -> Vec<String> {
    let mut usual = [0_u16; 512];
    let mut length = usual.len() as u32;
    let known = unsafe { GetDefaultPrinterW(Some(PWSTR(usual.as_mut_ptr())), &mut length) }.as_bool();
    let usual = if known { String::from_utf16_lossy(&usual[..(length as usize).saturating_sub(1)]) } else { String::new() };
    let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
    let (mut needed, mut count) = (0, 0);
    let _ = unsafe { EnumPrintersW(flags, None, 4, None, &mut needed, &mut count) };
    // The structures need the alignment of a pointer.
    let mut room = vec![0_u64; (needed as usize).div_ceil(8)];
    let bytes = unsafe { std::slice::from_raw_parts_mut(room.as_mut_ptr().cast::<u8>(), room.len() * 8) };
    if needed == 0 || unsafe { EnumPrintersW(flags, None, 4, Some(bytes), &mut needed, &mut count) }.is_err() {
        return Vec::new();
    }
    let found = unsafe { std::slice::from_raw_parts(room.as_ptr().cast::<PRINTER_INFO_4W>(), count as usize) };
    let mut names: Vec<String> = found.iter().filter_map(|p| unsafe { p.pPrinterName.to_string() }.ok()).collect();
    names.sort_by_key(|n| (*n != usual, n.to_lowercase()));
    names
}

/// The driver's settings, which are longer than `DEVMODEW` says.
struct Settings(Vec<u64>);

impl Settings {
    /// The user's settings for this printer, changed by `change` and checked by the driver.
    fn of(printer: &HSTRING, change: impl FnOnce(&mut DEVMODEW)) -> Option<Self> {
        unsafe {
            let mut handle = PRINTER_HANDLE::default();
            OpenPrinterW(printer, &mut handle, None).ok()?;
            let size = DocumentPropertiesW(None, handle, printer, None, None, 0);
            let mut settings = Self(vec![0; (size.max(0) as usize).max(size_of::<DEVMODEW>()).div_ceil(8)]);
            let mode = settings.0.as_mut_ptr().cast::<DEVMODEW>();
            let mut ok = size > 0 && DocumentPropertiesW(None, handle, printer, Some(mode), None, DM_OUT_BUFFER.0) >= 0;
            if ok {
                change(&mut *mode);
                ok = DocumentPropertiesW(None, handle, printer, Some(mode), Some(mode), (DM_IN_BUFFER | DM_OUT_BUFFER).0) >= 0;
            }
            let _ = ClosePrinter(handle);
            ok.then_some(settings)
        }
    }

    fn mode(&self) -> &DEVMODEW {
        // SAFETY: `of` made room for at least this structure and the driver filled it.
        unsafe { &*self.0.as_ptr().cast() }
    }
}

fn ability(printer: &HSTRING, what: PRINTER_DEVICE_CAPABILITIES) -> i32 {
    unsafe { DeviceCapabilitiesW(printer, PCWSTR::null(), what, None, None) }
}

fn list<T: Copy + Default>(printer: &HSTRING, what: PRINTER_DEVICE_CAPABILITIES, each: usize) -> Vec<T> {
    let count = ability(printer, what).max(0) as usize;
    let mut values = vec![T::default(); count * each];
    let got = if count == 0 { 0 } else { unsafe { DeviceCapabilitiesW(printer, PCWSTR::null(), what, Some(PWSTR(values.as_mut_ptr().cast())), None) } };
    values.truncate(got.max(0) as usize * each);
    values
}

/// Paper sizes in millimetres and what else the printer can do.
pub fn printer(name: &str) -> Value {
    let name = HSTRING::from(name);
    let numbers: Vec<u16> = list(&name, DC_PAPERS, 1);
    let names: Vec<u16> = list(&name, DC_PAPERNAMES, 64);
    let sizes: Vec<[i32; 2]> = list(&name, DC_PAPERSIZE, 1);
    let papers: Vec<Value> = numbers
        .iter()
        .zip(names.chunks(64))
        .zip(&sizes)
        .filter(|(_, [w, h])| *w > 0 && *h > 0)
        .map(|((number, name), [w, h])| {
            let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
            json!([number, String::from_utf16_lossy(&name[..end]), f64::from(*w) / 10.0, f64::from(*h) / 10.0])
        })
        .collect();
    let settings = Settings::of(&name, |_| {});
    let mode = settings.as_ref().map(Settings::mode);
    // What the printer cannot reach at the edges: left, top, right and bottom.
    let edges = mode.map_or([0.0; 4], |mode| unsafe {
        let dc = CreateICW(w!("WINSPOOL"), &name, None, Some(mode));
        let get = |what| f64::from(GetDeviceCaps(Some(HDC(dc.0)), what));
        let (x, y) = (25.4 / get(LOGPIXELSX).max(1.0), 25.4 / get(LOGPIXELSY).max(1.0));
        let (left, top) = (get(PHYSICALOFFSETX), get(PHYSICALOFFSETY));
        let edges = [left * x, top * y, (get(PHYSICALWIDTH) - left - get(HORZRES)) * x, (get(PHYSICALHEIGHT) - top - get(VERTRES)) * y];
        let _ = DeleteDC(HDC(dc.0));
        edges
    });
    json!({
        "papers": papers,
        "paper": mode.map(|m| unsafe { m.Anonymous1.Anonymous1.dmPaperSize }),
        "color": ability(&name, DC_COLORDEVICE) == 1,
        "colored": mode.is_none_or(|m| m.dmColor == DMCOLOR_COLOR),
        "duplex": ability(&name, DC_DUPLEX) == 1,
        "sides": mode.map_or(1, |m| m.dmDuplex.0.max(1)),
        "edges": edges,
        "ready": settings.is_some(),
    })
}

/// Has the engine write the page into a PDF file.
pub fn make_pdf(view: &WebView, layout: &Layout, path: &Path, done: impl Fn(bool) + 'static) {
    let done = std::rc::Rc::new(done);
    let told = done.clone();
    let make = || -> Result<()> {
        unsafe {
            let settings = view.environment().cast::<ICoreWebView2Environment6>()?.CreatePrintSettings()?;
            let [width, height] = layout.paper.map(|mm| (mm / 25.4).clamp(1.0, 200.0));
            settings.SetPageWidth(width)?;
            settings.SetPageHeight(height)?;
            settings.SetOrientation(if layout.landscape { COREWEBVIEW2_PRINT_ORIENTATION_LANDSCAPE } else { COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT })?;
            settings.SetScaleFactor(layout.scale.clamp(0.1, 2.0))?;
            let margin = (layout.margin / 25.4).clamp(0.0, width.min(height) / 3.0);
            settings.SetMarginTop(margin)?;
            settings.SetMarginBottom(margin)?;
            settings.SetMarginLeft(margin)?;
            settings.SetMarginRight(margin)?;
            settings.SetShouldPrintBackgrounds(layout.background)?;
            settings.SetShouldPrintHeaderAndFooter(layout.header)?;
            let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, ok| {
                told(result.is_ok() && ok);
                Ok(())
            }));
            view.webview().cast::<ICoreWebView2_7>()?.PrintToPdf(&HSTRING::from(path.as_os_str()), &settings, &handler)
        }
    };
    if let Err(e) = make() {
        eprintln!("the page cannot be made into a PDF: {e}");
        done(false);
    }
}

type Page = (Asker, u32, [f64; 2]);

/// Prints without any dialog. Only drivers that write files ask for a name.
pub fn print(name: &str, order: &Order, pages: &[Page]) -> std::result::Result<(), String> {
    let printer = HSTRING::from(order.printer.as_str());
    let copies = order.copies.clamp(1, 999);
    // Printers that cannot repeat a document get it several times.
    let repeats = ability(&printer, DC_COPIES) >= copies as i32;
    let settings = Settings::of(&printer, |mode| unsafe {
        let page = &mut mode.Anonymous1.Anonymous1;
        page.dmOrientation = DMORIENT_PORTRAIT as i16;
        page.dmCopies = if repeats { copies as i16 } else { 1 };
        if order.paper > 0 {
            page.dmPaperSize = order.paper;
            mode.dmFields |= DM_PAPERSIZE;
        }
        mode.dmCollate = DMCOLLATE_TRUE;
        mode.dmColor = if order.color { DMCOLOR_COLOR } else { DMCOLOR_MONOCHROME };
        mode.dmDuplex = DEVMODE_DUPLEX(order.duplex.clamp(1, 3));
        mode.dmFields |= DM_ORIENTATION | DM_COPIES | DM_COLLATE | DM_COLOR | DM_DUPLEX;
    })
    .ok_or("the printer does not answer")?;
    let dc = unsafe { CreateDCW(w!("WINSPOOL"), &printer, None, Some(settings.mode())) };
    if dc.is_invalid() {
        return Err("the printer cannot be opened".into());
    }
    let all: Vec<&Page> = (0..if repeats { 1 } else { copies }).flat_map(|_| pages).collect();
    let done = send(dc, name, &all, &order.turn, order.fit);
    let _ = unsafe { DeleteDC(dc) };
    if done { Ok(()) } else { Err("the printer stopped".into()) }
}

fn send(printer: HDC, name: &str, pages: &[&Page], turn: &str, fit: bool) -> bool {
    let name = HSTRING::from(name);
    unsafe {
        let document = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(name.as_ptr()), ..Default::default() };
        if StartDocW(printer, &document) <= 0 {
            return false;
        }
        let printed = pages.iter().all(|page| print_page(printer, page, turn, fit));
        if printed { EndDoc(printer) > 0 } else { AbortDoc(printer) > 0 && false }
    }
}

/// Puts a page in the middle of the paper, turned when its wide side does not match.
unsafe fn print_page(printer: HDC, (pages, page, [w, h]): &Page, turn: &str, fit: bool) -> bool {
    unsafe {
        let get = |what| f64::from(GetDeviceCaps(Some(printer), what));
        let (room_w, room_h, dpi) = (get(HORZRES), get(VERTRES), get(LOGPIXELSX));
        let wide = match turn {
            "wide" => true,
            "upright" => false,
            _ => w > h,
        };
        let turn = wide != (room_w > room_h);
        let (w, h) = if turn { (*h, *w) } else { (*w, *h) };
        let (full_w, full_h) = (w / 72.0 * dpi, h / 72.0 * dpi);
        let small = if fit { (room_w / full_w).min(room_h / full_h).min(1.0) } else { 1.0 };
        // Each pixel of the picture becomes a whole number of dots, so that strips meet without a seam.
        let dots = (dpi / SHARP).ceil().max(1.0) as usize;
        let (width, height) = ((full_w * small) as usize / dots, (full_h * small) as usize / dots);
        if width == 0 || height == 0 {
            return false;
        }
        let (out_w, out_h) = ((width * dots) as f64, (height * dots) as f64);
        // Without fitting, the page keeps its place on the paper and not in the area the printer reaches.
        let (x, y) = if fit {
            ((room_w - out_w) / 2.0, (room_h - out_h) / 2.0)
        } else {
            ((get(PHYSICALWIDTH) - out_w) / 2.0 - get(PHYSICALOFFSETX), (get(PHYSICALHEIGHT) - out_h) / 2.0 - get(PHYSICALOFFSETY))
        };
        if StartPage(printer) <= 0 {
            return false;
        }
        SetStretchBltMode(printer, STRETCH_DELETESCANS);
        let most = (STRIP / width).max(1);
        for top in (0..height).step_by(most) {
            let rows = most.min(height - top);
            let mut pixels = pages.ask(json!({"do": "print", "page": page, "width": width, "height": height, "top": top, "rows": rows, "turn": turn}));
            if pixels.len() != width * rows * 4 {
                return false;
            }
            // Printer drivers expect the last row first.
            let row = width * 4;
            for y in 0..rows / 2 {
                let (above, below) = pixels.split_at_mut((rows - 1 - y) * row);
                above[y * row..][..row].swap_with_slice(&mut below[..row]);
            }
            let header = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    biHeight: rows as i32,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let (at, tall) = (y as i32 + (top * dots) as i32, (rows * dots) as i32);
            StretchDIBits(
                printer, x as i32, at, out_w as i32, tall, 0, 0, width as i32, rows as i32, Some(pixels.as_ptr().cast()), &header, DIB_RGB_COLORS, SRCCOPY,
            );
        }
        EndPage(printer) > 0
    }
}

/// The print dialog of Windows, for settings that only the driver knows.
pub fn print_dialog(window: &Window, name: &str, pages: Vec<Page>) {
    if pages.is_empty() {
        return;
    }
    let mut ranges = [PRINTPAGERANGE::default(); 20];
    let mut dialog = PRINTDLGEXW {
        lStructSize: size_of::<PRINTDLGEXW>() as u32,
        hwndOwner: HWND(window.hwnd() as *mut _),
        Flags: PD_RETURNDC | PD_NOSELECTION | PD_NOCURRENTPAGE | PD_USEDEVMODECOPIESANDCOLLATE,
        nMaxPageRanges: ranges.len() as u32,
        lpPageRanges: ranges.as_mut_ptr(),
        nMinPage: 1,
        nMaxPage: pages.len() as u32,
        nCopies: 1,
        nStartPage: START_PAGE_GENERAL,
        ..Default::default()
    };
    let asked = unsafe { PrintDlgExW(&mut dialog) };
    for block in [dialog.hDevMode, dialog.hDevNames] {
        if !block.is_invalid() {
            let _ = unsafe { GlobalFree(Some(block)) };
        }
    }
    if let Err(e) = asked {
        return eprintln!("no print dialog: {e}");
    }
    if dialog.hDC.is_invalid() {
        return;
    }
    let printer = dialog.hDC.0 as usize;
    if dialog.dwResultAction != PD_RESULT_PRINT {
        let _ = unsafe { DeleteDC(dialog.hDC) };
        return;
    }
    let chosen: Vec<usize> = if dialog.Flags.contains(PD_PAGENUMS) {
        ranges[..dialog.nPageRanges as usize].iter().flat_map(|r| r.nFromPage.min(r.nToPage)..=r.nToPage.max(r.nFromPage)).map(|p| p as usize - 1).collect()
    } else {
        (0..pages.len()).collect()
    };
    let name = name.to_owned();
    std::thread::spawn(move || {
        let printer = HDC(printer as *mut _);
        let chosen: Vec<&Page> = chosen.into_iter().filter_map(|p| pages.get(p)).collect();
        send(printer, &name, &chosen, "auto", true);
        let _ = unsafe { DeleteDC(printer) };
    });
}
