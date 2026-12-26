//! The window that installs the app: a short introduction, two choices and one button.
//!
//! On Windows the work is done by the Inno Setup program inside this one, which also knows how to
//! update and uninstall. On macOS the app is copied out of this app's own folder.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[path = "windows.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod system;
#[cfg(target_os = "linux")]
#[path = "preview.rs"]
mod system;

use serde_json::{Value, json};
use std::path::PathBuf;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon, WindowBuilder},
};
use wry::{WebContext, WebViewBuilder, http::Response};

pub enum Msg {
    Page(Value),
    Progress(u32),
    Done(Result<(), String>),
    #[cfg(feature = "testing")]
    Test(String),
}

/// What the user chose.
pub struct Choice {
    pub everyone: bool,
    pub desktop: bool,
    /// None for the usual place.
    pub folder: Option<PathBuf>,
}

pub type Proxy = EventLoopProxy<Msg>;

fn main() {
    if let Some(code) = system::without_window() {
        std::process::exit(code);
    }
    let work = system::work_folder();
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let icon = Icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(), 64, 64).ok();
    let builder = WindowBuilder::new()
        .with_title("IngUn Browser")
        .with_inner_size(LogicalSize::new(920.0, 580.0))
        .with_resizable(false)
        .with_window_icon(icon);
    let window = system::shape(builder).build(&events).expect("a window");
    system::finish(&window);

    let info = json!({
        "version": env!("CARGO_PKG_VERSION"), "os": std::env::consts::OS.replace("macos", "mac"), "lang": system::language(),
        "folder": system::folder(system::everyone()), "everyone": system::everyone(), "installed": system::installed(),
    });
    let info: String = url::form_urlencoded::byte_serialize(info.to_string().as_bytes()).collect::<String>().replace('+', "%20");
    let mut context = WebContext::new(Some(work.join("view")));
    let proxy = events.create_proxy();
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("ingun".into(), |_, request| {
            let (kind, body): (_, &'static [u8]) = match request.uri().path() {
                "/logo.png" => ("image/png", include_bytes!("../../assets/icon-256.png")),
                _ => ("text/html; charset=utf-8", include_bytes!("ui.html")),
            };
            Response::builder().header("Content-Type", kind).body(body.into()).unwrap_or_default()
        })
        .with_url(format!("ingun://setup/#{info}"))
        .with_navigation_handler(|url| url.starts_with("ingun://setup/") || url.starts_with("http://ingun.setup/"))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |request| {
            if let Ok(message) = serde_json::from_str(request.body()) {
                let _ = proxy.send_event(Msg::Page(message));
            }
        });
    #[cfg(not(target_os = "linux"))]
    let view = builder.build(&window);
    #[cfg(target_os = "linux")]
    let view = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(window.default_vbox().expect("a box"))
    };
    let mut view = view.ok();
    let proxy = events.create_proxy();
    #[cfg(feature = "testing")]
    {
        let proxy = proxy.clone();
        std::thread::spawn(move || std::io::stdin().lines().map_while(Result::ok).for_each(|line| drop(proxy.send_event(Msg::Test(line)))));
    }

    let mut folder = None;
    let mut busy = false;
    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let run = |script: String| {
            if let Some(view) = &view {
                let _ = view.evaluate_script(&script);
            }
        };
        match event {
            Event::UserEvent(Msg::Progress(percent)) => run(format!("progress({percent})")),
            Event::UserEvent(Msg::Done(result)) => {
                busy = false;
                match result {
                    Ok(()) => run("progress(100);show('done')".into()),
                    Err(e) => {
                        eprintln!("not installed: {e}");
                        run("failed()".into());
                    }
                }
            }
            #[cfg(feature = "testing")]
            Event::UserEvent(Msg::Test(line)) => run(line),
            Event::UserEvent(Msg::Page(message)) => match message["c"].as_str().unwrap_or_default() {
                "drag" => drop(window.drag_window()),
                "minimize" => window.set_minimized(true),
                "folder" => {
                    if let Some(chosen) = system::pick_folder(&window) {
                        run(format!("folder({})", json!(chosen)));
                        folder = Some(chosen);
                    }
                }
                "everyone" => {
                    folder = None;
                    run(format!("folder({})", json!(system::folder(message["on"] == json!(true)))));
                }
                "install" if !busy => {
                    busy = true;
                    let choice = Choice { everyone: message["everyone"] == json!(true), desktop: message["desktop"] == json!(true), folder: folder.clone() };
                    let (proxy, work) = (proxy.clone(), work.clone());
                    std::thread::spawn(move || {
                        let done = system::install(&choice, &work, &proxy);
                        let _ = proxy.send_event(Msg::Done(done));
                    });
                }
                "open" => {
                    system::open();
                    *flow = ControlFlow::Exit;
                }
                "close" if !busy => *flow = ControlFlow::Exit,
                _ => {}
            },
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } if !busy => *flow = ControlFlow::Exit,
            Event::LoopDestroyed => {
                view = None;
                window.set_visible(false);
                // The engine needs a moment to let go of its files, on a slow computer more than three seconds.
                for _ in 0..100 {
                    if std::fs::remove_dir_all(&work).is_ok() || !work.exists() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            }
            _ => {}
        }
    });
}
