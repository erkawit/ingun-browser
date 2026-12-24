package com.erkawit.ingunbrowser;

import android.content.Context;
import android.util.Log;
import android.webkit.WebResourceResponse;
import java.io.BufferedReader;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStreamReader;
import java.util.Collections;
import java.util.HashSet;
import java.util.Set;

/** The ad and tracker list. WebView asks from background threads, so the fields are safe to share. */
final class Blocker {
    private final Set<String> domains = new HashSet<>();
    volatile boolean enabled = true;
    /** Sites where blocking is off. Replaced as a whole, never changed in place. */
    volatile Set<String> allowed = Collections.emptySet();

    Blocker(Context context) {
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(context.getAssets().open("blocklist.txt")))) {
            for (String line; (line = reader.readLine()) != null; ) add(line);
        } catch (IOException e) {
            Log.e("IngUn", "ad blocking unavailable", e);
        }
    }

    Blocker(Iterable<String> lines) {
        for (String line : lines) add(line);
    }

    void add(String line) {
        line = line.trim();
        if (!line.isEmpty() && !line.startsWith("#")) domains.add(line);
    }

    /** Whether advertisements are blocked on a site. */
    boolean isOn(String pageHost) {
        return enabled && match(allowed, pageHost) == null;
    }

    boolean blocks(String requestHost, String pageHost) {
        if (!isOn(pageHost)) return false;
        String domain = match(domains, requestHost);
        return domain != null && !within(pageHost, domain);
    }

    private static boolean within(String host, String domain) {
        return host.equals(domain) || host.endsWith("." + domain);
    }

    /** Looks for the host and each of its parents, so the cost does not grow with the list. */
    private static String match(Set<String> set, String host) {
        while (true) {
            if (set.contains(host)) return host;
            int dot = host.indexOf('.');
            if (dot < 0) return null;
            host = host.substring(dot + 1);
        }
    }

    static WebResourceResponse empty() {
        return new WebResourceResponse("text/plain", "utf-8", 403, "Blocked", Collections.emptyMap(), new ByteArrayInputStream(new byte[0]));
    }
}
