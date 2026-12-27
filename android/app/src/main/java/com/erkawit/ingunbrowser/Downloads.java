package com.erkawit.ingunbrowser;

import android.app.DownloadManager;
import android.content.ContentValues;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.provider.DocumentsContract;
import android.provider.MediaStore;
import android.util.Base64;
import android.util.Log;
import android.webkit.CookieManager;
import android.webkit.URLUtil;
import android.webkit.WebView;
import android.widget.Toast;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLDecoder;
import java.nio.charset.StandardCharsets;
import org.json.JSONException;
import org.json.JSONTokener;

/** Hands web downloads to the system's download manager, and saves the ones pages make themselves. */
final class Downloads {
    private static final int CHUNK = 512 * 1024;

    private Downloads() {}

    /** Asks for the place first when the user wants that. */
    static void start(BrowserActivity browser, WebView view, CookieManager cookies, String url, String agent, String disposition, String type) {
        String name = URLUtil.guessFileName(url, disposition, type);
        // The tab may be gone when the user has answered.
        String page = view.getUrl();
        SharedPreferences settings = browser.session.store.settings;
        if (!settings.getBoolean("ask_where", false)) {
            browser.withStorage(() -> start(browser, view, cookies, url, agent, name, type, page, null));
            return;
        }
        // Every other type can make the system add an ending to the name.
        Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/octet-stream").putExtra(Intent.EXTRA_TITLE, name);
        String last = settings.getString("last_place", "");
        if (!last.isEmpty()) intent.putExtra(DocumentsContract.EXTRA_INITIAL_URI, Uri.parse(last));
        browser.chooseFiles(intent, chosen -> {
            if (chosen == null || chosen.length == 0) return;
            settings.edit().putString("last_place", chosen[0].toString()).apply();
            start(browser, view, cookies, url, agent, name, type, page, chosen[0]);
        });
    }

    /** Starts a failed download again. Nothing else happens if the app may not write to the Download folder. */
    static void retry(BrowserActivity browser, String url, String name, String type, Runnable started) {
        browser.withStorage(() -> {
            start(browser, null, CookieManager.getInstance(), url, browser.agent(false), name, type, null, null);
            started.run();
        });
    }

    /** Without a place, the file goes to the Download folder. */
    private static void start(Context context, WebView view, CookieManager cookies, String url, String agent, String name, String type, String page, Uri place) {
        if (url.startsWith("data:")) {
            saveData(context, url, name, place);
        } else if (url.startsWith("blob:")) {
            saveBlob(context, view, url, name, place);
        } else if (Address.isWeb(url)) {
            try {
                DownloadManager.Request request = new DownloadManager.Request(Uri.parse(url))
                    .setTitle(name)
                    .setMimeType(type)
                    .setNotificationVisibility(place == null ? DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED : DownloadManager.Request.VISIBILITY_VISIBLE)
                    .addRequestHeader("User-Agent", agent);
                String cookie = cookies.getCookie(url);
                if (cookie != null) request.addRequestHeader("Cookie", cookie);
                if (Address.isWeb(page)) request.addRequestHeader("Referer", page);
                if (place == null) request.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, name);
                // The download manager cannot write to a place that the user chose, so Arrivals moves the file there.
                else request.setDestinationInExternalFilesDir(context, null, "arriving-" + System.nanoTime());
                long id = context.getSystemService(DownloadManager.class).enqueue(request);
                if (place != null) Arrivals.expect(context, id, place, name);
                toast(context, context.getString(R.string.downloading, name));
            } catch (RuntimeException e) {
                Log.w("IngUn", "download refused", e);
                toast(context, context.getString(R.string.download_failed));
            }
        }
    }

    /** Fetches a PDF to show it. Falls back to a normal download if the answer is something else. */
    static void openPdf(BrowserActivity browser, WebView view, CookieManager cookies, String url, String agent, boolean isPrivate, Runnable otherwise) {
        String page = view.getUrl();
        String name = URLUtil.guessFileName(url, null, "application/pdf");
        browser.toast(R.string.pdf_opening);
        new Thread(() -> {
            File file = null;
            boolean fine = false;
            try {
                file = PdfActivity.newFile(browser);
                fine = fetch(url, cookies, agent, page, file);
            } catch (IOException | RuntimeException e) {
                Log.w("IngUn", "could not fetch the PDF", e);
            }
            File got = file;
            boolean show = fine;
            browser.runOnUiThread(() -> {
                if (show && !browser.isDestroyed()) {
                    PdfActivity.show(browser, got, name, isPrivate);
                    return;
                }
                if (got != null) got.delete();
                if (!browser.isDestroyed()) otherwise.run();
            });
        }).start();
    }

    private static boolean fetch(String url, CookieManager cookies, String agent, String page, File file) throws IOException {
        // Redirects are followed here, because each site may only get its own cookies.
        for (int hop = 0; hop < 6; hop++) {
            HttpURLConnection connection = (HttpURLConnection) new URL(url).openConnection();
            try {
                connection.setInstanceFollowRedirects(false);
                connection.setConnectTimeout(20_000);
                connection.setReadTimeout(30_000);
                connection.setRequestProperty("User-Agent", agent);
                String cookie = cookies.getCookie(url);
                if (cookie != null) connection.setRequestProperty("Cookie", cookie);
                String origin = Vault.origin(page == null ? "" : page);
                if (origin != null && !(origin.startsWith("https:") && url.startsWith("http:"))) connection.setRequestProperty("Referer", origin + "/");
                int status = connection.getResponseCode();
                if (status / 100 == 3) {
                    String next = connection.getHeaderField("Location");
                    if (next == null) return false;
                    next = new URL(new URL(url), next).toString();
                    if (!Address.isWeb(next) || (url.startsWith("https:") && !next.startsWith("https:"))) return false;
                    url = next;
                    continue;
                }
                if (status != 200) return false;
                try (InputStream in = connection.getInputStream(); OutputStream out = new FileOutputStream(file)) {
                    PdfActivity.copy(in, out);
                }
                return isPdf(file);
            } finally {
                connection.disconnect();
            }
        }
        return false;
    }

    private static boolean isPdf(File file) throws IOException {
        byte[] head = new byte[1024];
        try (InputStream in = new FileInputStream(file)) {
            int length = Math.max(0, in.read(head));
            return new String(head, 0, length, StandardCharsets.ISO_8859_1).contains("%PDF-");
        }
    }

    private static void saveData(Context context, String url, String name, Uri place) {
        try {
            int comma = url.indexOf(',');
            String text = url.substring(comma + 1);
            byte[] data = url.substring(0, comma).endsWith(";base64")
                ? Base64.decode(URLDecoder.decode(text.replace("+", "%2B"), "UTF-8"), Base64.DEFAULT)
                : URLDecoder.decode(text.replace("+", "%2B"), "UTF-8").getBytes(StandardCharsets.UTF_8);
            Target target = output(context, name, place);
            try {
                target.out.write(data);
            } catch (IOException e) {
                target.close(false);
                throw e;
            }
            settle(context, target, name);
        } catch (IOException | RuntimeException e) {
            Log.w("IngUn", "could not save", e);
            toast(context, context.getString(R.string.download_failed));
        }
    }

    /**
     * Only the page can read a blob, so the page encodes it and the app fetches the text in pieces.
     * This needs no interface that a page could call.
     */
    private static void saveBlob(Context context, WebView view, String url, String name, Uri place) {
        String slot = "window['ingun" + System.nanoTime() + "']";
        view.evaluateJavascript(slot + "='';fetch(" + org.json.JSONObject.quote(url) + ").then(r=>r.blob()).then(b=>{const f=new FileReader;"
            + "f.onload=()=>" + slot + "=f.result.split(',')[1]||' ';f.onerror=()=>" + slot + "=null;f.readAsDataURL(b)}).catch(()=>" + slot + "=null)", null);
        poll(context, view, slot, name, place, 0);
    }

    private static void poll(Context context, WebView view, String slot, String name, Uri place, int tries) {
        view.evaluateJavascript(slot + "===null?-1:" + slot + ".length", length -> {
            if ("0".equals(length) && tries < 150) {
                new Handler(Looper.getMainLooper()).postDelayed(() -> poll(context, view, slot, name, place, tries + 1), 200);
            } else if (length != null && length.matches("[1-9]\\d*")) {
                try {
                    copy(context, view, slot, name, output(context, name, place), 0, Integer.parseInt(length));
                } catch (IOException e) {
                    toast(context, context.getString(R.string.download_failed));
                }
            } else {
                toast(context, context.getString(R.string.download_failed));
            }
        });
    }

    private static void copy(Context context, WebView view, String slot, String name, Target target, int from, int length) {
        view.evaluateJavascript(slot + ".substr(" + from + "," + CHUNK + ")", piece -> {
            try {
                target.out.write(Base64.decode((String) new JSONTokener(piece).nextValue(), Base64.DEFAULT));
                if (from + CHUNK < length) {
                    copy(context, view, slot, name, target, from + CHUNK, length);
                } else {
                    view.evaluateJavascript("delete " + slot, null);
                    settle(context, target, name);
                }
            } catch (IOException | JSONException | RuntimeException e) {
                Log.w("IngUn", "could not save", e);
                toast(context, context.getString(R.string.download_failed));
            }
        });
    }

    /** Closes a file that a page made, unless IngUn Antivirus knows it as a threat. */
    private static void settle(Context context, Target target, String name) {
        if (!target.close(true)) {
            toast(context, context.getString(R.string.download_failed));
            return;
        }
        toast(context, context.getString(R.string.saved, name));
        Uri uri = target.uri != null ? target.uri : Uri.fromFile(target.file);
        new Thread(() -> {
            if (!Antivirus.admit(context.getApplicationContext(), uri, name)) target.close(false);
        }).start();
    }

    private static Target output(Context context, String name, Uri place) throws IOException {
        if (place == null) return create(context, name, null);
        OutputStream out = context.getContentResolver().openOutputStream(place, "wt");
        if (out == null) throw new IOException("no output");
        return new Target(context, out, place, null);
    }

    /** A new file in the Download folder. */
    static final class Target {
        final OutputStream out;
        /** Empty before Android 10, where the file has only a path. */
        final Uri uri;
        private final Context context;
        private final File file;

        private Target(Context context, OutputStream out, Uri uri, File file) {
            this.context = context;
            this.out = out;
            this.uri = uri;
            this.file = file;
        }

        /** Without keep, the file is deleted. Returns whether it was saved. */
        boolean close(boolean keep) {
            try {
                out.close();
            } catch (IOException e) {
                keep = false;
            }
            if (!keep && uri != null) discard();
            if (!keep && file != null) file.delete();
            return keep;
        }

        private void discard() {
            try {
                if (DocumentsContract.isDocumentUri(context, uri)) DocumentsContract.deleteDocument(context.getContentResolver(), uri);
                else context.getContentResolver().delete(uri, null, null);
            } catch (IOException | RuntimeException e) {
                Log.w("IngUn", "could not remove the file", e);
            }
        }
    }

    static Target create(Context context, String name, String type) throws IOException {
        name = name.replaceAll("[\\p{Cntrl}/\\\\:*?\"<>|]", "_");
        if (Build.VERSION.SDK_INT >= 29) {
            ContentValues values = new ContentValues();
            values.put(MediaStore.Downloads.DISPLAY_NAME, name);
            if (type != null) values.put(MediaStore.Downloads.MIME_TYPE, type);
            Uri uri = context.getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values);
            OutputStream out = uri == null ? null : context.getContentResolver().openOutputStream(uri);
            if (out == null) throw new IOException("no output");
            return new Target(context, out, uri, null);
        }
        File folder = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS);
        if (!folder.isDirectory() && !folder.mkdirs()) throw new IOException("no folder");
        File target = new File(folder, name);
        for (int i = 1; target.exists(); i++) target = new File(folder, i + "-" + name);
        return new Target(context, new FileOutputStream(target), null, target);
    }

    private static void toast(Context context, String text) {
        Toast.makeText(context, text, Toast.LENGTH_SHORT).show();
    }
}
