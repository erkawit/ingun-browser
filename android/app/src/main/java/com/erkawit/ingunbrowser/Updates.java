package com.erkawit.ingunbrowser;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.provider.Settings;
import android.util.Log;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.function.Consumer;
import org.json.JSONException;

/**
 * New versions of the app: when to look for one, fetching it, and handing it to Android's installer, which asks the user.
 * The list and the files come from the project's releases over HTTPS. A file is only handed over when its size and SHA-256
 * are those in the list, and Android takes it only if it is signed with the key of the installed app.
 */
final class Updates {
    enum Step {FOUND, LOADING, READY, INSTALLING, FAILED}

    private static final String RELEASES = "https://github.com/erkawit/ingun-browser/releases";
    /** Not while the first pages load. */
    private static final long FIRST = 8_000;
    private static final long AGAIN = 6 * 3_600_000;
    /** Where the releases are. Tests bring their own, or none. */
    static String base = RELEASES;
    private static Updates instance;

    private final Context app;
    private final File folder;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Runnable tick = () -> check(null);
    final String current;
    /** Everything from here on belongs to the main thread. */
    private BrowserActivity browser;
    private UpdateDialog dialog;
    private Release release;
    private Step step = Step.FOUND;
    private int percent;
    /** The user did not let the update be installed. */
    private boolean refused;
    /** The user goes on without an urgent update that could not be installed. */
    private boolean waived;
    private boolean checking;
    /** The update that waits to be installed was shown since the start. */
    private boolean asked;
    private long due;
    /** The installation under way. Answers about older ones do not count. */
    private volatile int session = -1;

    static Updates get(Context context) {
        if (instance == null) instance = new Updates(context.getApplicationContext());
        return instance;
    }

    /** Forgets everything that is not on the disk, like an app that starts again. */
    static void restart() {
        if (instance != null) instance.handler.removeCallbacksAndMessages(null);
        instance = null;
    }

    private Updates(Context app) {
        this.app = app;
        folder = new File(app.getNoBackupFilesDir(), "update");
        try {
            current = app.getPackageManager().getPackageInfo(app.getPackageName(), 0).versionName;
        } catch (PackageManager.NameNotFoundException e) {
            throw new AssertionError(e);
        }
        release = waiting();
        if (release != null) step = Step.READY;
    }

    // ---- State ----

    Release release() {
        return release;
    }

    Step step() {
        return step;
    }

    int percent() {
        return percent;
    }

    boolean isRefused() {
        return refused;
    }

    boolean isUrgent() {
        return release != null && release.isUrgent(current);
    }

    /** Nothing else can be done until the update is in place. */
    boolean isBlocking() {
        return !waived && isUrgent();
    }

    /** Whether the user already lets this app install others. Android asks for that once. */
    boolean isAllowed() {
        return app.getPackageManager().canRequestPackageInstalls();
    }

    private void go(Step next) {
        step = next;
        changed();
    }

    private void changed() {
        if (browser != null) browser.refresh();
        if (dialog != null) dialog.draw();
    }

    // ---- The window ----

    /** The browser is on the screen. */
    void attach(BrowserActivity browser) {
        this.browser = browser;
        plan();
        greet();
        // The user may come back from the settings of Android.
        if (dialog != null) dialog.draw();
    }

    void detach(BrowserActivity browser) {
        if (this.browser != browser) return;
        this.browser = null;
        handler.removeCallbacks(tick);
    }

    /** The window ends, and the dialog in it. */
    void leave(BrowserActivity browser) {
        detach(browser);
        if (dialog == null || dialog.browser != browser) return;
        dialog.close();
        dialog = null;
    }

    /** An update that was loaded earlier asks again each time the app starts, and an urgent one stays. */
    void greet() {
        // The question at the first start comes before this one.
        if (browser == null || dialog != null || release == null || !Consent.asked(browser.session.store)) return;
        if (isBlocking() || (step == Step.READY && !asked)) show();
        if (isBlocking() && step == Step.FOUND) load();
    }

    void show() {
        if (browser == null || release == null) return;
        asked |= step == Step.READY;
        if (dialog != null) return;
        dialog = new UpdateDialog(browser, this);
    }

    void closed(UpdateDialog closed) {
        if (dialog == closed) dialog = null;
    }

    /** An urgent update can only be put off when it does not work. */
    void waive() {
        waived = true;
        changed();
    }

    void openPage() {
        if (browser == null) return;
        // An urgent one would cover the page with the file.
        if (isBlocking()) waive();
        if (dialog != null) dialog.close();
        browser.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(RELEASES + "/latest"), browser, BrowserActivity.class));
    }

    // ---- Looking for a version ----

    private void plan() {
        handler.removeCallbacks(tick);
        if (base != null && browser != null) handler.postDelayed(tick, Math.max(FIRST, due - SystemClock.elapsedRealtime()));
    }

    /** Asks for the latest release. Whoever asks gets a text about the result. */
    void check(Consumer<Integer> asker) {
        if (step == Step.LOADING || step == Step.INSTALLING) {
            if (asker != null) show();
            return;
        }
        if (checking || base == null) return;
        checking = true;
        String url = base + "/latest/download/update.json";
        new Thread(() -> {
            Release found = null;
            try (InputStream in = open(url)) {
                found = new Release(read(in));
            } catch (IOException | JSONException | RuntimeException e) {
                Log.w("IngUn", "could not look for updates", e);
            }
            Release result = found;
            handler.post(() -> checked(result, asker));
        }).start();
    }

    private void checked(Release found, Consumer<Integer> asker) {
        checking = false;
        // Phones are often not online for a while.
        due = SystemClock.elapsedRealtime() + (found == null ? AGAIN / 12 : AGAIN);
        plan();
        boolean fresh = found != null && found.isNew(current) && found.hasFile();
        if (fresh && (release == null || !release.version.equals(found.version))) {
            release = found;
            waived = refused = false;
            go(Step.FOUND);
        }
        greet();
        if (asker == null) return;
        asker.accept(found == null ? R.string.update_offline : fresh ? R.string.update_found : R.string.update_none);
        if (fresh) show();
    }

    /** Java follows redirects, but never from HTTPS to HTTP. */
    private static InputStream open(String url) throws IOException {
        HttpURLConnection connection = (HttpURLConnection) new URL(url).openConnection();
        connection.setConnectTimeout(20_000);
        connection.setReadTimeout(30_000);
        connection.setUseCaches(false);
        connection.setRequestProperty("User-Agent", "IngUn-Browser");
        int status = connection.getResponseCode();
        if (status == 200) return connection.getInputStream();
        connection.disconnect();
        throw new IOException("the answer was " + status);
    }

    private static String read(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] block = new byte[1 << 14];
        for (int n; (n = in.read(block)) > 0; ) {
            out.write(block, 0, n);
            if (out.size() > 1 << 20) throw new IOException("too long");
        }
        return new String(out.toByteArray(), StandardCharsets.UTF_8);
    }

    // ---- Fetching it ----

    void load() {
        if (release == null || step == Step.LOADING || step == Step.INSTALLING || step == Step.READY) return;
        Release wanted = release;
        String url = base + "/download/v" + wanted.version + "/" + wanted.name;
        percent = 0;
        go(Step.LOADING);
        new Thread(() -> {
            boolean done = false;
            try {
                fetch(wanted, url);
                done = true;
            } catch (IOException | RuntimeException e) {
                Log.w("IngUn", "could not load the update", e);
                clear();
            }
            boolean loaded = done;
            handler.post(() -> {
                go(loaded ? Step.READY : Step.FAILED);
                if (loaded) show();
            });
        }).start();
    }

    private void fetch(Release wanted, String url) throws IOException {
        clear();
        if (!folder.isDirectory() && !folder.mkdirs()) throw new IOException("no folder");
        File part = new File(folder, "part");
        int[] last = {0};
        try (InputStream in = open(url); OutputStream out = new FileOutputStream(part)) {
            wanted.copy(in, out, bytes -> {
                int now = (int) Math.min(99, bytes * 100 / wanted.size);
                if (now == last[0]) return;
                last[0] = now;
                handler.post(() -> {
                    percent = now;
                    if (dialog != null) dialog.drawAmount();
                });
            });
        }
        if (!part.renameTo(new File(folder, wanted.name))) throw new IOException("could not keep the file");
        // Written last: the release counts as loaded once this is there.
        Files.write(new File(folder, "release.json").toPath(), wanted.text.getBytes(StandardCharsets.UTF_8));
    }

    /** The release that was loaded before and still waits to be installed. */
    private Release waiting() {
        File list = new File(folder, "release.json");
        if (list.exists()) {
            try {
                Release found = new Release(new String(Files.readAllBytes(list.toPath()), StandardCharsets.UTF_8));
                if (found.isNew(current) && found.hasFile() && new File(folder, found.name).length() == found.size) return found;
            } catch (IOException | JSONException e) {
                Log.w("IngUn", "cannot read the loaded update", e);
            }
        }
        clear();
        return null;
    }

    /** The folder holds nothing but updates. */
    private void clear() {
        // The description goes first, so that a file without one never counts as loaded.
        new File(folder, "release.json").delete();
        File[] files = folder.listFiles();
        if (files != null) for (File file : files) file.delete();
    }

    // ---- Installing it ----

    void install() {
        if (step != Step.READY || browser == null) return;
        if (!isAllowed()) {
            // Android may end the app when the user allows this. The update is asked about again at the next start.
            Intent settings = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + app.getPackageName()));
            try {
                browser.startForAnswer(settings, (back, data) -> allowed());
            } catch (RuntimeException e) {
                Log.w("IngUn", "no settings for this", e);
                go(Step.FAILED);
            }
            return;
        }
        Release wanted = release;
        go(Step.INSTALLING);
        new Thread(() -> {
            try {
                hand(wanted);
            } catch (IOException | RuntimeException e) {
                Log.w("IngUn", "could not hand over the update", e);
                clear();
                handler.post(() -> go(Step.FAILED));
            }
        }).start();
    }

    private void allowed() {
        refused = !isAllowed();
        // The window is not back yet when the answer comes.
        handler.post(() -> {
            if (refused) changed();
            else install();
        });
    }

    /** Checks the file once more while Android gets its own copy. */
    private void hand(Release wanted) throws IOException {
        PackageInstaller installer = app.getPackageManager().getPackageInstaller();
        for (PackageInstaller.SessionInfo old : installer.getMySessions()) abandon(installer, old.getSessionId());
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(app.getPackageName());
        params.setSize(wanted.size);
        int id = installer.createSession(params);
        try (PackageInstaller.Session open = installer.openSession(id)) {
            try (InputStream in = new FileInputStream(new File(folder, wanted.name)); OutputStream out = open.openWrite("app", 0, wanted.size)) {
                wanted.copy(in, out, bytes -> {});
                open.fsync(out);
            }
            session = id;
            // Android adds its answer to the intent, which only this app gets.
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            open.commit(PendingIntent.getBroadcast(app, id, new Intent(app, Answer.class), flags).getIntentSender());
        } catch (IOException | RuntimeException e) {
            abandon(installer, id);
            throw e;
        }
    }

    private static void abandon(PackageInstaller installer, int id) {
        try {
            installer.abandonSession(id);
        } catch (RuntimeException e) {
            // It has ended already.
        }
    }

    private void answered(int id, int status, Intent question, String text) {
        if (id != session) return;
        if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            // From here on Android's own window leads. If it gets lost, the button starts again.
            go(Step.READY);
            if (question == null || browser == null) return;
            try {
                browser.startActivity(question);
            } catch (RuntimeException e) {
                Log.w("IngUn", "no window to install with", e);
                go(Step.FAILED);
            }
        } else if (status == PackageInstaller.STATUS_FAILURE_ABORTED) {
            refused = true;
            go(Step.READY);
        } else if (status != PackageInstaller.STATUS_SUCCESS) {
            Log.w("IngUn", "Android did not install the update: " + text);
            clear();
            go(Step.FAILED);
        }
    }

    /** Android's answer: a question for the user, or how the installation ended. After a success a new version runs. */
    public static final class Answer extends BroadcastReceiver {
        @Override
        @SuppressWarnings("deprecation")
        public void onReceive(Context context, Intent intent) {
            Updates.get(context).answered(intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -1), intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE),
                intent.getParcelableExtra(Intent.EXTRA_INTENT), intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
        }
    }
}
