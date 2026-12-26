//! PDF files on Windows: taking them from the engine, the process that reads them, and printing.

use super::windows::devtools;
use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    fs,
    mem::size_of,
    os::windows::io::AsRawHandle,
    path::PathBuf,
    process::Child,
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree},
        Security::{
            AdjustTokenPrivileges, Authorization::ConvertStringSidToSidW, GetLengthSid, PSID, SID_AND_ATTRIBUTES, SetTokenInformation,
            TOKEN_ADJUST_DEFAULT, TOKEN_ADJUST_PRIVILEGES, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenIntegrityLevel,
        },
        System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
            },
            SystemServices::SE_GROUP_INTEGRITY,
            Threading::{
                GetCurrentProcess, OpenProcessToken, PROCESS_MITIGATION_POLICY, ProcessDynamicCodePolicy, ProcessExtensionPointDisablePolicy,
                ProcessImageLoadPolicy, SetProcessMitigationPolicy,
            },
        },
    },
    core::{HSTRING, Interface, PCWSTR, PWSTR, Result, w},
};

thread_local! {
    /// Files that new tabs ask for a second time; see `catch_pdf`.
    static FILLED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// Downloads that are PDF files to look at, by address.
    static FOUND: RefCell<HashMap<String, PathBuf>> = RefCell::new(HashMap::new());
}

fn text(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> String {
    let mut text = PWSTR::null();
    if read(&mut text).is_ok() { take_pwstr(text) } else { String::new() }
}

/// Added to the header of a PDF that this app, and not the site, turns into a download.
const MARK: &str = "x-ingun=1";

/// Lets the engine treat PDF files that would fill a tab as downloads, which the app then shows
/// itself. The engine's viewer needs several times the memory. PDF files inside a page stay with it.
/// `opened` is for a tab that a page opened.
pub fn catch_pdf(webview: &ICoreWebView2, opened: bool) -> Result<()> {
    if !crate::pdf::AVAILABLE {
        return Ok(());
    }
    let main = Rc::new(RefCell::new(String::new()));
    let empty = Rc::new(Cell::new(opened));
    let (frame, unused) = (main.clone(), empty.clone());
    let paused = DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |webview, args| {
        let (Some(webview), Some(args)) = (webview, args) else { return Ok(()) };
        let event: Value = serde_json::from_str(&text(|p| unsafe { args.ParameterObjectAsJson(p) })).unwrap_or_default();
        let id = &event["requestId"];
        let fills_tab = frame.borrow().is_empty() || event["frameId"] == json!(*frame.borrow());
        // An answer that only sends the tab on to another address is not its first page.
        let moved = event["responseStatusCode"].as_u64().is_some_and(|s| (300..400).contains(&s));
        let first = fills_tab && !moved && unused.replace(false);
        // The engine closes a tab that starts with a download, so a PDF would have no tab to be shown in.
        // A page that asks for the file again makes it the second thing in the tab. What a form sent is
        // not sent twice, and neither are other files, because some addresses work only once.
        if first && event["request"]["method"] == json!("GET") && as_download(&event).is_some() {
            FILLED.with_borrow_mut(|f| f.insert(event["request"]["url"].as_str().unwrap_or_default().to_owned()));
            let headers = json!([{"name": "Content-Type", "value": "text/html"}]);
            let page = BASE64_STANDARD.encode("<script>location.reload()</script>");
            devtools(&webview, w!("Fetch.fulfillRequest"), &json!({"requestId": id, "responseCode": 200, "responseHeaders": headers, "body": page}), |_| {});
            return Ok(());
        }
        let (method, parameters) = match as_download(&event).filter(|_| fills_tab && !first) {
            Some(headers) => (w!("Fetch.continueResponse"), json!({"requestId": id, "responseCode": event["responseStatusCode"], "responseHeaders": headers})),
            _ => (w!("Fetch.continueRequest"), json!({"requestId": id})),
        };
        devtools(&webview, method, &parameters, |_| {});
        Ok(())
    }));
    unsafe { webview.GetDevToolsProtocolEventReceiver(w!("Fetch.requestPaused"))?.add_DevToolsProtocolEventReceived(&paused, &mut 0)? };
    watch(webview, &main, || {});
    if opened { watch_opened(webview, main, empty) } else { Ok(()) }
}

/// Asks for a look at every answer that fills a frame, and notes which frame is the tab itself.
fn watch(webview: &ICoreWebView2, main: &Rc<RefCell<String>>, done: impl FnOnce() + 'static) {
    let main = main.clone();
    devtools(webview, w!("Page.getFrameTree"), &json!({}), move |tree| {
        *main.borrow_mut() = tree.unwrap_or_default()["frameTree"]["frame"]["id"].as_str().unwrap_or_default().into();
    });
    let wanted = json!({"patterns": [{"resourceType": "Document", "requestStage": "Response"}]});
    devtools(webview, w!("Fetch.enable"), &wanted, |answer| {
        if let Err(e) = answer {
            eprintln!("PDF files open in the engine's viewer: {e}");
        }
        done();
    });
}

/// A tab that a page opened gets new contents from the engine, which know nothing of what was asked
/// before. So this asks again when the first page starts, and loads a PDF that was faster again.
fn watch_opened(webview: &ICoreWebView2, main: Rc<RefCell<String>>, empty: Rc<Cell<bool>>) -> Result<()> {
    let (starts, again) = (Cell::new(true), main.clone());
    let starting = NavigationStartingEventHandler::create(Box::new(move |webview, _| {
        if let Some(webview) = webview.filter(|_| starts.replace(false)) {
            watch(&webview, &again, || {});
        }
        Ok(())
    }));
    let completed = NavigationCompletedEventHandler::create(Box::new(move |webview, _| {
        let Some(webview) = webview.filter(|_| empty.get()) else { return Ok(()) };
        let (view, main, empty) = (webview.clone(), main.clone(), empty.clone());
        let answer = ExecuteScriptCompletedHandler::create(Box::new(move |_, is_pdf| {
            if is_pdf == "true" {
                empty.set(false);
                let shown = view.clone();
                watch(&view, &main, move || drop(unsafe { shown.Reload() }));
            }
            Ok(())
        }));
        unsafe { webview.ExecuteScript(w!("document.contentType==='application/pdf'"), &answer) }
    }));
    unsafe {
        webview.add_NavigationStarting(&starting, &mut 0)?;
        webview.add_NavigationCompleted(&completed, &mut 0)
    }
}

fn header<'a>(event: &'a Value, name: &str) -> Option<&'a str> {
    let headers = event["responseHeaders"].as_array()?;
    headers.iter().find(|h| h["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(name))).and_then(|h| h["value"].as_str())
}

/// Whether a tab only had the page that asks for this file again.
pub fn take_filled(url: &str) -> bool {
    FILLED.with_borrow_mut(|f| f.remove(url))
}

/// The headers that make a PDF a download, unless the answer is something else or already is one.
fn as_download(event: &Value) -> Option<Vec<Value>> {
    let headers = event["responseHeaders"].as_array()?;
    let find = |name: &str| header(event, name);
    let kind = find("content-type")?.split(';').next()?.trim();
    let old = find("content-disposition").unwrap_or_default();
    if event["responseStatusCode"] != json!(200) || !kind.eq_ignore_ascii_case("application/pdf") || is_attachment(old) {
        return None;
    }
    let name = old.split_once(';').map(|(_, rest)| format!("{rest};")).unwrap_or_default();
    let mut headers: Vec<Value> = headers.iter().filter(|h| !h["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case("content-disposition"))).cloned().collect();
    headers.push(json!({"name": "Content-Disposition", "value": format!("attachment;{name} {MARK}")}));
    Some(headers)
}

fn is_attachment(disposition: &str) -> bool {
    disposition.trim_start().to_ascii_lowercase().starts_with("attachment")
}

/// Notes which downloads are PDF files that the user wants to see. wry reports the same download,
/// and the app asks for these notes when it handles that report.
pub fn hook_pdf(webview: &ICoreWebView2) -> Result<()> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let handler = DownloadStartingEventHandler::create(Box::new(|_, args| {
        let Some(args) = args else { return Ok(()) };
        unsafe {
            let download = args.DownloadOperation()?;
            {
                let (mut why, mut got) = (Default::default(), 0);
                let _ = download.InterruptReason(&mut why);
                let _ = download.BytesReceived(&mut got);
                eprintln!("PROBE starting known={} why={} got={got} path={} args={}", crate::running::known(&download), why.0, text(|p| download.ResultFilePath(p)), text(|p| args.ResultFilePath(p)));
            }
            if crate::running::known(&download) {
                crate::running::note_again(text(|p| download.Uri(p)));
                return args.SetResultFilePath(&HSTRING::from(text(|p| download.ResultFilePath(p))));
            }
            crate::running::note(download.clone());
            eprintln!("PROBE start {} kind={} cd={:?}", text(|p| download.Uri(p)), text(|p| download.MimeType(p)), text(|p| download.ContentDisposition(p)));
            download.add_StateChanged(&StateChangedEventHandler::create(Box::new(|d, _| {
                if let Some(d) = d {
                    let (mut state, mut why, mut can, mut got) = (Default::default(), Default::default(), Default::default(), 0);
                    d.State(&mut state)?;
                    d.InterruptReason(&mut why)?;
                    d.CanResume(&mut can)?;
                    d.BytesReceived(&mut got)?;
                    eprintln!("PROBE state={} why={} resume={} got={got} {} {}", state.0, why.0, can.as_bool(), text(|p| d.Uri(p)), text(|p| d.ResultFilePath(p)));
                }
                Ok(())
            })), &mut 0)?;
            let kind = text(|p| download.MimeType(p));
            let disposition = text(|p| download.ContentDisposition(p));
            let saved_on_purpose = is_attachment(&disposition) && !disposition.contains(MARK);
            if !crate::pdf::AVAILABLE || saved_on_purpose || !kind.eq_ignore_ascii_case("application/pdf") {
                if crate::running::asking() {
                    let (args, deferral) = (args.clone(), args.GetDeferral()?);
                    crate::running::wait(text(|p| download.Uri(p)), Box::new(move |path| {
                        let told = match path {
                            Some(path) => args.SetResultFilePath(&HSTRING::from(path.as_os_str())),
                            None => args.SetCancel(true),
                        };
                        if let Err(e) = told.and_then(|()| deferral.Complete()) {
                            eprintln!("could not answer the download: {e}");
                        }
                    }));
                }
                return Ok(());
            }
            let name = PathBuf::from(text(|p| args.ResultFilePath(p)));
            let folder = crate::pdf::cache().join(NEXT.fetch_add(1, Ordering::Relaxed).to_string());
            if fs::create_dir_all(&folder).is_err() {
                return Ok(());
            }
            let path = folder.join(name.file_name().unwrap_or("document.pdf".as_ref()));
            args.SetResultFilePath(&HSTRING::from(path.as_os_str()))?;
            FOUND.with_borrow_mut(|f| f.insert(text(|p| download.Uri(p)), path));
        }
        Ok(())
    }));
    if let Ok(v) = webview.cast::<ICoreWebView2_26>() {
        let check = SaveFileSecurityCheckStartingEventHandler::create(Box::new(|_, args| {
            if let Some(args) = args {
                eprintln!("PROBE security check ext={} path={}", text(|p| unsafe { args.FileExtension(p) }), text(|p| unsafe { args.FilePath(p) }));
                unsafe { args.SetSuppressDefaultPolicy(true)? };
            }
            Ok(())
        }));
        unsafe { v.add_SaveFileSecurityCheckStarting(&check, &mut 0)? };
    } else {
        eprintln!("PROBE no _26");
    }
    unsafe { webview.cast::<ICoreWebView2_4>()?.add_DownloadStarting(&handler, &mut 0) }
}

pub fn take_pdf(url: &str) -> Option<PathBuf> {
    FOUND.with_borrow_mut(|f| f.remove(url))
}

/// Holds a process that ends with this one, cannot start others and has a limit on memory.
pub struct Job(HANDLE);

// SAFETY: job handles may be used from any thread.
unsafe impl Send for Job {}

impl Job {
    pub fn around(process: &Child) -> std::io::Result<Self> {
        unsafe {
            let job = Self(CreateJobObjectW(None, PCWSTR::null())?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
            limits.BasicLimitInformation.ActiveProcessLimit = 1;
            limits.ProcessMemoryLimit = 2 << 30;
            SetInformationJobObject(job.0, JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32)?;
            AssignProcessToJobObject(job.0, HANDLE(process.as_raw_handle()))?;
            Ok(job)
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Low integrity takes away writing to the user's files, settings and other programs. The process
/// can also no longer load libraries from elsewhere or make code while it runs.
pub fn drop_rights() -> Result<()> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_DEFAULT | TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token)?;
        AdjustTokenPrivileges(token, true, None, 0, None, None)?;
        let mut low = PSID::default();
        ConvertStringSidToSidW(w!("S-1-16-4096"), &mut low)?;
        let label = TOKEN_MANDATORY_LABEL { Label: SID_AND_ATTRIBUTES { Sid: low, Attributes: SE_GROUP_INTEGRITY as u32 } };
        let size = size_of::<TOKEN_MANDATORY_LABEL>() as u32 + GetLengthSid(low);
        let lowered = SetTokenInformation(token, TokenIntegrityLevel, (&raw const label).cast(), size);
        LocalFree(Some(HLOCAL(low.0)));
        let _ = CloseHandle(token);
        lowered?;
        let forbid = |policy: PROCESS_MITIGATION_POLICY, flags: u32| SetProcessMitigationPolicy(policy, (&raw const flags).cast(), size_of::<u32>());
        forbid(ProcessDynamicCodePolicy, 1)?;
        // No libraries from other computers or from folders that low integrity can write to.
        forbid(ProcessImageLoadPolicy, 0b11)?;
        forbid(ProcessExtensionPointDisablePolicy, 1)
    }
}
