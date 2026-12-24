package com.erkawit.ingunbrowser;

import java.io.UnsupportedEncodingException;
import java.net.URLEncoder;
import java.util.Locale;
import java.util.regex.Pattern;

/** Turns what the user typed into a URL. Follows the same rules as the desktop app. */
final class Address {
    static final String[][] ENGINES = {
        {"google", "Google", "https://www.google.com/search?q="},
        {"duckduckgo", "DuckDuckGo", "https://duckduckgo.com/?q="},
        {"bing", "Bing", "https://www.bing.com/search?q="},
        {"brave", "Brave Search", "https://search.brave.com/search?q="},
        {"startpage", "Startpage", "https://www.startpage.com/sp/search?query="},
    };

    private static final Pattern IPV4 = Pattern.compile("(\\d{1,3})(\\.\\d{1,3}){3}");
    private static final Pattern LOCAL = Pattern.compile("(?i)localhost|.*\\.localhost|127\\..*|10\\..*|192\\.168\\..*|172\\.(1[6-9]|2\\d|3[01])\\..*");

    private Address() {}

    static String search(String query, String engine) {
        String base = ENGINES[0][2];
        for (String[] e : ENGINES) if (e[0].equals(engine)) base = e[2];
        try {
            return base + URLEncoder.encode(query, "UTF-8");
        } catch (UnsupportedEncodingException e) {
            throw new AssertionError(e);
        }
    }

    static String resolve(String input, String engine) {
        String text = input.trim();
        if (text.isEmpty()) return "";
        String lower = text.toLowerCase(Locale.ROOT);
        if (lower.startsWith("http://") || lower.startsWith("https://")) return text;
        String url = asHost(text);
        return url != null ? url : search(text, engine);
    }

    private static String asHost(String text) {
        if (text.matches("(?s).*\\s.*") || text.contains("@") || text.matches("[?/.].*")) return null;
        String authority = text.split("[/?#]", 2)[0];
        int colon = authority.lastIndexOf(':');
        String name = colon < 0 ? authority : authority.substring(0, colon);
        if (colon >= 0) {
            String port = authority.substring(colon + 1);
            if (!port.matches("\\d{1,5}") || Integer.parseInt(port) > 65535) return null;
        }
        boolean ip = IPV4.matcher(name).matches();
        boolean local = LOCAL.matcher(name).matches() && (ip || !name.matches("[\\d.]+"));
        int dot = name.lastIndexOf('.');
        String tld = dot < 0 ? "" : name.substring(dot + 1);
        boolean named = tld.startsWith("xn--") || (tld.length() >= 2 && tld.matches("[\\p{L}\\p{M}]+"));
        if (!local && !ip && !named) return null;
        return (local ? "http://" : "https://") + text;
    }

    /** The host without "www.", or an empty string. */
    static String host(String url) {
        if (url == null) return "";
        int start = url.indexOf("://");
        if (start < 0) return "";
        String rest = url.substring(start + 3).split("[/?#]", 2)[0];
        rest = rest.substring(rest.lastIndexOf('@') + 1);
        if (!rest.startsWith("[")) rest = rest.split(":", 2)[0];
        rest = rest.toLowerCase(Locale.ROOT);
        return rest.startsWith("www.") ? rest.substring(4) : rest;
    }

    static boolean isWeb(String url) {
        return url != null && (url.startsWith("http://") || url.startsWith("https://"));
    }
}
