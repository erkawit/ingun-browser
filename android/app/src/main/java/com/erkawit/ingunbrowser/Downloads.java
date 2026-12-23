package com.erkawit.ingunbrowser;

import android.app.DownloadManager;
import android.content.ContentValues;
import android.content.Context;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.provider.MediaStore;
import android.util.Base64;
import android.util.Log;
import android.webkit.CookieManager;
import android.webkit.URLUtil;
import android.webkit.WebView;
import android.widget.Toast;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.net.URLDecoder;
import java.nio.charset.StandardCharsets;
import org.json.JSONException;
import org.json.JSONTokener;

/** Hands web downloads to the system's download manager, and saves the ones pages make themselves. */
final class Downloads {
    private static final int CHUNK = 512 * 1024;

    private Downloads() {}

    static void start(Context context, WebView view, CookieManager cookies, String url, String agent, String disposition, String type) {
        String name = URLUtil.guessFileName(url, disposition, type);
        if (url.startsWith("data:")) {
            saveData(context, url, name);
        } else if (url.startsWith("blob:")) {
            saveBlob(context, view, url, name);
        } else if (Address.isWeb(url)) {
            try {
                DownloadManager.Request request = new DownloadManager.Request(Uri.parse(url))
                    .setTitle(name)
                    .setMimeType(type)
                    .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
                    .setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, name)
                    .addRequestHeader("User-Agent", agent);
                String cookie = cookies.getCookie(url);
                if (cookie != null) request.addRequestHeader("Cookie", cookie);
                if (view != null && Address.isWeb(view.getUrl())) request.addRequestHeader("Referer", view.getUrl());
                context.getSystemService(DownloadManager.class).enqueue(request);
                toast(context, context.getString(R.string.downloading, name));
            } catch (RuntimeException e) {
                Log.w("IngUn", "download refused", e);
                toast(context, context.getString(R.string.download_failed));
            }
        }
    }

    private static void saveData(Context context, String url, String name) {
        try {
            int comma = url.indexOf(',');
            String text = url.substring(comma + 1);
            byte[] data = url.substring(0, comma).endsWith(";base64")
                ? Base64.decode(URLDecoder.decode(text.replace("+", "%2B"), "UTF-8"), Base64.DEFAULT)
                : URLDecoder.decode(text.replace("+", "%2B"), "UTF-8").getBytes(StandardCharsets.UTF_8);
            try (OutputStream out = create(context, name)) {
                out.write(data);
            }
            toast(context, context.getString(R.string.saved, name));
        } catch (IOException | RuntimeException e) {
            Log.w("IngUn", "could not save", e);
            toast(context, context.getString(R.string.download_failed));
        }
    }

    /**
     * Only the page can read a blob, so the page encodes it and the app fetches the text in pieces.
     * This needs no interface that a page could call.
     */
    private static void saveBlob(Context context, WebView view, String url, String name) {
        String slot = "window['ingun" + System.nanoTime() + "']";
        view.evaluateJavascript(slot + "='';fetch(" + org.json.JSONObject.quote(url) + ").then(r=>r.blob()).then(b=>{const f=new FileReader;"
            + "f.onload=()=>" + slot + "=f.result.split(',')[1]||' ';f.onerror=()=>" + slot + "=null;f.readAsDataURL(b)}).catch(()=>" + slot + "=null)", null);
        poll(context, view, slot, name, 0);
    }

    private static void poll(Context context, WebView view, String slot, String name, int tries) {
        view.evaluateJavascript(slot + "===null?-1:" + slot + ".length", length -> {
            if ("0".equals(length) && tries < 150) {
                new Handler(Looper.getMainLooper()).postDelayed(() -> poll(context, view, slot, name, tries + 1), 200);
            } else if (length != null && length.matches("[1-9]\\d*")) {
                try {
                    copy(context, view, slot, name, create(context, name), 0, Integer.parseInt(length));
                } catch (IOException e) {
                    toast(context, context.getString(R.string.download_failed));
                }
            } else {
                toast(context, context.getString(R.string.download_failed));
            }
        });
    }

    private static void copy(Context context, WebView view, String slot, String name, OutputStream out, int from, int length) {
        view.evaluateJavascript(slot + ".substr(" + from + "," + CHUNK + ")", piece -> {
            try {
                out.write(Base64.decode((String) new JSONTokener(piece).nextValue(), Base64.DEFAULT));
                if (from + CHUNK < length) {
                    copy(context, view, slot, name, out, from + CHUNK, length);
                } else {
                    out.close();
                    view.evaluateJavascript("delete " + slot, null);
                    toast(context, context.getString(R.string.saved, name));
                }
            } catch (IOException | JSONException | RuntimeException e) {
                Log.w("IngUn", "could not save", e);
                toast(context, context.getString(R.string.download_failed));
            }
        });
    }

    private static OutputStream create(Context context, String name) throws IOException {
        if (Build.VERSION.SDK_INT >= 29) {
            ContentValues values = new ContentValues();
            values.put(MediaStore.Downloads.DISPLAY_NAME, name);
            Uri uri = context.getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values);
            OutputStream out = uri == null ? null : context.getContentResolver().openOutputStream(uri);
            if (out == null) throw new IOException("no output");
            return out;
        }
        File folder = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS);
        File target = new File(folder, name);
        for (int i = 1; target.exists(); i++) target = new File(folder, i + "-" + name);
        return new FileOutputStream(target);
    }

    private static void toast(Context context, String text) {
        Toast.makeText(context, text, Toast.LENGTH_SHORT).show();
    }
}
