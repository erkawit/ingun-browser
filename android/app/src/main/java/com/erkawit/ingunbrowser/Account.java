package com.erkawit.ingunbrowser;

import android.content.Context;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.util.Log;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.GeneralSecurityException;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** The account on this device: whether it is open, its file and its backup. */
final class Account {
    /** The account closes after this long without being used. */
    private static final long LOCK_AFTER = 15 * 60 * 1000;
    static final int SHORTEST_PASSWORD = 10;

    private final Context context;
    private final Store store;
    private final File file;
    private final Handler handler = new Handler(Looper.getMainLooper());
    /** Passwords are stretched and files are written one after another, away from the screen's thread. */
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private Vault vault;
    private Vault.Open open;
    private long used;
    private boolean busy;
    private boolean backupDue;
    boolean backupFailed;
    /** Shown once, right after it was made. */
    String code;

    Account(Context context, Store store) {
        this.context = context;
        this.store = store;
        file = new File(context.getFilesDir(), "account.ingun");
        if (!file.exists()) return;
        try {
            vault = Vault.parse(new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8));
        } catch (IOException | Vault.FormatException e) {
            Log.e("IngUn", "could not read the account", e);
        }
    }

    boolean exists() {
        return vault != null;
    }

    String name() {
        return vault.name();
    }

    boolean hasDevice() {
        return vault != null && vault.hasSecret(Vault.DEVICE);
    }

    /** The decrypted contents, or null while the account is locked. */
    Vault.Open open() {
        if (open != null && SystemClock.elapsedRealtime() - used > LOCK_AFTER) lock();
        return open;
    }

    /** The user did something with the account, so it stays open for longer. */
    void touch() {
        used = SystemClock.elapsedRealtime();
        handler.removeCallbacks(lockLater);
        handler.postDelayed(lockLater, LOCK_AFTER + 1000);
    }

    private final Runnable lockLater = this::open;

    void lock() {
        open = null;
        code = null;
    }

    // ---- Opening and changing ----

    /**
     * Runs slow work and then "done" with 0 or the text of an error. The work returns what still has to
     * happen on the main thread.
     */
    private void run(Callable<Runnable> work, Consumer<Integer> done) {
        if (busy) return;
        busy = true;
        worker.execute(() -> {
            Runnable then = null;
            int error = 0;
            try {
                then = work.call();
            } catch (Vault.WrongException e) {
                error = R.string.account_wrong;
            } catch (Vault.FormatException e) {
                error = R.string.account_format;
            } catch (Exception | OutOfMemoryError e) {
                Log.w("IngUn", "account", e);
                error = R.string.account_failed;
            }
            Runnable finish = then;
            int failure = error;
            handler.post(() -> {
                busy = false;
                touch();
                if (finish != null) finish.run();
                done.accept(failure);
            });
        });
    }

    void create(String name, String password, Consumer<Integer> done) {
        run(() -> {
            String made = Vault.newCode();
            Vault.Open contents = new Vault.Open(Vault.random(32), new JSONObject());
            Vault fresh = Vault.create(name, password, made, contents);
            write(file, fresh.toString());
            return () -> {
                vault = fresh;
                open = contents;
                code = made;
            };
        }, done);
    }

    void unlock(String slot, String secret, Consumer<Integer> done) {
        Vault from = vault;
        run(() -> {
            Vault.Open contents = from.open(slot, secret);
            return () -> open = contents;
        }, done);
    }

    /** Takes over a backup made by this app or by IngUn on a computer, with its bookmarks and settings. */
    void restore(String text, String slot, String secret, Consumer<Integer> done) {
        run(() -> {
            Vault from = Vault.parse(text);
            Vault.Open contents = from.open(slot, secret);
            JSONArray bookmarks = contents.contents.optJSONArray("bookmarks");
            JSONObject settings = contents.contents.optJSONObject("settings");
            contents.contents.remove("bookmarks");
            contents.contents.remove("settings");
            from.seal(contents);
            write(file, from.toString());
            return () -> {
                vault = from;
                open = contents;
                if (bookmarks != null) store.addBookmarks(bookmarks);
                if (settings != null) store.takeSettings(settings);
            };
        }, done);
    }

    /** Changes the password, the recovery code or the device's secret. "proof" may be null for the device. */
    void change(String slot, String secret, String proofSlot, String proof, Consumer<Integer> done) {
        Vault.Open contents = open();
        if (contents == null) return;
        String before = vault.toString();
        run(() -> {
            Vault changed = Vault.parse(before);
            if (proof != null) changed.open(proofSlot, proof);
            changed.setSecret(slot, secret, contents.key);
            return () -> {
                vault = changed;
                if (slot.equals(Vault.RECOVERY)) code = secret;
                save(contents);
            };
        }, done);
    }

    void removeDevice() {
        Vault.Open contents = open();
        if (contents == null) return;
        vault.removeSecret(Vault.DEVICE);
        save(contents);
    }

    /** Encrypts the contents again and writes them. */
    boolean save(Vault.Open contents) {
        try {
            vault.seal(contents);
            write(file, vault.toString());
        } catch (IOException | GeneralSecurityException e) {
            Log.e("IngUn", "could not save the account", e);
            return false;
        }
        touch();
        backupDue = true;
        backup();
        return true;
    }

    boolean hasBackup() {
        return !store.text("backup", "").isEmpty();
    }

    /** False if the file is still there, in which case nothing changed. */
    boolean delete() {
        if (file.exists() && !file.delete()) return false;
        lock();
        vault = null;
        store.settings.edit().remove("backup").remove(Fingerprint.SETTING).apply();
        Fingerprint.forget();
        return true;
    }

    /** Replaces the file in one step, so a crash leaves either the old or the new one. */
    private static void write(File file, String text) throws IOException {
        File temp = new File(file.getPath() + ".tmp");
        try (FileOutputStream out = new FileOutputStream(temp)) {
            out.write(text.getBytes(StandardCharsets.UTF_8));
            out.getFD().sync();
        }
        if (!temp.renameTo(file)) throw new IOException("rename failed");
    }

    // ---- Backup ----

    void backupSoon() {
        backupDue = true;
    }

    /** Keeps the file that the user chose up to date with passwords, bookmarks and settings. */
    void backup() {
        String target = store.text("backup", "");
        if (!backupDue || open == null || target.isEmpty()) return;
        String text;
        try {
            text = vault.backup(open, store.bookmarksForBackup(), store.settingsForBackup()).toString();
        } catch (GeneralSecurityException | JSONException e) {
            Log.e("IngUn", "could not make the backup", e);
            return;
        }
        backupDue = false;
        worker.execute(() -> {
            boolean failed = false;
            try (OutputStream out = context.getContentResolver().openOutputStream(Uri.parse(target), "wt")) {
                if (out == null) throw new IOException("no output");
                out.write(text.getBytes(StandardCharsets.UTF_8));
            } catch (IOException | RuntimeException e) {
                Log.w("IngUn", "backup failed", e);
                failed = true;
            }
            boolean result = failed;
            handler.post(() -> {
                backupFailed = result;
                // Try again with the next change.
                if (result) backupDue = true;
            });
        });
    }
}
