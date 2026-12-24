package com.erkawit.ingunbrowser;

import android.app.AlertDialog;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ShortcutInfo;
import android.content.pm.ShortcutManager;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.Typeface;
import android.graphics.drawable.AdaptiveIconDrawable;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Icon;
import android.net.Uri;
import android.os.SystemClock;
import android.text.InputFilter;
import android.util.Log;
import android.view.View;
import android.widget.Button;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.MalformedURLException;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** A website that the user puts on the home screen. {@link AppActivity} opens it. */
final class WebApp {
    /** The size of an adaptive icon, 108 dp on the sharpest screens. Launchers show the middle two thirds. */
    private static final int SIZE = 432;
    private static final int MAX_FILE = 1 << 20;
    private static final long TIME = 8000;
    private static final Pattern NUMBER = Pattern.compile("\\d{1,4}");

    /** What the page says about itself. */
    private static final String FIND = "(()=>{const m=n=>{const e=document.querySelector('meta[name=\"'+n+'\"]');return e?e.content:''},"
        + "x=document.querySelector('link[rel~=manifest]');return{name:m('application-name')||m('apple-mobile-web-app-title'),manifest:x?x.href:'',"
        + "icons:[...document.querySelectorAll('link[rel~=icon],link[rel~=apple-touch-icon],link[rel~=apple-touch-icon-precomposed]')].slice(0,20)"
        + ".map(e=>({src:e.href,sizes:e.sizes.value||(/apple/.test(e.rel)?'180x180':''),type:e.type}))}})()";

    record Picture(String url, boolean maskable, int score) {}

    final String start;
    final String name;
    /** Best first. */
    final List<Picture> pictures = new ArrayList<>();

    /** The page and its manifest are not trusted: an app can only start on the site that the user is on. */
    WebApp(String page, String title, JSONObject found, JSONObject manifest, String manifestUrl) {
        String first = manifest.optString("start_url").isEmpty() ? null : resolve(manifestUrl, manifest.optString("start_url"));
        start = first != null && sameOrigin(first, page) ? first : page;
        String chosen = Address.host(page);
        for (String text : new String[] {title, found.optString("name"), manifest.optString("name"), manifest.optString("short_name")}) {
            String clean = text == null ? "" : text.replaceAll("[\\s\\p{Cntrl}]+", " ").trim();
            if (!clean.isEmpty()) chosen = clean;
        }
        name = chosen.length() > 40 ? chosen.substring(0, 40).trim() : chosen;
        addPictures(manifest.optJSONArray("icons"), manifestUrl);
        addPictures(found.optJSONArray("icons"), page);
        String usual = resolve(page, "/apple-touch-icon.png");
        if (usual != null) pictures.add(new Picture(usual, false, 40));
        pictures.sort((a, b) -> b.score - a.score);
    }

    private void addPictures(JSONArray list, String base) {
        for (int i = 0; list != null && i < Math.min(list.length(), 40); i++) {
            JSONObject item = list.optJSONObject(i);
            if (item == null) continue;
            String url = resolve(base, item.optString("src"));
            String purpose = item.optString("purpose", "any").toLowerCase(Locale.ROOT);
            boolean maskable = purpose.contains("maskable");
            // Android has no reader for SVG.
            if (url == null || item.optString("type").contains("svg") || url.split("[?#]", 2)[0].toLowerCase(Locale.ROOT).endsWith(".svg")) continue;
            if (!maskable && !purpose.contains("any")) continue;
            int size = 0;
            Matcher number = NUMBER.matcher(item.optString("sizes"));
            while (number.find()) size = Math.max(size, Integer.parseInt(number.group()));
            // The smallest file that is still sharp, and one made for launchers before the others.
            pictures.add(new Picture(url, maskable, size < 144 ? size : 1000 - size / 10 + (maskable ? 500 : 0)));
        }
    }

    static String resolve(String base, String link) {
        if (link.isEmpty()) return null;
        try {
            String url = new URL(new URL(base), link).toString();
            return Address.isWeb(url) ? url : null;
        } catch (MalformedURLException e) {
            return null;
        }
    }

    private static int port(URL url) {
        return url.getPort() < 0 ? url.getDefaultPort() : url.getPort();
    }

    private static boolean sameOrigin(String a, String b) {
        try {
            URL one = new URL(a);
            URL two = new URL(b);
            return one.getProtocol().equals(two.getProtocol()) && one.getHost().equalsIgnoreCase(two.getHost()) && port(one) == port(two);
        } catch (MalformedURLException e) {
            return false;
        }
    }

    /** Whether a page belongs to the app. The address is shown on all others, so that no site can pass for the app. */
    static boolean inside(String start, String url) {
        try {
            URL app = new URL(start);
            URL page = new URL(url);
            return app.getProtocol().equals(page.getProtocol()) && port(app) == port(page) && plain(app).equals(plain(page));
        } catch (MalformedURLException e) {
            return false;
        }
    }

    /** Sites send phones from www.example.com to m.example.com. */
    private static String plain(URL url) {
        String host = url.getHost().toLowerCase(Locale.ROOT);
        String rest = host.replaceFirst("^(www|m|mobile)\\.", "");
        return rest.contains(".") ? rest : host;
    }

    // ---- Adding ----

    /** Shows the name and icon that the app will get, and adds it when the user agrees. */
    static void offer(BrowserActivity browser, Tab tab) {
        ShortcutManager shortcuts = browser.getSystemService(ShortcutManager.class);
        if (!shortcuts.isRequestPinShortcutSupported()) {
            browser.toast(R.string.pin_unsupported);
            return;
        }
        String page = tab.url;
        String title = tab.title;
        String agent = tab.view.getSettings().getUserAgentString();
        Bitmap small = tab.view.getFavicon();
        tab.view.evaluateJavascript(FIND, answer -> {
            if (browser.isDestroyed()) return;
            JSONObject found = object(answer);
            WebApp early = new WebApp(page, title, found, new JSONObject(), page);
            Ui ui = new Ui(browser);
            LinearLayout form = ui.row();
            form.setPadding(ui.dp(24), ui.dp(16), ui.dp(24), 0);
            ImageView picture = new ImageView(browser);
            form.addView(picture, new LinearLayout.LayoutParams(ui.dp(56), ui.dp(56)));
            EditText name = new EditText(browser);
            name.setSingleLine();
            name.setHint(R.string.pin_name);
            name.setFilters(new InputFilter[] {new InputFilter.LengthFilter(40)});
            name.setText(early.name);
            LinearLayout.LayoutParams params = Ui.fill();
            params.setMarginStart(ui.dp(16));
            form.addView(name, params);
            WebApp[] app = {early};
            Bitmap[] icon = {letter(early.name)};
            picture.setImageDrawable(preview(browser, icon[0]));
            AlertDialog dialog = new AlertDialog.Builder(browser)
                .setTitle(R.string.pin)
                .setMessage(R.string.pin_note)
                .setView(form)
                .setNegativeButton(R.string.cancel, null)
                .setPositiveButton(R.string.pin_add, (d, w) -> {
                    String typed = name.getText().toString().trim();
                    add(browser, shortcuts, app[0].start, typed.isEmpty() ? app[0].name : typed, icon[0]);
                })
                .show();
            Button add = dialog.getButton(AlertDialog.BUTTON_POSITIVE);
            add.setEnabled(false);
            new Thread(() -> {
                long end = SystemClock.elapsedRealtime() + TIME;
                String manifestUrl = resolve(page, found.optString("manifest"));
                byte[] manifest = manifestUrl == null ? null : fetch(manifestUrl, agent, end);
                WebApp full = manifest == null ? early : new WebApp(page, title, found, object(new String(manifest, StandardCharsets.UTF_8)), manifestUrl);
                Bitmap best = full.load(agent, end);
                if (best == null) best = small != null && small.getWidth() >= 48 ? adaptive(small, false) : letter(full.name);
                Bitmap chosen = best;
                browser.runOnUiThread(() -> {
                    if (!dialog.isShowing()) return;
                    if (name.getText().toString().equals(early.name)) name.setText(full.name);
                    app[0] = full;
                    icon[0] = chosen;
                    picture.setImageDrawable(preview(browser, chosen));
                    add.setEnabled(true);
                });
            }).start();
        });
    }

    private static JSONObject object(String text) {
        try {
            // Some manifests start with a byte order mark.
            return new JSONObject(text.startsWith("\ufeff") ? text.substring(1) : text);
        } catch (JSONException e) {
            return new JSONObject();
        }
    }

    private static AdaptiveIconDrawable preview(Context context, Bitmap icon) {
        return new AdaptiveIconDrawable(new BitmapDrawable(context.getResources(), icon), null);
    }

    static String id(String start) {
        return "app-" + Integer.toHexString(start.hashCode());
    }

    static File picture(Context context, String start) {
        return new File(new File(context.getFilesDir(), "apps"), id(start) + ".png");
    }

    static Intent intent(Context context, String start, String name) {
        return new Intent(Intent.ACTION_VIEW, Uri.parse(start), context, AppActivity.class).putExtra(AppActivity.NAME, name);
    }

    private static void add(BrowserActivity browser, ShortcutManager shortcuts, String start, String name, Bitmap icon) {
        ShortcutInfo shortcut = new ShortcutInfo.Builder(browser, id(start))
            .setShortLabel(name)
            .setIcon(Icon.createWithAdaptiveBitmap(icon))
            .setIntent(intent(browser, start, name))
            .build();
        new Thread(() -> {
            File file = picture(browser, start);
            // Pictures of apps that the user took off the home screen.
            Set<String> used = new HashSet<>();
            for (ShortcutInfo old : shortcuts.getPinnedShortcuts()) used.add(old.getId() + ".png");
            File[] files = file.getParentFile().listFiles((folder, other) -> !used.contains(other));
            for (File old : files == null ? new File[0] : files) old.delete();
            file.getParentFile().mkdirs();
            try (FileOutputStream out = new FileOutputStream(file)) {
                icon.compress(Bitmap.CompressFormat.PNG, 100, out);
            } catch (IOException e) {
                Log.w("IngUn", "could not keep the picture of an app", e);
            }
            shortcuts.requestPinShortcut(shortcut, null);
        }).start();
    }

    // ---- Pictures ----

    private Bitmap load(String agent, long end) {
        for (int i = 0; i < Math.min(pictures.size(), 4); i++) {
            Picture picture = pictures.get(i);
            byte[] data = fetch(picture.url, agent, end);
            if (data == null) continue;
            BitmapFactory.Options options = new BitmapFactory.Options();
            options.inJustDecodeBounds = true;
            BitmapFactory.decodeByteArray(data, 0, data.length, options);
            if (options.outWidth < 48 || options.outHeight < 48 || options.outWidth > 4096 || options.outHeight > 4096) continue;
            options.inJustDecodeBounds = false;
            options.inSampleSize = Math.max(1, Integer.highestOneBit(Math.max(options.outWidth, options.outHeight) / SIZE));
            Bitmap bitmap = BitmapFactory.decodeByteArray(data, 0, data.length, options);
            if (bitmap != null) return adaptive(bitmap, picture.maskable);
        }
        return null;
    }

    /** Without cookies, because these files are the same for everyone. */
    private static byte[] fetch(String url, String agent, long end) {
        int left = (int) (end - SystemClock.elapsedRealtime());
        if (left <= 0) return null;
        HttpURLConnection connection = null;
        try {
            connection = (HttpURLConnection) new URL(url).openConnection();
            connection.setConnectTimeout(left);
            connection.setReadTimeout(left);
            connection.setRequestProperty("User-Agent", agent);
            if (connection.getResponseCode() != 200) return null;
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            try (InputStream in = connection.getInputStream()) {
                byte[] buffer = new byte[1 << 14];
                for (int n; (n = in.read(buffer)) > 0; ) {
                    out.write(buffer, 0, n);
                    if (out.size() > MAX_FILE || SystemClock.elapsedRealtime() > end) return null;
                }
            }
            return out.toByteArray();
        } catch (IOException | RuntimeException e) {
            return null;
        } finally {
            if (connection != null) connection.disconnect();
        }
    }

    /** Launchers cut icons into their own shape, so the picture goes in the middle of a background. */
    static Bitmap adaptive(Bitmap source, boolean maskable) {
        Bitmap icon = Bitmap.createBitmap(SIZE, SIZE, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(icon);
        int corner = source.getPixel(0, 0);
        boolean full = Color.alpha(corner) == 255;
        canvas.drawColor(full ? corner : 0xffffffff);
        float side = SIZE * (maskable ? 0.76f : full ? 0.667f : 0.5f);
        float scale = side / Math.max(source.getWidth(), source.getHeight());
        int width = Math.round(source.getWidth() * scale);
        int height = Math.round(source.getHeight() * scale);
        int left = (SIZE - width) / 2;
        int top = (SIZE - height) / 2;
        canvas.drawBitmap(source, null, new Rect(left, top, left + width, top + height), new Paint(Paint.FILTER_BITMAP_FLAG));
        return icon;
    }

    private static Bitmap letter(String name) {
        Bitmap icon = Bitmap.createBitmap(SIZE, SIZE, Bitmap.Config.ARGB_8888);
        Canvas canvas = new Canvas(icon);
        canvas.drawColor(0xff7a1fd1);
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        paint.setColor(0xffffffff);
        paint.setTextSize(SIZE * 0.36f);
        paint.setTypeface(Typeface.DEFAULT_BOLD);
        paint.setTextAlign(Paint.Align.CENTER);
        String first = name.isEmpty() ? "?" : name.substring(0, name.offsetByCodePoints(0, 1)).toUpperCase(Locale.ROOT);
        canvas.drawText(first, SIZE / 2f, SIZE / 2f - (paint.ascent() + paint.descent()) / 2, paint);
        return icon;
    }
}
