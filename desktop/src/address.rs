//! Turns what the user typed in the address bar into a URL.

use url::Url;

pub const ENGINES: &[(&str, &str, &str)] = &[
    ("google", "Google", "https://www.google.com/search?q="),
    ("duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q="),
    ("bing", "Bing", "https://www.bing.com/search?q="),
    ("brave", "Brave Search", "https://search.brave.com/search?q="),
    ("startpage", "Startpage", "https://www.startpage.com/sp/search?query="),
];

pub fn is_internal(url: &str) -> bool {
    url.starts_with("ingun:")
}

/// Pages the browser may record in history and suggest later.
pub fn is_web(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

pub fn host(url: &str) -> Option<String> {
    Url::parse(url).ok()?.host_str().map(|h| h.trim_start_matches("www.").to_owned())
}

pub fn search(query: &str, engine: &str) -> String {
    let base = ENGINES.iter().find(|e| e.0 == engine).unwrap_or(&ENGINES[0]).2;
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    format!("{base}{encoded}")
}

pub fn resolve(input: &str, engine: &str) -> String {
    let text = input.trim();
    if text.is_empty() {
        return "ingun:home".into();
    }
    if is_internal(text) {
        return text.to_owned();
    }
    let lower = text.to_ascii_lowercase();
    if ["http://", "https://", "file://", "view-source:", "about:blank"].iter().any(|s| lower.starts_with(s)) {
        // A URL that does not parse is more useful as a search.
        return Url::parse(text).map(String::from).unwrap_or_else(|_| search(text, engine));
    }
    if !text.contains(char::is_whitespace)
        && let Some(url) = as_host(text)
    {
        return url;
    }
    search(text, engine)
}

/// `example.com/path`, `localhost:3000` and `192.168.1.1` are addresses; `1.5` and `node.` are not.
fn as_host(text: &str) -> Option<String> {
    if text.contains('@') || text.starts_with(['?', '/', '.']) {
        return None;
    }
    let authority = text.split(['/', '?', '#']).next()?;
    let (name, port) = match authority.rsplit_once(':') {
        Some((name, port)) => (name, Some(port)),
        None => (authority, None),
    };
    if port.is_some_and(|p| p.parse::<u16>().is_err()) {
        return None;
    }
    let ipv4 = name.parse::<std::net::Ipv4Addr>().ok();
    let local = name.eq_ignore_ascii_case("localhost")
        || name.to_ascii_lowercase().ends_with(".localhost")
        || ipv4.is_some_and(|ip| ip.is_private() || ip.is_loopback());
    let tld = name.rsplit_once('.').map(|(_, tld)| tld);
    let public = ipv4.is_some() || tld.is_some_and(|t| t.chars().count() >= 2 && t.chars().all(|c| c.is_alphabetic() || !c.is_ascii()))
        || tld.is_some_and(|t| t.starts_with("xn--"));
    if !local && !public {
        return None;
    }
    let scheme = if local { "http" } else { "https" };
    Url::parse(&format!("{scheme}://{text}")).ok().map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        for (input, want) in [
            ("example.com", "https://example.com/"),
            ("  example.com/a?b=1 ", "https://example.com/a?b=1"),
            ("localhost:3000/x", "http://localhost:3000/x"),
            ("192.168.1.1", "http://192.168.1.1/"),
            ("8.8.8.8", "https://8.8.8.8/"),
            ("http://example.com", "http://example.com/"),
            ("ingun:settings", "ingun:settings"),
            ("", "ingun:home"),
        ] {
            assert_eq!(resolve(input, "google"), want, "{input}");
        }
        assert!(resolve("ไทย.ไทย", "google").starts_with("https://xn--"));
    }

    #[test]
    fn searches() {
        for input in ["แมว น่ารัก", "1.5", "what is rust.", "a:b", "me@example.com", "javascript:alert(1)", "example.com:99999"] {
            assert!(resolve(input, "google").starts_with("https://www.google.com/search?q="), "{input}");
        }
        assert_eq!(resolve("a b&c", "duckduckgo"), "https://duckduckgo.com/?q=a+b%26c");
    }
}
