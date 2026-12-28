//! Native menus. Each item's id is the JSON command it runs, the same as the interface sends.

use muda::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, accelerator::Accelerator};
use serde_json::{Value, json};

pub struct Builder {
    menu: Menu,
    thai: bool,
}

impl Builder {
    pub fn new(thai: bool) -> Self {
        Self { menu: Menu::new(), thai }
    }

    fn append(&self, item: &dyn IsMenuItem) {
        if let Err(e) = self.menu.append(item) {
            eprintln!("menu item skipped: {e}");
        }
    }

    pub fn item(self, thai: &str, english: &str, keys: &str, command: Value) -> Self {
        let item = make_item(if self.thai { thai } else { english }, keys, command);
        self.append(&item);
        self
    }

    /// An item that is greyed out unless `on`.
    pub fn item_if(self, on: bool, thai: &str, english: &str, command: Value) -> Self {
        let item = make_item(if self.thai { thai } else { english }, "", command);
        item.set_enabled(on);
        self.append(&item);
        self
    }

    pub fn check(self, thai: &str, english: &str, checked: bool, command: Value) -> Self {
        let text = if self.thai { thai } else { english };
        self.append(&CheckMenuItem::with_id(command.to_string(), text, true, checked, None));
        self
    }

    pub fn line(self) -> Self {
        self.append(&PredefinedMenuItem::separator());
        self
    }

    pub fn build(self) -> Menu {
        self.menu
    }
}

fn make_item(text: &str, keys: &str, command: Value) -> MenuItem {
    let accelerator = (!keys.is_empty()).then(|| keys.parse::<Accelerator>().expect("valid shortcut"));
    // A literal & would underline the next letter.
    MenuItem::with_id(command.to_string(), text.replace('&', "&&"), true, accelerator)
}

pub fn main(thai: bool, zoom: f64, play: bool) -> Menu {
    let private = if cfg!(target_os = "macos") { "Cmd+Shift+P" } else { "Ctrl+Shift+P" };
    let mut menu = Builder::new(thai);
    if play {
        menu = menu.item("เล่นใน IngUn Media", "Play in IngUn Media", "", json!({"c": "playPage"})).line();
    }
    menu.item("แท็บใหม่", "New tab", "CmdOrCtrl+T", json!({"c": "new"}))
        .item("หน้าต่างใหม่", "New window", "CmdOrCtrl+N", json!({"c": "window"}))
        .item("หน้าต่างส่วนตัวใหม่", "New private window", private, json!({"c": "private"}))
        .item("เปิดแท็บที่ปิดไป", "Reopen closed tab", "CmdOrCtrl+Shift+T", json!({"c": "reopen"}))
        .line()
        .item("บุ๊กมาร์ก", "Bookmarks", "", json!({"c": "open", "url": "ingun:bookmarks"}))
        .item("ประวัติ", "History", "", json!({"c": "open", "url": "ingun:history"}))
        .item("ดาวน์โหลด", "Downloads", "", json!({"c": "open", "url": "ingun:downloads"}))
        .item("บัญชีและรหัสผ่าน", "Account and passwords", "", json!({"c": "open", "url": "ingun:account"}))
        .line()
        .item("ขยาย", "Zoom in", "CmdOrCtrl+Equal", json!({"c": "zoomIn"}))
        .item("ย่อ", "Zoom out", "CmdOrCtrl+Minus", json!({"c": "zoomOut"}))
        .item(
            &format!("ขนาดปกติ (ตอนนี้ {:.0}%)", zoom * 100.0),
            &format!("Reset zoom (now {:.0}%)", zoom * 100.0),
            "CmdOrCtrl+0",
            json!({"c": "zoomReset"}),
        )
        .line()
        .item("ค้นหาในหน้านี้", "Find in page", "CmdOrCtrl+F", json!({"c": "find"}))
        .item("พิมพ์", "Print", "CmdOrCtrl+P", json!({"c": "print"}))
        .item("Capture หน้าเว็บ…", "Capture page…", "CmdOrCtrl+Shift+S", json!({"c": "captureMenu"}))
        .item("เต็มจอ", "Full screen", if cfg!(target_os = "macos") { "Ctrl+Cmd+F" } else { "F11" }, json!({"c": "fullscreen"}))
        .item("เครื่องมือนักพัฒนา", "Developer tools", if cfg!(target_os = "macos") { "Alt+Cmd+I" } else { "F12" }, json!({"c": "devtools"}))
        .line()
        .item("การตั้งค่า", "Settings", "", json!({"c": "open", "url": "ingun:settings"}))
        .item("ออกจากโปรแกรม", "Quit", if cfg!(target_os = "macos") { "Cmd+Q" } else { "Ctrl+Shift+Q" }, json!({"c": "quit"}))
        .build()
}

pub struct TabFacts {
    pub pinned: bool,
    pub muted: bool,
    pub awake: bool,
    pub many: bool,
}

pub fn tab(thai: bool, id: u32, tab: &TabFacts) -> Menu {
    let mut menu = Builder::new(thai)
        .item("แท็บใหม่", "New tab", "", json!({"c": "new"}))
        .item("โหลดใหม่", "Reload tab", "", json!({"c": "reload", "id": id}))
        .item("ทำซ้ำแท็บ", "Duplicate tab", "", json!({"c": "duplicate", "id": id}))
        .check("ปักหมุดแท็บ", "Pin tab", tab.pinned, json!({"c": "pin", "id": id}));
    if platform_can_mute() {
        menu = menu.check("ปิดเสียงแท็บ", "Mute tab", tab.muted, json!({"c": "mute", "id": id}));
    }
    if tab.awake {
        menu = menu.item("พักแท็บนี้เพื่อคืน RAM", "Put tab to sleep", "", json!({"c": "sleep", "id": id}));
    }
    menu = menu.line().item("ปิดแท็บ", "Close tab", "", json!({"c": "close", "id": id}));
    if tab.many {
        menu = menu.item("ปิดแท็บอื่น", "Close other tabs", "", json!({"c": "closeOthers", "id": id}));
    }
    menu.item("เปิดแท็บที่ปิดไป", "Reopen closed tab", "", json!({"c": "reopen"})).build()
}

/// The videos of a page, to pick one for IngUn Downloader.
pub fn media(thai: bool, tab: u32, videos: &[(String, &str)]) -> Menu {
    let title = if thai { "ดาวน์โหลดด้วย IngUn Downloader" } else { "Download with IngUn Downloader" };
    let mut menu = Builder::new(thai).item_if(false, title, title, json!({"c": ""}));
    for (name, url) in videos {
        menu = menu.item(name, name, "", json!({"c": "mediaGet", "id": tab, "url": url}));
    }
    menu.build()
}

pub fn capture(thai: bool) -> Menu {
    let act = |full: bool, kind: &str| json!({"c": "capture", "full": full, "as": kind});
    Builder::new(thai)
        .item("บันทึกทั้งหน้าเป็นรูปภาพ", "Save the whole page as an image", "", act(true, "png"))
        .item("บันทึกทั้งหน้าเป็น PDF", "Save the whole page as a PDF", "", act(true, "pdf"))
        .line()
        .item("บันทึกเฉพาะส่วนที่เห็นเป็นรูปภาพ", "Save the visible part as an image", "", act(false, "png"))
        .item("บันทึกเฉพาะส่วนที่เห็นเป็น PDF", "Save the visible part as a PDF", "", act(false, "pdf"))
        .build()
}

pub struct EditFacts {
    pub selected: bool,
    pub empty: bool,
    pub address: bool,
    pub pasteable: bool,
}

/// The right-click menu of the interface's text fields.
pub fn edit(thai: bool, field: &EditFacts) -> Menu {
    let act = |name: &str| json!({"c": "edit", "do": name});
    let menu = Builder::new(thai)
        .item("เลิกทำ", "Undo", "", act("undo"))
        .line()
        .item_if(field.selected, "ตัด", "Cut", act("cut"))
        .item_if(field.selected, "คัดลอก", "Copy", act("copy"))
        .item_if(field.pasteable, "วาง", "Paste", act("paste"));
    let menu = if field.address { menu.item_if(field.pasteable, "วางแล้วไป", "Paste and go", act("pasteGo")) } else { menu };
    menu.item_if(field.selected, "ลบ", "Delete", act("delete"))
        .line()
        .item_if(!field.empty, "เลือกทั้งหมด", "Select all", act("selectAll"))
        .build()
}

pub fn platform_can_mute() -> bool {
    !cfg!(target_os = "macos")
}

/// macOS routes every shortcut, including copy and paste, through the menu bar.
#[cfg(target_os = "macos")]
pub fn menu_bar(thai: bool) -> muda::Result<Menu> {
    use muda::Submenu;
    use {make_item as item, PredefinedMenuItem as P};
    let t = |th: &'static str, en: &'static str| if thai { th } else { en };
    let c = |name: &str| json!({ "c": name });
    let open = |page: &str| json!({"c": "open", "url": format!("ingun:{page}")});
    let app = Submenu::with_items("IngUn Browser", true, &[
        &P::about(None, None),
        &P::separator(),
        &item(t("การตั้งค่า…", "Settings…"), "Cmd+Comma", open("settings")),
        &P::separator(),
        &P::services(None),
        &P::separator(),
        &P::hide(None),
        &P::hide_others(None),
        &P::show_all(None),
        &P::separator(),
        &item(t("ออกจาก IngUn Browser", "Quit IngUn Browser"), "Cmd+Q", c("quit")),
    ])?;
    let file = Submenu::with_items(t("ไฟล์", "File"), true, &[
        &item(t("แท็บใหม่", "New Tab"), "Cmd+T", c("new")),
        &item(t("หน้าต่างใหม่", "New Window"), "Cmd+N", c("window")),
        &item(t("หน้าต่างส่วนตัวใหม่", "New Private Window"), "Cmd+Shift+P", c("private")),
        &item(t("เปิดแท็บที่ปิดไป", "Reopen Closed Tab"), "Cmd+Shift+T", c("reopen")),
        &item(t("เปิดที่อยู่เว็บ", "Open Location"), "Cmd+L", c("focusUrl")),
        &P::separator(),
        &item(t("ปิดแท็บ", "Close Tab"), "Cmd+W", c("close")),
        &item(t("ปิดหน้าต่าง", "Close Window"), "Cmd+Shift+W", c("closeWindow")),
        &P::separator(),
        &item(t("Capture หน้าเว็บ…", "Capture Page…"), "Cmd+Shift+S", c("captureMenu")),
        &item(t("พิมพ์…", "Print…"), "Cmd+P", c("print")),
    ])?;
    let edit = Submenu::with_items(t("แก้ไข", "Edit"), true, &[
        &P::undo(None),
        &P::redo(None),
        &P::separator(),
        &P::cut(None),
        &P::copy(None),
        &P::paste(None),
        &P::select_all(None),
        &P::separator(),
        &item(t("ค้นหาในหน้านี้", "Find in Page"), "Cmd+F", c("find")),
        &item(t("ค้นหาถัดไป", "Find Next"), "Cmd+G", c("findNext")),
        &item(t("ค้นหาก่อนหน้า", "Find Previous"), "Cmd+Shift+G", c("findPrev")),
    ])?;
    let view = Submenu::with_items(t("มุมมอง", "View"), true, &[
        &item(t("โหลดใหม่", "Reload"), "Cmd+R", c("reload")),
        &item(t("โหลดใหม่ทั้งหมด", "Hard Reload"), "Cmd+Shift+R", c("hardReload")),
        &P::separator(),
        &item(t("ขยาย", "Zoom In"), "Cmd+Equal", c("zoomIn")),
        &item(t("ย่อ", "Zoom Out"), "Cmd+Minus", c("zoomOut")),
        &item(t("ขนาดปกติ", "Actual Size"), "Cmd+0", c("zoomReset")),
        &P::separator(),
        &item(t("แถบบุ๊กมาร์ก", "Bookmarks Bar"), "Cmd+Shift+B", c("bookmarkBar")),
        &item(t("เต็มจอ", "Full Screen"), "Ctrl+Cmd+F", c("fullscreen")),
        &item(t("เครื่องมือนักพัฒนา", "Developer Tools"), "Alt+Cmd+I", c("devtools")),
    ])?;
    let history = Submenu::with_items(t("ประวัติ", "History"), true, &[
        &item(t("ย้อนกลับ", "Back"), "Cmd+BracketLeft", c("back")),
        &item(t("ไปข้างหน้า", "Forward"), "Cmd+BracketRight", c("fwd")),
        &item(t("หน้าแรก", "Home"), "Cmd+Shift+H", c("home")),
        &P::separator(),
        &item(t("ประวัติทั้งหมด", "Show All History"), "Cmd+Y", open("history")),
        &item(t("ดาวน์โหลด", "Downloads"), "Cmd+J", open("downloads")),
    ])?;
    let bookmarks = Submenu::with_items(t("บุ๊กมาร์ก", "Bookmarks"), true, &[
        &item(t("บันทึกหน้านี้", "Bookmark This Page"), "Cmd+D", c("bookmark")),
        &item(t("จัดการบุ๊กมาร์ก", "Manage Bookmarks"), "Cmd+Shift+O", open("bookmarks")),
    ])?;
    let window = Submenu::with_items(t("หน้าต่าง", "Window"), true, &[
        &P::minimize(None),
        &P::separator(),
        &item(t("แท็บถัดไป", "Next Tab"), "Ctrl+Tab", c("next")),
        &item(t("แท็บก่อนหน้า", "Previous Tab"), "Ctrl+Shift+Tab", c("prev")),
    ])?;
    for n in 1..=9u8 {
        window.append(&item(&format!("{} {n}", t("แท็บ", "Tab")), &format!("Cmd+{n}"), json!({"c": "nth", "n": n})))?;
    }
    Menu::with_items(&[&app, &file, &edit, &view, &history, &bookmarks, &window])
}
