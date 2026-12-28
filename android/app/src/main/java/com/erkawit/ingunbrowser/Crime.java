package com.erkawit.ingunbrowser;

import android.content.Context;
import android.content.res.AssetFileDescriptor;
import java.io.FileInputStream;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.regex.Pattern;

/**
 * Sites known for scams, fraud and phishing. The list is made by shared/crime.py. It is searched where it lies in the
 * app's file, so it takes next to no memory. With IngUn Antivirus, sites are also scanned for signs that no list is needed
 * for: the address before it is opened, and the page once it is there. All of that happens on this phone.
 * Gambling sites are known by parts of their names and by what their pages say, unless the user turned that off.
 * WebView asks from background threads, so nothing here moves a position.
 */
final class Crime {
    /** What is wrong with a gambling site. The other reasons are in Lookalike. */
    static final String GAMBLING = "gambling";
    /** Bytes of the hash that the list keeps. */
    private static final int SIZE = 5;
    private final ByteBuffer list;
    /** The list of IngUn Antivirus, or null without it. */
    private volatile ByteBuffer more;
    /** What IngUn Antivirus scans sites for, or null without it. */
    private volatile Lookalike rules;
    /** Finds the names of gambling sites, or null when the user wants no question before them. */
    private volatile Pattern gambling;
    /** Sites the user chose to open anyway, until the app ends. */
    private final Set<String> allowed = ConcurrentHashMap.newKeySet();

    Crime(ByteBuffer list) {
        this.list = list;
    }

    static Crime open(Context context) {
        try (AssetFileDescriptor file = context.getAssets().openFd("crime.bin"); FileInputStream in = file.createInputStream()) {
            return new Crime(in.getChannel().map(FileChannel.MapMode.READ_ONLY, file.getStartOffset(), file.getLength()));
        } catch (IOException e) {
            throw new AssertionError(e);
        }
    }

    /** Whether the browser has to stop before this site. */
    boolean stops(String host) {
        return isKnown(host) || why(host) != null;
    }

    /** What is wrong with the name of a site that is on no list, or null. */
    Lookalike.Reason why(String host) {
        if (host.isEmpty() || allowed.contains(host)) return null;
        Lookalike scan = rules;
        Lookalike.Reason odd = scan == null ? null : scan.name(host);
        Pattern bets = gambling;
        return odd == null && bets != null && bets.matcher(host).find() ? new Lookalike.Reason(GAMBLING, "") : odd;
    }

    /** What is wrong with an open page, by what page.js says about it, or null. */
    Lookalike.Reason why(String url, org.json.JSONObject page) {
        String host = Address.host(url);
        if (!Address.isWeb(url) || allowed.contains(host)) return null;
        Lookalike scan = rules;
        Lookalike.Reason odd = scan == null ? null : scan.page(host, url.startsWith("https:"), page);
        return odd == null && gambling != null && page.optBoolean("gambling") ? new Lookalike.Reason(GAMBLING, "") : odd;
    }

    /** Whether pages have to be looked at. */
    boolean scans() {
        return rules != null || gambling != null;
    }

    /** With strict protection there is no way past the lists. */
    boolean isFinal(String host) {
        Lookalike scan = rules;
        return scan != null && scan.strict && isKnown(host);
    }

    /** Whether the site is on a list, which is quick enough to ask for each part of a page. */
    boolean isKnown(String host) {
        if (host.isEmpty() || allowed.contains(host)) return false;
        for (String rest = host; rest.indexOf('.') > 0; rest = rest.substring(rest.indexOf('.') + 1)) {
            if (isListed(rest)) return true;
        }
        return false;
    }

    void also(ByteBuffer list) {
        more = list;
    }

    void scanFor(Lookalike rules) {
        this.rules = rules;
    }

    /** Asks before gambling sites, by the words of gambling.txt, or no longer with null. */
    void avoid(String words) {
        if (words == null) {
            gambling = null;
            return;
        }
        // The signs are explained in gambling.txt.
        String parts = words.replace("$", "(?:\\z|[-._\\d])").replace("^", "(?:\\A|[-._\\d])").replace("#", "\\d");
        gambling = Pattern.compile(parts.replace(' ', '|'));
    }

    void allow(String host) {
        if (!isFinal(host)) allowed.add(host);
    }

    private boolean isListed(String host) {
        long hash = 0xcbf29ce484222325L;
        for (byte b : host.getBytes(StandardCharsets.UTF_8)) hash = (hash ^ (b & 0xff)) * 0x100000001b3L;
        long mark = hash >>> (64 - 8 * SIZE);
        ByteBuffer other = more;
        return has(list, mark) || other != null && has(other, mark);
    }

    private static boolean has(ByteBuffer list, long mark) {
        int low = 0;
        int high = list.capacity() / SIZE - 1;
        while (low <= high) {
            int middle = (low + high) >>> 1;
            long found = (list.getInt(middle * SIZE) & 0xffffffffL) << 8 | (list.get(middle * SIZE + 4) & 0xff);
            if (found == mark) return true;
            if (found < mark) low = middle + 1;
            else high = middle - 1;
        }
        return false;
    }
}
