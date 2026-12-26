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

/**
 * Sites known for scams, fraud and phishing. The list is made by shared/crime.py. It is searched where it lies in the
 * app's file, so it takes next to no memory. WebView asks from background threads, so nothing here moves a position.
 */
final class Crime {
    /** Bytes of the hash that the list keeps. */
    private static final int SIZE = 5;
    private final ByteBuffer list;
    /** The list of IngUn Antivirus, or null without it. */
    private volatile ByteBuffer more;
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

    boolean stops(String host) {
        if (host.isEmpty() || allowed.contains(host)) return false;
        for (String rest = host; rest.indexOf('.') > 0; rest = rest.substring(rest.indexOf('.') + 1)) {
            if (isListed(rest)) return true;
        }
        return false;
    }

    void also(ByteBuffer list) {
        more = list;
    }

    void allow(String host) {
        allowed.add(host);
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
