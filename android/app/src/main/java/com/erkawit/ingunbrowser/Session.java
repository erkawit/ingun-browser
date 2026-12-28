package com.erkawit.ingunbrowser;

import android.content.Context;
import android.util.Log;
import android.webkit.CookieManager;
import androidx.webkit.Profile;
import androidx.webkit.ProfileStore;
import androidx.webkit.WebViewFeature;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** The open tabs. Lives as long as the process, so it survives a change of theme or language. */
final class Session {
    static final String PRIVATE_PROFILE = "private";
    private static Session instance;

    final Store store;
    final Blocker blocker;
    final Crime crime;
    final Account account;
    /** Scripts shared with the desktop app. */
    final String loginScript;
    final String fillScript;
    final String pageScript;
    final String mediaScript;
    private final String gamblingScript;
    private final String gamblingWords;
    final List<Tab> tabs = new ArrayList<>();
    Tab active;
    /** None for the window of a web app, whose tabs are not saved. */
    private final File file;

    static Session get(Context context) {
        if (instance == null) instance = new Session(context.getApplicationContext());
        return instance;
    }

    private Session(Context context) {
        store = new Store(context);
        blocker = new Blocker(context);
        crime = Crime.open(context);
        Antivirus.refresh(context, crime, true);
        account = new Account(context, store);
        loginScript = read(context, "login.js");
        fillScript = read(context, "fill.js");
        pageScript = read(context, "page.js");
        mediaScript = read(context, "media.js").trim();
        gamblingScript = read(context, "gambling.js");
        gamblingWords = read(context, "gambling.txt").replaceAll("(?m)^//.*$", "").trim().replaceAll("\\s+", " ");
        // PDF files that were left when the app ended. Newer ones may still be open.
        File[] old = PdfActivity.folder(context).listFiles((folder, name) -> new File(folder, name).lastModified() < System.currentTimeMillis() - 86_400_000);
        for (File pdf : old == null ? new File[0] : old) pdf.delete();
        file = new File(context.getFilesDir(), "tabs.json");
        applySettings();
        if (hasPrivate()) {
            // Left over when the process ended while private tabs were open.
            try {
                ProfileStore.getInstance().deleteProfile(PRIVATE_PROFILE);
            } catch (IllegalStateException e) {
                Log.w("IngUn", "private data is still in use", e);
                wipePrivate();
            }
        }
        restore();
        new Thread(() -> Arrivals.settle(context)).start();
    }

    private Session(Session browser) {
        store = browser.store;
        blocker = browser.blocker;
        crime = browser.crime;
        account = browser.account;
        loginScript = browser.loginScript;
        fillScript = browser.fillScript;
        pageScript = browser.pageScript;
        mediaScript = browser.mediaScript;
        gamblingScript = browser.gamblingScript;
        gamblingWords = browser.gamblingWords;
        file = null;
    }

    /** Tabs of their own for another window, with everything else shared. */
    Session window() {
        return new Session(this);
    }

    private static String read(Context context, String asset) {
        try (InputStream in = context.getAssets().open(asset)) {
            ByteArrayOutputStream text = new ByteArrayOutputStream();
            PdfActivity.copy(in, text);
            return text.toString("UTF-8");
        } catch (IOException e) {
            throw new AssertionError(e);
        }
    }

    void applySettings() {
        blocker.enabled = store.on("block", true);
        blocker.allowed = store.allowedSites();
        crime.avoid(store.on("gambling", true) ? gamblingWords : null);
    }

    /** Hides gambling advertisements in every page of a view. The property turns that on and off for a page. */
    String gamblingScript() {
        String settings = "{on:" + blocker.enabled + ",off:" + new JSONArray(blocker.allowed) + "}";
        return "if(window===top){const s=" + settings + ",h=location.hostname;Object.defineProperty(window,'__ingunAds',{value:(" + gamblingScript + ")('"
            + gamblingWords + "',s.on&&!s.off.some(d=>h===d||h.endsWith('.'+d)))})}";
    }

    static boolean hasPrivate() {
        return WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE);
    }

    boolean anyPrivate() {
        for (Tab tab : tabs) if (tab.isPrivate) return true;
        return false;
    }

    void wipePrivate() {
        if (!hasPrivate()) return;
        Profile profile = ProfileStore.getInstance().getProfile(PRIVATE_PROFILE);
        if (profile == null) return;
        CookieManager cookies = profile.getCookieManager();
        cookies.removeAllCookies(null);
        cookies.flush();
        profile.getWebStorage().deleteAllData();
        profile.getGeolocationPermissions().clearAll();
    }

    /** Saves the addresses of normal tabs. Private tabs are never written. */
    void save() {
        if (file == null) return;
        JSONArray list = new JSONArray();
        int index = 0;
        try {
            for (Tab tab : tabs) {
                if (tab.isPrivate) continue;
                if (tab == active) index = list.length();
                list.put(new JSONObject().put("url", tab.url).put("title", tab.title).put("desktop", tab.desktop));
            }
            byte[] data = new JSONObject().put("active", index).put("tabs", list).toString().getBytes(StandardCharsets.UTF_8);
            File temp = new File(file.getPath() + ".tmp");
            try (FileOutputStream out = new FileOutputStream(temp)) {
                out.write(data);
            }
            if (!temp.renameTo(file)) throw new IOException("rename failed");
        } catch (IOException | JSONException e) {
            Log.e("IngUn", "could not save tabs", e);
        }
    }

    private void restore() {
        if (!file.exists()) return;
        try {
            JSONObject saved = new JSONObject(new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8));
            JSONArray list = saved.getJSONArray("tabs");
            for (int i = 0; i < list.length(); i++) {
                JSONObject item = list.getJSONObject(i);
                Tab tab = new Tab(item.getString("url"), false);
                tab.title = item.optString("title");
                tab.desktop = item.optBoolean("desktop");
                tabs.add(tab);
                if (i == saved.optInt("active")) active = tab;
            }
        } catch (IOException | JSONException e) {
            Log.e("IngUn", "could not read tabs", e);
        }
    }
}
