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

/// The engine's side of a tab.
pub type Page = ICoreWebView2;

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

/// Runs in the engine's own PDF viewer, which shows what `catch_pdf` leaves to it. Its print button would open
/// the dialog of Windows; this has the app asked instead. `ingunSystem` presses the button for real.
const VIEWER_SCRIPT: &str = r"(()=>{if(self.ingunSystem)return;let button,real=false;
self.ingunSystem=()=>{real=true;button?.click();real=false};
addEventListener('click',e=>{const found=!real&&e.composedPath().find(n=>n.id==='print');
if(!found)return;button=found;e.preventDefault();e.stopImmediatePropagation();ingunPrint('')},true)})()";

/// For every page and the frames directly inside it: a PDF that a script asks to print also comes to the app.
/// `print.system` is the engine's own way.
pub const PRINT_SCRIPT: &str = r"if(document.contentType==='application/pdf'&&(self===top||parent===top)&&window.chrome?.webview){
const real=window.print,view=chrome.webview;window.print=Object.assign(()=>view.postMessage('ingun:print'),{system:()=>real.call(window)})}";
/// What that script sends.
pub const PRINT_MESSAGE: &str = "ingun:print";

/// Reads the file that a frame shows, as Base64.
const READ_SCRIPT: &str = r"fetch(location.href,{cache:'force-cache'}).then(r=>{if(!r.ok)throw 0;return r.blob()}).then(b=>new Promise((done,fail)=>{
if(b.size>1e8)return fail(0);const f=new FileReader;f.onload=()=>done(f.result.slice(f.result.indexOf(',')+1));f.onerror=fail;f.readAsDataURL(b)}))";

/// A viewer of the engine that this tab listens to, and the frame in it that has the address of the file.
#[derive(Clone, Default)]
struct Viewer {
    target: String,
    session: String,
    frame: String,
}

/// Has the print button of the engine's PDF viewer open the app's print page. The viewer is a page of its
/// own next to the tab's, so the debugging interface has to lead there.
pub fn hook_viewer(webview: &ICoreWebView2, id: u32, proxy: &crate::Proxy) -> Result<()> {
    let viewers: Rc<RefCell<Vec<Viewer>>> = Rc::default();
    let listen = |event: PCWSTR, run: Box<dyn Fn(&ICoreWebView2, String, Value)>| unsafe {
        let handler = DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |webview, args| {
            let (Some(webview), Some(args)) = (webview, args) else { return Ok(()) };
            let event = serde_json::from_str(&text(|p| args.ParameterObjectAsJson(p))).unwrap_or_default();
            let session = args.cast::<ICoreWebView2DevToolsProtocolEventReceivedEventArgs2>().map(|a| text(|p| a.SessionId(p))).unwrap_or_default();
            run(&webview, session, event);
            Ok(())
        }));
        webview.GetDevToolsProtocolEventReceiver(event)?.add_DevToolsProtocolEventReceived(&handler, &mut 0)
    };
    for event in [w!("Target.targetCreated"), w!("Target.targetInfoChanged")] {
        let known = viewers.clone();
        listen(event, Box::new(move |webview, _, event| {
            let (target, info) = (event["targetInfo"]["targetId"].as_str().unwrap_or_default().to_owned(), &event["targetInfo"]);
            let is_viewer = info["type"] == json!("webview") && info["url"].as_str().is_some_and(|u| u.starts_with("chrome-extension://") && u.contains("pdf"));
            if !is_viewer || known.borrow().iter().any(|v| v.target == target) {
                return;
            }
            known.borrow_mut().push(Viewer { target: target.clone(), ..Viewer::default() });
            // Every tab hears of the viewers of all tabs.
            let (parent, page) = (info["parentId"].clone(), webview.clone());
            devtools(webview, w!("Target.getTargetInfo"), &json!({}), move |own| {
                if own.unwrap_or_default()["targetInfo"]["targetId"] == parent {
                    devtools(&page, w!("Target.attachToTarget"), &json!({"targetId": target, "flatten": true}), not_listening);
                }
            });
        }))?;
    }
    let known = viewers.clone();
    listen(w!("Target.attachedToTarget"), Box::new(move |webview, parent, event| {
        let session = event["sessionId"].as_str().unwrap_or_default().to_owned();
        let mut viewers = known.borrow_mut();
        if let Some(viewer) = viewers.iter_mut().find(|v| event["targetInfo"]["targetId"] == json!(v.target)) {
            viewer.session = session.clone();
            #[cfg(feature = "testing")]
            LAST_VIEWER.set(session.clone());
            in_session(webview, &session, w!("Runtime.enable"), &json!({}), |_| {});
            in_session(webview, &session, w!("Runtime.addBinding"), &json!({"name": "ingunPrint"}), |_| {});
            in_session(webview, &session, w!("Runtime.evaluate"), &json!({"expression": VIEWER_SCRIPT}), |_| {});
            in_session(webview, &session, w!("Target.setAutoAttach"), &json!({"autoAttach": true, "waitForDebuggerOnStart": false, "flatten": true}), |_| {});
        } else if let Some(viewer) = viewers.iter_mut().find(|v| !parent.is_empty() && v.session == parent) {
            viewer.frame = session;
        }
    }))?;
    let known = viewers.clone();
    listen(w!("Target.targetDestroyed"), Box::new(move |_, _, event| known.borrow_mut().retain(|v| event["targetId"] != json!(v.target))))?;
    let proxy = proxy.clone();
    listen(w!("Runtime.bindingCalled"), Box::new(move |_, session, event| {
        let viewer = viewers.borrow().iter().find(|v| v.session == session).cloned();
        if let Some(viewer) = viewer.filter(|_| event["name"] == json!("ingunPrint")) {
            let _ = proxy.send_event(crate::Msg::PrintViewer(id, viewer.session, viewer.frame));
        }
    }))?;
    find_viewers(webview);
    // A tab that a page opened gets new contents from the engine, which know nothing of what was asked before.
    let completed = NavigationCompletedEventHandler::create(Box::new(|webview, _| {
        if let Some(webview) = webview {
            find_viewers(&webview);
        }
        Ok(())
    }));
    unsafe { webview.add_NavigationCompleted(&completed, &mut 0) }
}

/// Asks to hear of viewers. A viewer starts as something of no particular kind, so only what it cannot be is left out.
fn find_viewers(webview: &ICoreWebView2) {
    let others = ["page", "tab", "iframe", "browser", "worker", "shared_worker", "service_worker"].map(|kind| json!({"type": kind, "exclude": true}));
    let filter: Vec<Value> = others.into_iter().chain([json!({})]).collect();
    devtools(webview, w!("Target.setDiscoverTargets"), &json!({"discover": true, "filter": filter}), not_listening);
}

fn not_listening(answer: std::result::Result<Value, String>) {
    if let Err(e) = answer {
        eprintln!("the print button of the engine's PDF viewer opens the system's dialog: {e}");
    }
}

fn in_session(webview: &ICoreWebView2, session: &str, method: PCWSTR, parameters: &Value, done: impl FnOnce(std::result::Result<Value, String>) + 'static) {
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, text| {
        done(result.map_err(|e| e.to_string()).and_then(|()| serde_json::from_str(&text).map_err(|e| e.to_string())));
        Ok(())
    }));
    let call = || unsafe { webview.cast::<ICoreWebView2_11>()?.CallDevToolsProtocolMethodForSession(&HSTRING::from(session), method, &HSTRING::from(parameters.to_string()), &handler) };
    if let Err(e) = call() {
        eprintln!("the engine refused a request: {e}");
    }
}

thread_local! {
    /// The frame that a script wanted printed last.
    static ASKING: RefCell<Option<ICoreWebView2Frame>> = const { RefCell::new(None) };
}

/// Hears of scripts that print a PDF in a frame of the page.
pub fn hook_frames(webview: &ICoreWebView2, id: u32, proxy: &crate::Proxy) -> Result<()> {
    let proxy = proxy.clone();
    let created = FrameCreatedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        let proxy = proxy.clone();
        let said = FrameWebMessageReceivedEventHandler::create(Box::new(move |frame, args| {
            let Some(args) = args else { return Ok(()) };
            if text(|p| unsafe { args.TryGetWebMessageAsString(p) }) == PRINT_MESSAGE {
                ASKING.set(frame);
                let _ = proxy.send_event(crate::Msg::PrintFrame(id, text(|p| unsafe { args.Source(p) })));
            }
            Ok(())
        }));
        unsafe { args.Frame()?.cast::<ICoreWebView2Frame2>()?.add_WebMessageReceived(&said, &mut 0) }
    }));
    unsafe { webview.cast::<ICoreWebView2_4>()?.add_FrameCreated(&created, &mut 0) }
}

/// Reads the PDF that a frame of the page shows, or lets the engine print it.
pub fn print_frame(webview: &ICoreWebView2, address: String, done: impl FnOnce(PathBuf) + 'static) {
    let page = webview.clone();
    devtools(webview, w!("Page.getFrameTree"), &json!({}), move |tree| {
        let done = move |file: Option<PathBuf>| match (file, ASKING.take()) {
            (Some(path), _) => done(path),
            (None, Some(frame)) => {
                let ignore = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
                let _ = frame.cast::<ICoreWebView2Frame2>().and_then(|f| unsafe { f.ExecuteScript(w!("print.system()"), &ignore) });
            }
            _ => {}
        };
        match frame_at(&tree.unwrap_or_default()["frameTree"], &address) {
            Some(place) => read_frame(&page, &place, &address, done),
            None => done(None),
        }
    });
}

/// What `print_viewer` found out about the file behind a viewer.
pub enum Shown {
    /// It fills the tab.
    Tab,
    /// It is part of the page, and this is a copy.
    File(PathBuf),
    /// There was no way to read it.
    Unknown,
}

/// Finds out what a viewer shows. A file in a page is read again by the frame it is in. Files with a
/// password or limits on printing stay with the engine, which knows how to treat them.
pub fn print_viewer(webview: &ICoreWebView2, frame: String, done: impl FnOnce(Shown) + 'static) {
    let page = webview.clone();
    devtools(webview, w!("Page.getFrameTree"), &json!({}), move |tree| {
        let tree = tree.unwrap_or_default()["frameTree"].take();
        if tree["frame"]["mimeType"] == json!("application/pdf") {
            return done(Shown::Tab);
        }
        let inner = page.clone();
        in_session(&page, &frame.clone(), w!("Runtime.evaluate"), &json!({"expression": "location.href"}), move |address| {
            let address = address.unwrap_or_default()["result"]["value"].as_str().unwrap_or_default().to_owned();
            let done = |file: Option<PathBuf>| done(file.map_or(Shown::Unknown, Shown::File));
            // The frame in the page may read what only the page can, such as a blob. A frame of another site is
            // out of reach there.
            match frame_at(&tree, &address) {
                Some(place) => read_frame(&inner, &place, &address, done),
                None => in_session(&inner, &frame, w!("Runtime.evaluate"), &reading(), move |a| done(keep(a, &address))),
            }
        });
    });
}

fn reading() -> Value {
    json!({"expression": READ_SCRIPT, "awaitPromise": true, "returnByValue": true})
}

/// Has a frame of the page read its own file, apart from the page's scripts.
fn read_frame(webview: &ICoreWebView2, frame: &str, address: &str, done: impl FnOnce(Option<PathBuf>) + 'static) {
    let (page, address) = (webview.clone(), address.to_owned());
    devtools(webview, w!("Page.createIsolatedWorld"), &json!({"frameId": frame}), move |world| {
        let mut read = reading();
        read["contextId"] = world.unwrap_or_default()["executionContextId"].take();
        devtools(&page, w!("Runtime.evaluate"), &read, move |a| done(keep(a, &address)));
    });
}

/// Puts what a frame read into a file.
fn keep(answer: std::result::Result<Value, String>, address: &str) -> Option<PathBuf> {
    let data = BASE64_STANDARD.decode(answer.ok()?["result"]["value"].as_str()?).ok()?;
    let name = address.split(['?', '#']).next()?.rsplit('/').next()?;
    let locked = data.windows(8).any(|w| w == b"/Encrypt");
    if locked { None } else { crate::pdf::keep(name, &data) }
}

/// The id of the frame that shows a PDF from this address.
fn frame_at(tree: &Value, address: &str) -> Option<String> {
    let frame = &tree["frame"];
    if frame["mimeType"] == json!("application/pdf") && frame["url"] == json!(address) {
        return frame["id"].as_str().map(str::to_owned);
    }
    tree["childFrames"].as_array()?.iter().find_map(|f| frame_at(f, address))
}

#[cfg(feature = "testing")]
thread_local!(static LAST_VIEWER: RefCell<String> = const { RefCell::new(String::new()) });

/// Runs a script in the viewer that opened last.
#[cfg(feature = "testing")]
pub fn ask_viewer(webview: &ICoreWebView2, script: &str) {
    let show = |answer: std::result::Result<Value, String>| println!("{}", json!({"eval": answer.unwrap_or_default()["result"]["value"]}));
    in_session(webview, &LAST_VIEWER.with_borrow(Clone::clone), w!("Runtime.evaluate"), &json!({"expression": script, "returnByValue": true}), show);
}

/// Opens the dialog of Windows, as the viewer's button does by itself.
pub fn print_in_viewer(webview: &ICoreWebView2, session: &str) {
    in_session(webview, session, w!("Runtime.evaluate"), &json!({"expression": "ingunSystem()", "userGesture": true}), |_| {});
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
