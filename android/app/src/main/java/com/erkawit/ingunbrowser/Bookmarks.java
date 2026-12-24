package com.erkawit.ingunbrowser;

import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONObject;

/** Reads the bookmarks page that every browser can export. */
final class Bookmarks {
    private static final Pattern LINK = Pattern.compile("<a\\s[^>]*?href=\"([^\"]+)\"[^>]*>([^<]*)</a>", Pattern.CASE_INSENSITIVE);

    private Bookmarks() {}

    static JSONArray read(String text) {
        JSONArray found = new JSONArray();
        String start = text.substring(0, Math.min(text.length(), 2000)).toLowerCase(java.util.Locale.ROOT);
        if (!start.contains("netscape-bookmark") && !start.contains("<html")) return found;
        Matcher links = LINK.matcher(text);
        while (links.find()) {
            String url = plain(links.group(1));
            if (!Address.isWeb(url)) continue;
            JSONObject item = new JSONObject();
            Vault.set(item, "url", url);
            Vault.set(item, "title", plain(links.group(2)).trim());
            found.put(item);
        }
        return found;
    }

    private static String plain(String html) {
        return html.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&");
    }
}
