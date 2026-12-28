//! Shows PDF files without the engine's viewer, which needs far more memory.
//!
//! PDF files from the web cannot be trusted, so PDFium runs in a process of its own with few rights.
//! That process gets the file's bytes and answers with pictures and text; it ends after a while
//! without use. The interface asks for the pages on screen at `ingun://ui/pdf/<tab>/<page>`.

use crate::TabId;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{
        LazyLock, Mutex,
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    thread,
    time::Duration,
};

pub const WORKER: &str = "--pdf-worker";
/// The process ends after this time without a request and starts again when needed.
const IDLE: Duration = Duration::from_secs(60);
const LARGEST_FILE: u64 = 1 << 30;

static OPEN: LazyLock<Mutex<HashMap<TabId, Sender<Request>>>> = LazyLock::new(Mutex::default);

type Reply = Box<dyn FnOnce(Vec<u8>) + Send>;

struct Request {
    what: Value,
    reply: Reply,
}

/// Whether this build has PDFium. macOS uses the viewer of the system.
pub const AVAILABLE: bool = cfg!(has_pdfium);

/// Where PDF files from the web go while a tab shows them.
pub fn cache() -> PathBuf {
    crate::data_dir().join("pdf")
}

/// The file behind an address that this viewer opens.
pub fn local_file(url: &str) -> Option<PathBuf> {
    if !AVAILABLE || !url.starts_with("file:") {
        return None;
    }
    let path = url::Url::parse(url).ok()?.to_file_path().ok()?;
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")).then_some(path)
}

/// Opens a file for a tab, replacing the one it had. The answer to "open" lists the pages.
pub fn open(tab: TabId, path: PathBuf, password: String) {
    let (sender, requests) = channel();
    if let Ok(mut open) = OPEN.lock() {
        open.insert(tab, sender);
    }
    thread::spawn(move || serve(&path, &password, &requests));
}

pub fn close(tab: TabId) {
    if let Ok(mut open) = OPEN.lock() {
        open.remove(&tab);
    }
}

/// Answers on another thread, with nothing if that is not possible.
pub fn ask(tab: TabId, what: Value, reply: impl FnOnce(Vec<u8>) + Send + 'static) {
    let request = Request { what, reply: Box::new(reply) };
    let sender = OPEN.lock().ok().and_then(|o| o.get(&tab).cloned());
    match sender {
        Some(sender) => {
            if let Err(failed) = sender.send(request) {
                (failed.0.reply)(Vec::new());
            }
        }
        None => (request.reply)(Vec::new()),
    }
}

/// Asks for as long as it exists, even after the tab was closed.
#[cfg_attr(not(windows), allow(dead_code))]
pub struct Asker(Sender<Request>);

pub fn asker(tab: TabId) -> Option<Asker> {
    OPEN.lock().ok()?.get(&tab).cloned().map(Asker)
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Asker {
    pub fn ask(&self, what: Value) -> Vec<u8> {
        let (sender, answer) = channel();
        let reply = Box::new(move |bytes| drop(sender.send(bytes)));
        let _ = self.0.send(Request { what, reply });
        answer.recv().unwrap_or_default()
    }
}

/// A PDF file with its password.
pub type Locked = (PathBuf, String);

/// Writes a new file with the given pages, each named by its file and its place in that file.
/// The first file is the base, so that its bookmarks and forms stay for the pages that stay.
pub fn export(files: &[Locked], pages: &[(usize, u32)], target: &Path) -> io::Result<()> {
    let (first, others) = files.split_first().ok_or(io::ErrorKind::NotFound)?;
    let mut worker = Worker::start(&first.0, &first.1)?;
    let request = json!({"do": "save", "files": others.len(), "pages": pages});
    write_block(&mut worker.input, request.to_string().as_bytes())?;
    for (path, password) in others {
        worker.send_file(path, password)?;
    }
    let made = read_block(&mut worker.output)?;
    if !made.starts_with(b"%PDF") {
        return Err(io::Error::other("the new file could not be made"));
    }
    // A name of its own first, so that a full disk does not damage a file that is already there.
    let mut part = target.as_os_str().to_owned();
    part.push(".part");
    std::fs::write(&part, made).and_then(|()| std::fs::rename(&part, target)).inspect_err(|_| drop(std::fs::remove_file(&part)))
}

/// Keeps a file that was dropped on the viewer, for as long as the viewer shows it.
pub fn keep(name: &str, bytes: &[u8]) -> Option<PathBuf> {
    if bytes.len() as u64 > LARGEST_FILE || !bytes[..bytes.len().min(1024)].windows(4).any(|w| w == b"%PDF") {
        return None;
    }
    let path = crate::view::free_path(&cache(), &crate::view::safe_name(name));
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}

/// The page picture for a path such as `/pdf/3/0?w=900&t=7`, where the end only tells pictures apart.
pub fn picture(path: &str, query: &str, reply: impl FnOnce(Vec<u8>) + Send + 'static) {
    let mut parts = path.trim_start_matches("/pdf/").split('/').map(str::parse::<u32>);
    let width = query.split('&').find_map(|q| q.strip_prefix("w=")?.parse::<u32>().ok());
    match (parts.next(), parts.next(), width) {
        (Some(Ok(tab)), Some(Ok(page)), Some(width)) => ask(tab, json!({"do": "picture", "page": page, "width": width}), reply),
        _ => reply(Vec::new()),
    }
}

/// Runs the process of one document. Ends when the tab closes the document.
fn serve(path: &Path, password: &str, requests: &Receiver<Request>) {
    let mut worker: Option<Worker> = None;
    let mut waiting: Vec<Request> = Vec::new();
    loop {
        if waiting.is_empty() {
            match requests.recv_timeout(IDLE) {
                Ok(request) => waiting.push(request),
                Err(RecvTimeoutError::Timeout) => {
                    worker = None;
                    match requests.recv() {
                        Ok(request) => waiting.push(request),
                        Err(_) => return,
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        waiting.extend(requests.try_iter());
        // The newest first: after fast scrolling, those are the pages on screen.
        let Some(request) = waiting.pop() else { continue };
        if worker.is_none() {
            match Worker::start(path, password) {
                Ok(new) => worker = Some(new),
                Err(e) => eprintln!("could not open the PDF: {e}"),
            }
        }
        let answer = match &mut worker {
            Some(w) if request.what["do"] == json!("open") => Ok(w.pages.clone()),
            Some(w) => w.ask(&request.what),
            None => Ok(br#"{"error":"file"}"#.to_vec()),
        };
        // A file that crashes the process only costs that one answer.
        if answer.is_err() {
            worker = None;
        }
        (request.reply)(answer.unwrap_or_default());
    }
}

struct Worker {
    process: Child,
    input: ChildStdin,
    output: ChildStdout,
    /// The answer to "open".
    pages: Vec<u8>,
    #[cfg(windows)]
    _job: crate::platform::Job,
}

impl Worker {
    fn start(path: &Path, password: &str) -> io::Result<Self> {
        let mut command = Command::new(std::env::current_exe()?);
        command.arg(WORKER).arg(library()?).stdin(Stdio::piped()).stdout(Stdio::piped());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // CREATE_NO_WINDOW
        let mut process = command.spawn()?;
        #[cfg(windows)]
        let job = crate::platform::Job::around(&process);
        let missing = || io::Error::other("no pipe");
        let (input, output) = (process.stdin.take().ok_or_else(missing)?, process.stdout.take().ok_or_else(missing)?);
        let mut worker = Self {
            process,
            input,
            output,
            pages: Vec::new(),
            #[cfg(windows)]
            _job: job?,
        };
        worker.send_file(path, password)?;
        worker.pages = read_block(&mut worker.output)?;
        Ok(worker)
    }

    fn send_file(&mut self, path: &Path, password: &str) -> io::Result<()> {
        if std::fs::metadata(path)?.len() > LARGEST_FILE {
            return Err(io::Error::other("the file is too large"));
        }
        write_block(&mut self.input, password.as_bytes())?;
        write_block(&mut self.input, &std::fs::read(path)?)
    }

    fn ask(&mut self, what: &Value) -> io::Result<Vec<u8>> {
        write_block(&mut self.input, what.to_string().as_bytes())?;
        read_block(&mut self.output)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn write_block(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    out.write_all(&(bytes.len() as u32).to_le_bytes())?;
    out.write_all(bytes)?;
    out.flush()
}

fn read_block(input: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut length = [0; 4];
    input.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length);
    if u64::from(length) > LARGEST_FILE {
        return Err(io::Error::other("too large"));
    }
    let mut bytes = Vec::new();
    input.take(u64::from(length)).read_to_end(&mut bytes)?;
    if bytes.len() == length as usize { Ok(bytes) } else { Err(io::ErrorKind::UnexpectedEof.into()) }
}

/// PDFium is packed into the program and unpacked the first time a PDF is opened.
#[cfg(has_pdfium)]
fn library() -> io::Result<PathBuf> {
    static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pdfium.z"));
    static CHECKED: Mutex<bool> = Mutex::new(false);
    let mut checked = CHECKED.lock().map_err(|e| io::Error::other(e.to_string()))?;
    let file = crate::data_dir().join(concat!("pdfium-", env!("PDFIUM_VERSION"), ".dll"));
    if *checked {
        return Ok(file);
    }
    // Once per start, so that a damaged or changed copy is never loaded.
    let bytes = miniz_oxide::inflate::decompress_to_vec_zlib(PACKED).map_err(|e| io::Error::other(e.to_string()))?;
    if std::fs::read(&file).map_or(true, |old| old != bytes) {
        let temp = file.with_extension("tmp");
        std::fs::write(&temp, bytes)?;
        std::fs::rename(temp, &file)?;
    }
    *checked = true;
    Ok(file)
}

#[cfg(not(has_pdfium))]
fn library() -> io::Result<PathBuf> {
    Err(io::Error::other("this build has no PDF viewer"))
}

#[cfg(not(has_pdfium))]
pub fn work(_library: &Path) {}

#[cfg(has_pdfium)]
pub use worker::work;

/// The side that runs in the process with few rights.
#[cfg(has_pdfium)]
mod worker {
    use super::{Path, Value, json, read_block, write_block};
    use libloading::Library;
    use std::{
        ffi::{CStr, CString, c_char, c_double, c_float, c_int, c_ulong, c_ushort, c_void},
        io,
        ptr::null_mut,
    };

    type Handle = *mut c_void;

    macro_rules! functions {
        ($($name:ident($($kind:ty),*) $(-> $result:ty)?;)*) => {
            #[allow(non_snake_case)]
            struct Pdfium { $($name: unsafe extern "C" fn($($kind),*) $(-> $result)?,)* }
            impl Pdfium {
                fn load(path: &Path) -> Result<Self, libloading::Error> {
                    // SAFETY: this is the library packed into the program, with the signatures of its headers.
                    unsafe {
                        let library = Box::leak(Box::new(Library::new(path)?));
                        Ok(Self { $($name: *library.get(concat!(stringify!($name), "\0").as_bytes())?,)* })
                    }
                }
            }
        };
    }

    functions! {
        FPDF_InitLibrary();
        FPDF_LoadMemDocument64(*const c_void, usize, *const c_char) -> Handle;
        FPDF_GetLastError() -> c_ulong;
        FPDF_GetPageCount(Handle) -> c_int;
        FPDF_GetPageSizeByIndex(Handle, c_int, *mut c_double, *mut c_double) -> c_int;
        FPDF_LoadPage(Handle, c_int) -> Handle;
        FPDF_ClosePage(Handle);
        FPDF_PageToDevice(Handle, c_int, c_int, c_int, c_int, c_int, c_double, c_double, *mut c_int, *mut c_int) -> c_int;
        FPDFBitmap_CreateEx(c_int, c_int, c_int, *mut c_void, c_int) -> Handle;
        FPDFBitmap_FillRect(Handle, c_int, c_int, c_int, c_int, c_ulong) -> c_int;
        FPDFBitmap_Destroy(Handle);
        FPDF_RenderPageBitmap(Handle, Handle, c_int, c_int, c_int, c_int, c_int, c_int);
        FPDFDOC_InitFormFillEnvironment(Handle, *mut c_void) -> Handle;
        FPDF_FFLDraw(Handle, Handle, Handle, c_int, c_int, c_int, c_int, c_int, c_int);
        FPDFText_LoadPage(Handle) -> Handle;
        FPDFText_ClosePage(Handle);
        FPDFText_CountRects(Handle, c_int, c_int) -> c_int;
        FPDFText_GetRect(Handle, c_int, *mut c_double, *mut c_double, *mut c_double, *mut c_double) -> c_int;
        FPDFText_GetBoundedText(Handle, c_double, c_double, c_double, c_double, *mut c_ushort, c_int) -> c_int;
        FPDFText_FindStart(Handle, *const c_ushort, c_ulong, c_int) -> Handle;
        FPDFText_FindNext(Handle) -> c_int;
        FPDFText_GetSchResultIndex(Handle) -> c_int;
        FPDFText_GetSchCount(Handle) -> c_int;
        FPDFText_FindClose(Handle);
        FPDFLink_Enumerate(Handle, *mut c_int, *mut Handle) -> c_int;
        FPDFLink_GetAnnotRect(Handle, *mut [c_float; 4]) -> c_int;
        FPDFLink_GetDest(Handle, Handle) -> Handle;
        FPDFLink_GetAction(Handle) -> Handle;
        FPDFAction_GetDest(Handle, Handle) -> Handle;
        FPDFAction_GetURIPath(Handle, Handle, *mut c_void, c_ulong) -> c_ulong;
        FPDFDest_GetDestPageIndex(Handle, Handle) -> c_int;
        FPDF_ImportPagesByIndex(Handle, Handle, *const c_int, c_ulong, c_int) -> c_int;
        FPDFPage_Delete(Handle, c_int);
        FPDF_MovePages(Handle, *const c_int, c_ulong, c_int) -> c_int;
        FPDF_SaveAsCopy(Handle, *mut Output, c_ulong) -> c_int;
    }

    const ANNOTATIONS: c_int = 1;
    const FOR_PRINTING: c_int = 0x800;
    const RED_FIRST: c_int = 0x10;
    const BGRX: c_int = 3;
    const MOST_RESULTS: usize = 1000;

    /// Collects a saved file.
    #[repr(C)]
    struct Output {
        version: c_int,
        write: unsafe extern "C" fn(*mut Output, *const c_void, c_ulong) -> c_int,
        bytes: Vec<u8>,
    }

    unsafe extern "C" fn collect(output: *mut Output, data: *const c_void, length: c_ulong) -> c_int {
        // SAFETY: PDFium passes the structure that `save` gave it, and a buffer of the stated length.
        let (output, data) = unsafe { (&mut *output, std::slice::from_raw_parts(data.cast::<u8>(), length as usize)) };
        if output.bytes.len() + data.len() > super::LARGEST_FILE as usize {
            return 0;
        }
        output.bytes.extend_from_slice(data);
        1
    }

    struct Document {
        pdfium: Pdfium,
        handle: Handle,
        forms: Handle,
        pages: c_int,
    }

    struct Page<'a> {
        doc: &'a Document,
        handle: Handle,
        text: Handle,
    }

    impl Drop for Page<'_> {
        fn drop(&mut self) {
            unsafe {
                if !self.text.is_null() {
                    (self.doc.pdfium.FPDFText_ClosePage)(self.text);
                }
                (self.doc.pdfium.FPDF_ClosePage)(self.handle);
            }
        }
    }

    /// Reads the file and then requests from stdin, and answers on stdout.
    pub fn work(library: &Path) {
        let (mut input, mut output) = (io::stdin().lock(), io::stdout().lock());
        let pdfium = match Pdfium::load(library) {
            Ok(pdfium) => pdfium,
            Err(e) => return eprintln!("PDFium did not load: {e}"),
        };
        unsafe { (pdfium.FPDF_InitLibrary)() };
        // From here on, nothing in the file can write to the user's files or start programs.
        if let Err(e) = crate::platform::drop_rights() {
            return eprintln!("the PDF process could not give up its rights: {e}");
        }
        let (Ok(password), Ok(file)) = (read_block(&mut input), read_block(&mut input)) else { return };
        let Ok(password) = CString::new(password) else { return };
        let handle = unsafe { (pdfium.FPDF_LoadMemDocument64)(file.as_ptr().cast(), file.len(), password.as_ptr()) };
        if handle.is_null() {
            let error = if unsafe { (pdfium.FPDF_GetLastError)() } == 4 { "password" } else { "format" };
            let _ = write_block(&mut output, json!({ "error": error }).to_string().as_bytes());
            return;
        }
        // Version 2 of the structure, without any callbacks: forms are shown but cannot run scripts.
        let mut callbacks = [0_usize; 64];
        callbacks[0] = 2;
        let forms = unsafe { (pdfium.FPDFDOC_InitFormFillEnvironment)(handle, callbacks.as_mut_ptr().cast()) };
        let pages = unsafe { (pdfium.FPDF_GetPageCount)(handle) };
        let doc = Document { pdfium, handle, forms, pages };
        let sizes: Vec<[f64; 2]> = (0..pages).map(|i| doc.size(i)).collect();
        let mut answer = json!({ "pages": sizes }).to_string().into_bytes();
        while write_block(&mut output, &answer).is_ok()
            && let Ok(request) = read_block(&mut input)
        {
            let request: Value = serde_json::from_slice(&request).unwrap_or_default();
            let page = request["page"].as_i64().unwrap_or(0) as c_int;
            if request["do"] == json!("save") {
                // This changes the document, so nothing else can follow.
                let made = doc.save(&request, &mut input).unwrap_or_default();
                drop(write_block(&mut output, &made));
                return;
            }
            answer = match request["do"].as_str().unwrap_or_default() {
                "picture" => doc.picture(page, request["width"].as_u64().unwrap_or(800) as usize).unwrap_or_default(),
                "print" => doc.for_printer(page, &request).unwrap_or_default(),
                "text" => doc.text(page).to_string().into_bytes(),
                "find" => doc.find(request["text"].as_str().unwrap_or_default()).to_string().into_bytes(),
                _ => Vec::new(),
            };
        }
    }

    impl Document {
        /// Puts pages of this and the files that follow in the given order, in place.
        fn save(&self, request: &Value, input: &mut impl io::Read) -> Option<Vec<u8>> {
            let wanted: Vec<(usize, c_int)> = serde_json::from_value(request["pages"].clone()).ok()?;
            let own = self.pages as usize;
            let mut kept = vec![false; own];
            for (_, page) in wanted.iter().filter(|(file, _)| *file == 0) {
                *kept.get_mut(usize::try_from(*page).ok()?)? = true;
            }
            // Where each page is once all files are in one: first the pages that stay, then file after file.
            let mut places: Vec<(usize, c_int)> = (0..self.pages).filter(|p| kept[*p as usize]).map(|p| (0, p)).collect();
            let p = &self.pdfium;
            let mut count = self.pages;
            for file in 1..=request["files"].as_u64()? as usize {
                let (password, bytes) = (CString::new(read_block(input).ok()?).ok()?, read_block(input).ok()?);
                let pages: Vec<c_int> = wanted.iter().filter(|(f, _)| *f == file).map(|(_, p)| *p).collect();
                if pages.is_empty() {
                    continue;
                }
                // PDFium reads from the bytes for as long as the document is open.
                let bytes = bytes.leak();
                let done = unsafe {
                    let other = (p.FPDF_LoadMemDocument64)(bytes.as_ptr().cast(), bytes.len(), password.as_ptr());
                    !other.is_null() && (p.FPDF_ImportPagesByIndex)(self.handle, other, pages.as_ptr(), pages.len() as c_ulong, count) != 0
                };
                if !done {
                    return None;
                }
                count += pages.len() as c_int;
                places.extend(pages.into_iter().map(|p| (file, p)));
            }
            for page in (0..own).rev().filter(|p| !kept[*p]) {
                unsafe { (p.FPDFPage_Delete)(self.handle, page as c_int) };
            }
            let order: Vec<c_int> = wanted.iter().map(|w| places.iter().position(|p| p == w).map(|i| i as c_int)).collect::<Option<_>>()?;
            if order.is_empty() || order.len() != places.len() {
                return None;
            }
            let sorted = order.is_sorted();
            if !sorted && unsafe { (p.FPDF_MovePages)(self.handle, order.as_ptr(), order.len() as c_ulong, 0) } == 0 {
                return None;
            }
            let mut output = Output { version: 1, write: collect, bytes: Vec::new() };
            const WHOLE: c_ulong = 2;
            (unsafe { (p.FPDF_SaveAsCopy)(self.handle, &raw mut output, WHOLE) } != 0).then_some(output.bytes)
        }

        fn size(&self, index: c_int) -> [f64; 2] {
            let (mut w, mut h) = (0.0, 0.0);
            unsafe { (self.pdfium.FPDF_GetPageSizeByIndex)(self.handle, index, &mut w, &mut h) };
            if w > 0.0 && h > 0.0 { [w, h] } else { [612.0, 792.0] }
        }

        fn page(&self, index: c_int, text: bool) -> Option<Page<'_>> {
            if index < 0 || index >= self.pages {
                return None;
            }
            let handle = unsafe { (self.pdfium.FPDF_LoadPage)(self.handle, index) };
            if handle.is_null() {
                return None;
            }
            let text = if text { unsafe { (self.pdfium.FPDFText_LoadPage)(handle) } } else { null_mut() };
            Some(Page { doc: self, handle, text })
        }

        /// Draws the rows from `top` on of a picture with the given width and full height.
        /// A pixel has four bytes, of which the fourth is not used.
        fn draw(&self, page: &Page, [width, full, top, height]: [usize; 4], rotate: c_int, flags: c_int) -> Option<Vec<u8>> {
            if width == 0 || height == 0 || width.checked_mul(height)? > 120_000_000 || full.max(top) > 1 << 20 {
                return None;
            }
            let mut pixels = vec![0_u8; width * height * 4];
            let (w, h, y, all) = (width as c_int, height as c_int, -(top as c_int), full as c_int);
            // SAFETY: the buffer has the stated size and outlives the bitmap.
            unsafe {
                let p = &self.pdfium;
                let bitmap = (p.FPDFBitmap_CreateEx)(w, h, BGRX, pixels.as_mut_ptr().cast(), w * 4);
                if bitmap.is_null() {
                    return None;
                }
                (p.FPDFBitmap_FillRect)(bitmap, 0, 0, w, h, 0xffff_ffff);
                (p.FPDF_RenderPageBitmap)(bitmap, page.handle, 0, y, w, all, rotate, flags);
                if !self.forms.is_null() {
                    (p.FPDF_FFLDraw)(self.forms, bitmap, page.handle, 0, y, w, all, rotate, flags);
                }
                (p.FPDFBitmap_Destroy)(bitmap);
            }
            Some(pixels)
        }

        fn picture(&self, index: c_int, width: usize) -> Option<Vec<u8>> {
            let page = self.page(index, false)?;
            let width = width.clamp(16, 6000);
            let [w, h] = self.size(index);
            let height = (width as f64 * h / w).round() as usize;
            let mut pixels = self.draw(&page, [width, height, 0, height], 0, ANNOTATIONS | RED_FIRST)?;
            // Red, green and blue move together in place; the unused byte goes.
            for i in 0..width * height {
                pixels.copy_within(i * 4..i * 4 + 3, i * 3);
            }
            pixels.truncate(width * height * 3);
            crate::capture::encode(width as u32, height as u32, &pixels).ok()
        }

        /// A strip of a page as Windows printers take it, turned when that suits the paper better.
        fn for_printer(&self, index: c_int, request: &Value) -> Option<Vec<u8>> {
            let page = self.page(index, false)?;
            let get = |name: &str| request[name].as_u64().unwrap_or(0) as usize;
            self.draw(&page, [get("width"), get("height"), get("top"), get("rows")], c_int::from(request["turn"] == json!(true)), ANNOTATIONS | FOR_PRINTING)
        }

        fn text(&self, index: c_int) -> Value {
            let Some(page) = self.page(index, true) else { return json!({}) };
            let p = &self.pdfium;
            let mut lines = Vec::new();
            let count = unsafe { (p.FPDFText_CountRects)(page.text, 0, -1) };
            for i in 0..count.min(20_000) {
                let Some((area, [l, t, r, b])) = page.rect(i) else { continue };
                let length = unsafe { (p.FPDFText_GetBoundedText)(page.text, l, t, r, b, null_mut(), 0) };
                let mut units = vec![0_u16; length.max(0) as usize];
                unsafe { (p.FPDFText_GetBoundedText)(page.text, l, t, r, b, units.as_mut_ptr(), length) };
                lines.push(json!([area, String::from_utf16_lossy(&units).trim_end_matches('\0')]));
            }
            json!({ "lines": lines, "links": page.links() })
        }

        fn find(&self, text: &str) -> Value {
            let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
            let p = &self.pdfium;
            let mut found = Vec::new();
            for index in 0..self.pages {
                let Some(page) = self.page(index, true) else { continue };
                unsafe {
                    let search = (p.FPDFText_FindStart)(page.text, units.as_ptr(), 0, 0);
                    while !search.is_null() && found.len() < MOST_RESULTS && (p.FPDFText_FindNext)(search) != 0 {
                        let (at, count) = ((p.FPDFText_GetSchResultIndex)(search), (p.FPDFText_GetSchCount)(search));
                        let areas: Vec<[f64; 4]> = (0..(p.FPDFText_CountRects)(page.text, at, count)).filter_map(|i| Some(page.rect(i)?.0)).collect();
                        found.push(json!([index, areas]));
                    }
                    if !search.is_null() {
                        (p.FPDFText_FindClose)(search);
                    }
                }
            }
            json!({ "found": found })
        }
    }

    impl Page<'_> {
        /// The rectangle as fractions of the shown page (left, top, width, height), and as PDF
        /// coordinates (left, top, right, bottom).
        fn rect(&self, index: c_int) -> Option<([f64; 4], [f64; 4])> {
            let [mut l, mut t, mut r, mut b] = [0.0; 4];
            let ok = unsafe { (self.doc.pdfium.FPDFText_GetRect)(self.text, index, &mut l, &mut t, &mut r, &mut b) };
            (ok != 0).then(|| (self.shown([l, t, r, b]), [l, t, r, b]))
        }

        fn shown(&self, [l, t, r, b]: [f64; 4]) -> [f64; 4] {
            const FINE: c_int = 100_000;
            let point = |x: f64, y: f64| {
                let (mut dx, mut dy) = (0, 0);
                unsafe { (self.doc.pdfium.FPDF_PageToDevice)(self.handle, 0, 0, FINE, FINE, 0, x, y, &mut dx, &mut dy) };
                (f64::from(dx) / f64::from(FINE), f64::from(dy) / f64::from(FINE))
            };
            let ((x1, y1), (x2, y2)) = (point(l, t), point(r, b));
            [x1.min(x2), y1.min(y2), (x1 - x2).abs(), (y1 - y2).abs()]
        }

        fn links(&self) -> Vec<Value> {
            let p = &self.doc.pdfium;
            let doc = self.doc.handle;
            let (mut at, mut link, mut list) = (0, null_mut(), Vec::new());
            unsafe {
                while list.len() < 2000 && (p.FPDFLink_Enumerate)(self.handle, &mut at, &mut link) != 0 {
                    let mut area = [0.0_f32; 4];
                    if (p.FPDFLink_GetAnnotRect)(link, &mut area) == 0 {
                        continue;
                    }
                    let area = self.shown(area.map(f64::from));
                    let action = (p.FPDFLink_GetAction)(link);
                    let mut dest = (p.FPDFLink_GetDest)(doc, link);
                    if dest.is_null() && !action.is_null() {
                        dest = (p.FPDFAction_GetDest)(doc, action);
                    }
                    if !dest.is_null() {
                        list.push(json!([area, (p.FPDFDest_GetDestPageIndex)(doc, dest)]));
                    } else if !action.is_null() {
                        let length = (p.FPDFAction_GetURIPath)(doc, action, null_mut(), 0);
                        if length > 1 && length < 8000 {
                            let mut bytes = vec![0_u8; length as usize];
                            (p.FPDFAction_GetURIPath)(doc, action, bytes.as_mut_ptr().cast(), length);
                            if let Some(url) = CStr::from_bytes_until_nul(&bytes).ok().and_then(|u| u.to_str().ok()) {
                                list.push(json!([area, url]));
                            }
                        }
                    }
                }
            }
            list
        }
    }
}
