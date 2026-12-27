package com.erkawit.ingunbrowser;

import android.os.Bundle;
import android.os.SystemClock;
import android.webkit.WebView;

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
    /** The view reports logins. */
    boolean watched;
    /** The name typed in the first step of a two-step login. */
    String loginUser = "";

    Tab(String url, boolean isPrivate) {
        this.url = url;
        this.isPrivate = isPrivate;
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
        crime = null;
        scanned = null;
    }
}
