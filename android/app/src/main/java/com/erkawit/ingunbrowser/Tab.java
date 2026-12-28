package com.erkawit.ingunbrowser;

import android.os.Bundle;
import android.os.SystemClock;
import android.webkit.WebView;
import java.util.LinkedHashMap;
import java.util.Map;

/** One tab. It has a web view only while it is awake. */
final class Tab {
    final boolean isPrivate;
    /** Empty for the start page. Read by WebView's network threads. */
    volatile String url;
    String title = "";
    WebView view;
    /** The view's history and scroll position while the tab sleeps. */
    Bundle state;
    /** The page that was open when the start page was asked for. Its state is kept above. */
    String left;
    boolean desktop;
    long used = SystemClock.elapsedRealtime();
    /** The tab that opened this one, to return to when it closes. */
    Tab opener;
    /** The address of a site known for crime that was stopped. A warning covers the page. */
    String crime;
    /** What is wrong with that page, when it was open already. */
    Lookalike.Reason scanned;
    /** The page has a password field. */
    boolean hasLogin;
    /** Videos and music that the page plays, with the address of the page or frame that has each. */
    final Map<String, String> media = new LinkedHashMap<>();
    /** The page plays protected videos, which cannot be saved. */
    boolean isProtected;
    /** The address that a form was last sent to. Written by WebView's network threads. */
    volatile String posted;
    /** The view reports logins. */
    boolean watched;
    /** The name typed in the first step of a two-step login. */
    String loginUser = "";

    Tab(String url, boolean isPrivate) {
        this.url = url;
        this.isPrivate = isPrivate;
    }

    void foundMedia(String url, String page) {
        if (media.size() >= 30 || !Address.isWeb(url) || url.length() > 8000) return;
        // A playlist often leads to others in folders below it, for each quality. The first one has them all.
        for (String known : media.keySet()) if (isBelow(known, url)) return;
        media.putIfAbsent(url, page);
    }

    static boolean isBelow(String playlist, String url) {
        String path = playlist.split("[?#]", 2)[0];
        if (!path.matches("(?i).*\\.(m3u8|mpd)")) return false;
        String folder = path.substring(0, path.lastIndexOf('/') + 1);
        return url.startsWith(folder) && url.split("[?#]", 2)[0].indexOf('/', folder.length()) >= 0;
    }

    void forgetMedia() {
        media.clear();
        isProtected = false;
    }

    void sleep() {
        if (view == null) return;
        Bundle saved = new Bundle();
        if (view.saveState(saved) != null) state = saved;
        destroy();
    }

    void destroy() {
        if (view == null) return;
        if (view.getParent() instanceof android.view.ViewGroup parent) parent.removeView(view);
        view.stopLoading();
        view.destroy();
        view = null;
        watched = false;
        hasLogin = false;
        forgetMedia();
        crime = null;
        scanned = null;
    }
}
