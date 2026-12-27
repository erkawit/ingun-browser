package com.erkawit.ingunbrowser;

import android.app.AlertDialog;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.util.Log;
import java.util.function.Consumer;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Hands downloads and videos to IngUn Downloader and hears what became of them. The words both sides use are written down in
 * docs/browser-contract.md of the ingun-downloader repository.
 */
final class Handoff {
    /** "always", "choose" for only when the user picks it, "no", or empty until the user was asked. */
    static final String SETTING = "downloader";
    /** The app wishes to become the default. Any app can send this, so it only makes the browser ask. */
    static final String WISH = "com.ingun.browser.DOWNLOADER";
    static final String ADD = "com.ingun.downloader.ADD";
    private static final String APP = "com.ingun.downloader";
    /** Larger ones do not fit between two apps. */
    private static final int LONGEST_JOB = 256 * 1024;
    /** Tests run without the app. */
    static boolean pretend;

    private Handoff() {}

    static boolean installed(Context context) {
        if (pretend) return true;
        try {
            context.getPackageManager().getPackageInfo(APP, 0);
            return true;
        } catch (PackageManager.NameNotFoundException e) {
            return false;
        }
    }

    /** Whether the user can hand something over by hand. */
    static boolean offered(BrowserActivity browser) {
        return !browser.session.store.text(SETTING, "").equals("no") && installed(browser);
    }

    /** Whether the other app is from the same maker, so that it may see cookies. */
    private static boolean trusted(Context context) {
        return pretend || context.getPackageManager().checkSignatures(context.getPackageName(), APP) == PackageManager.SIGNATURE_MATCH;
    }

    /** Kept apart from the settings, which go into backups. */
    private static SharedPreferences memory(Context context) {
        return context.getSharedPreferences("downloader", Context.MODE_PRIVATE);
    }

    // ---- The question ----

    /** Asks whether the app may take over downloads. The answer is empty when the user gave none. */
    static void ask(BrowserActivity browser, Consumer<String> then) {
        String[] answers = {"always", "choose", "no"};
        String[] names = {browser.getString(R.string.hand_always), browser.getString(R.string.hand_choose), browser.getString(R.string.hand_no)};
        String[] answer = {""};
        Ui ui = new Ui(browser);
        android.widget.LinearLayout content = ui.column();
        content.setPadding(ui.dp(24), ui.dp(10), ui.dp(24), ui.dp(4));
        content.addView(ui.text(browser.getString(R.string.hand_note), 14, R.color.dim));
        AlertDialog dialog = new AlertDialog.Builder(browser).setTitle(R.string.hand_title).setView(content).setOnDismissListener(d -> then.accept(answer[0])).create();
        for (int i = 0; i < answers.length; i++) {
            String chosen = answers[i];
            // All answers look alike, so that none is pushed on the user.
            android.widget.Button button = new android.widget.Button(browser);
            button.setText(names[i]);
            button.setAllCaps(false);
            button.setOnClickListener(v -> {
                answer[0] = chosen;
                set(browser, chosen);
                dialog.dismiss();
            });
            content.addView(button, Ui.wide(Ui.WRAP));
        }
        dialog.show();
    }

    static void set(BrowserActivity browser, String value) {
        browser.session.store.settings.edit().putString(SETTING, value).apply();
        if (!installed(browser)) return;
        try {
            send(browser, new JSONObject().put("v", 1).put("kind", "state").put("default", value.equals("always")), (now, state) -> {});
        } catch (JSONException e) {
            throw new AssertionError(e);
        }
    }

    // ---- Jobs ----

    /** What is known about a download or a video. */
    static final class Job {
        final String url;
        String name = "";
        String type = "";
        long size;
        /** The page the user was on, and the frame in it that has the video. */
        String page = "";
        String frame;
        String title = "";
        String agent = "";
        String cookie;
        boolean isPrivate;

        Job(String url) {
            this.url = url;
        }
    }

    interface Answer {
        /** The window may be another one than before, for example after the screen was turned. */
        void hear(BrowserActivity browser, String state);
    }

    /** Asks the app to take a job. The answer is "accepted", "cancelled" or, for everything else, "browser". */
    static void give(BrowserActivity browser, String kind, Job job, Answer answer) {
        try {
            JSONObject text = new JSONObject().put("v", 1).put("kind", kind).put("url", job.url).put("name", job.name).put("size", Math.max(0, job.size))
                .put("mime", job.type == null ? "" : job.type).put("referrer", referrer(job.frame == null ? job.page : job.frame, job.url)).put("userAgent", job.agent)
                .put("page", Address.isWeb(job.page) ? job.page : "").put("title", job.title).put("private", job.isPrivate);
            if (trusted(browser)) text.put("cookie", job.cookie == null ? "" : job.cookie).put("token", memory(browser).getString("token", ""));
            send(browser, text, answer);
        } catch (JSONException e) {
            throw new AssertionError(e);
        }
    }

    private static void send(BrowserActivity browser, JSONObject job, Answer answer) {
        String text = job.toString();
        if (text.length() > LONGEST_JOB) {
            answer.hear(browser, "browser");
            return;
        }
        Intent intent = new Intent(ADD).setClassName(APP, APP + ".HandoffActivity").putExtra("ingun.job", text);
        try {
            browser.startForAnswer(intent, (now, data) -> answer.hear(now, read(now, data == null ? null : data.getStringExtra("ingun.answer"))));
        } catch (ActivityNotFoundException | SecurityException e) {
            Log.w("IngUn", "IngUn Downloader did not start", e);
            answer.hear(browser, "browser");
        }
    }

    private static String read(Context context, String text) {
        try {
            JSONObject said = new JSONObject(text == null ? "{}" : text);
            String state = said.optString("state");
            if (!state.equals("accepted")) return state.equals("cancelled") ? state : "browser";
            String token = said.optString("token");
            if (!token.isEmpty() && token.length() <= 1024 && trusted(context)) memory(context).edit().putString("token", token).apply();
            return state;
        } catch (JSONException e) {
            return "browser";
        }
    }

    /** The address of the page as an engine tells it to a site: only the origin to others, and none after a page with encryption. */
    static String referrer(String page, String target) {
        if (!Address.isWeb(page) || !Address.isWeb(target) || page.startsWith("https:") && !target.startsWith("https:")) return "";
        String origin = Vault.origin(page);
        if (origin == null) return "";
        if (!origin.equals(Vault.origin(target))) return origin + "/";
        String plain = page.split("#", 2)[0];
        // Without a name and password in front of the host.
        String path = plain.substring(plain.indexOf("://") + 3).replaceFirst("^[^/?]*", "");
        return origin + (path.startsWith("/") ? path : "/" + path);
    }

    /** The last part of an address, which tells the videos of a page apart. */
    static String name(String url) {
        String file = Uri.parse(url).getLastPathSegment();
        String host = Address.host(url).replaceFirst("^www\\.", "");
        if (file == null || file.isEmpty()) return host;
        return (file.length() > 48 ? file.substring(0, 28) + "…" + file.substring(file.length() - 18) : file) + " · " + host;
    }
}
