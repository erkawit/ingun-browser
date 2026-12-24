//! Keyboard shortcuts, following Firefox. macOS gets the same commands through its menu bar.

use serde_json::{Value, json};

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

/// `key` is a lower-case letter, digit or name such as "tab" or "f5".
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub fn lookup(mods: Mods, key: &str) -> Option<Value> {
    let Mods { ctrl, shift, alt } = mods;
    let name = match (ctrl, shift, alt, key) {
        (true, false, false, "t") => "new",
        (true, false, false, "n") => "window",
        (true, true, false, "p") => "private",
        (true, false, false, "w" | "f4") => "close",
        (true, true, false, "w") => "closeWindow",
        (true, true, false, "t") => "reopen",
        (true, true, false, "q") => "quit",
        (true, false, false, "tab" | "pagedown") => "next",
        (true, true, false, "tab") | (true, false, false, "pageup") => "prev",
        (true, false, false, "l" | "k") | (false, false, true, "d") | (false, false, false, "f6") => "focusUrl",
        (true, false, false, "f") => "find",
        (true, false, false, "g") | (false, false, false, "f3") => "findNext",
        (true, true, false, "g") | (false, true, false, "f3") => "findPrev",
        (true, false, false, "r") | (false, false, false, "f5") => "reload",
        (true, true, false, "r") | (true, false, false, "f5") => "hardReload",
        (false, false, true, "left") => "back",
        (false, false, true, "right") => "fwd",
        (false, false, true, "home") => "home",
        (true, false, false, "d") => "bookmark",
        (true, true, false, "b") => "bookmarkBar",
        (true, true, false, "o") => return Some(json!({"c": "open", "url": "ingun:bookmarks"})),
        (true, false, false, "h") => return Some(json!({"c": "open", "url": "ingun:history"})),
        (true, false, false, "j") => return Some(json!({"c": "open", "url": "ingun:downloads"})),
        (true, true, false, "delete") => return Some(json!({"c": "open", "url": "ingun:settings"})),
        (true, _, false, "plus") => "zoomIn",
        (true, false, false, "minus") => "zoomOut",
        (true, false, false, "0") => "zoomReset",
        (true, false, false, "p") => "print",
        (true, true, false, "s") => "captureMenu",
        (true, false, false, "u") => "source",
        (false, false, false, "f11") => "fullscreen",
        (false, false, false, "f12") | (true, true, false, "i") => "devtools",
        (true, false, false, digit) if digit.len() == 1 && ("1"..="9").contains(&digit) => {
            return Some(json!({"c": "nth", "n": digit.parse::<u8>().ok()?}));
        }
        _ => return None,
    };
    Some(json!({ "c": name }))
}

/// Whether a page may use this shortcut for itself, as in Firefox. GitHub and Vercel open their
/// command menus with Ctrl+K, and editors have their own Ctrl+F. The rest always reach the app.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub fn page_first(command: &Value, key: &str) -> bool {
    match command["c"].as_str().unwrap_or_default() {
        "find" | "findNext" | "findPrev" | "bookmark" | "bookmarkBar" | "print" | "source" | "open" => true,
        "focusUrl" => key == "k",
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firefox_shortcuts() {
        let ctrl = Mods { ctrl: true, ..Mods::default() };
        assert_eq!(lookup(ctrl, "t").unwrap()["c"], "new");
        assert_eq!(lookup(Mods { shift: true, ..ctrl }, "t").unwrap()["c"], "reopen");
        assert_eq!(lookup(ctrl, "3").unwrap()["n"], 3);
        assert_eq!(lookup(Mods::default(), "f5").unwrap()["c"], "reload");
        // AltGr types characters on many layouts, so it must not trigger shortcuts.
        assert!(lookup(Mods { alt: true, ..ctrl }, "t").is_none());
        assert!(lookup(ctrl, "c").is_none());
        assert!(lookup(Mods::default(), "t").is_none());
        assert!(page_first(&lookup(ctrl, "k").unwrap(), "k"));
        assert!(!page_first(&lookup(ctrl, "l").unwrap(), "l"));
        assert!(!page_first(&lookup(ctrl, "w").unwrap(), "w"));
    }
}
