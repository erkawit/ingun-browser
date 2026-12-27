package com.erkawit.ingunbrowser;

import android.app.DownloadManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.ProviderInfo;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.util.Log;
import android.widget.Toast;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * IngUn Antivirus as an add-on: its list of dangerous sites, which is newer than the one in this app, its rules for
 * sites that no list knows yet, and its check of finished downloads. The browser copies the list and the rules and uses them by itself, so no address leaves the browser.
 */
final class Antivirus {
    private static final String AUTHORITY = "com.ingun.antivirus.guard";
    private static final Uri GUARD = Uri.parse("content://" + AUTHORITY);
    private static final long HOUR = 3_600_000;
    private static final int KEPT = 200;
    /** When, or 0 to try again at the next occasion. */
    private static volatile long copied;

    private Antivirus() {}

    private static boolean ready(Context context) {
        SharedPreferences settings = context.getSharedPreferences("settings", Context.MODE_PRIVATE);
        if (!settings.getBoolean(Addons.ANTIVIRUS.key(), true)) return false;
        ProviderInfo guard = context.getPackageManager().resolveContentProvider(AUTHORITY, 0);
        return guard != null && guard.packageName.equals("com.ingun.antivirus");
    }

    /** Takes over the rules, and the list at most once an hour unless something changed. In the background. */
    static void refresh(Context context, Crime crime, boolean now) {
        Context all = context.getApplicationContext();
        new Thread(() -> crime.scanFor(rules(all))).start();
        long time = android.os.SystemClock.elapsedRealtime();
        if (!now && copied != 0 && time - copied < HOUR) return;
        copied = time;
        Context app = context.getApplicationContext();
        new Thread(() -> crime.also(list(app))).start();
    }

    /** How the app wants sites to be scanned. Versions that have no rules give none. */
    private static Lookalike rules(Context context) {
        if (!ready(context)) return null;
        try (InputStream in = context.getContentResolver().openInputStream(Uri.withAppendedPath(GUARD, "web")); ByteArrayOutputStream text = new ByteArrayOutputStream()) {
            if (in == null) return null;
            PdfActivity.copy(in, text);
            return new Lookalike(new JSONObject(text.toString("UTF-8")));
        } catch (IOException | JSONException | RuntimeException e) {
            Log.w("IngUn", "no rules from IngUn Antivirus", e);
            return null;
        }
    }

    private static synchronized ByteBuffer list(Context context) {
        File list = new File(context.getNoBackupFilesDir(), "antivirus-sites.bin");
        if (!ready(context)) {
            list.delete();
            return null;
        }
        File part = new File(list.getPath() + ".part");
        try (InputStream in = context.getContentResolver().openInputStream(Uri.withAppendedPath(GUARD, "sites")); OutputStream out = new FileOutputStream(part)) {
            if (in == null) throw new IOException("no list");
            PdfActivity.copy(in, out);
            if (part.length() % 5 != 0 || !part.renameTo(list)) throw new IOException("a broken list");
            Log.i("IngUn", "IngUn Antivirus knows " + list.length() / 5 + " dangerous sites");
        } catch (IOException | RuntimeException e) {
            // The one of the last time is better than none.
            Log.w("IngUn", "no new list from IngUn Antivirus", e);
            copied = 0;
        }
        if (list.length() < 5) return null;
        try (FileInputStream in = new FileInputStream(list)) {
            return in.getChannel().map(FileChannel.MapMode.READ_ONLY, 0, list.length() / 5 * 5);
        } catch (IOException e) {
            Log.w("IngUn", "cannot read the list", e);
            return null;
        }
    }

    /** "clean", "suspicious NAME", "threat NAME", or nothing without the app. This takes a moment. */
    static String check(Context context, ParcelFileDescriptor file) {
        Bundle question = new Bundle();
        question.putParcelable("file", file);
        try {
            Bundle answer = context.getContentResolver().call(GUARD, "scan", null, question);
            String result = answer == null ? "" : answer.getString("result", "");
            return result.isEmpty() || result.equals("clean") ? result : result + " " + answer.getString("name", "");
        } catch (RuntimeException e) {
            Log.w("IngUn", "IngUn Antivirus did not answer", e);
            return "";
        }
    }

    private static SharedPreferences verdicts(Context context) {
        return context.getSharedPreferences("verdicts", Context.MODE_PRIVATE);
    }

    static String verdict(Context context, long download) {
        return verdicts(context).getString(String.valueOf(download), "");
    }

    /** Looks at a finished download. A known threat is deleted, and the user is told. Returns whether it may stay. */
    static boolean admit(Context context, long id, String name) {
        if (!ready(context)) return true;
        DownloadManager downloads = context.getSystemService(DownloadManager.class);
        String verdict;
        try (ParcelFileDescriptor file = downloads.openDownloadedFile(id)) {
            verdict = check(context, file);
        } catch (IOException | RuntimeException e) {
            Log.w("IngUn", "cannot read the download", e);
            return true;
        }
        boolean threat = verdict.startsWith("threat");
        if (threat) downloads.remove(id);
        SharedPreferences all = verdicts(context);
        SharedPreferences.Editor edit = all.edit();
        // Numbers of downloads only grow, so the lowest are the oldest.
        if (all.getAll().size() >= KEPT) all.getAll().keySet().stream().sorted(java.util.Comparator.comparingLong(Long::parseLong)).limit(KEPT / 2).forEach(edit::remove);
        if (threat || verdict.isEmpty()) edit.remove(String.valueOf(id));
        else edit.putString(String.valueOf(id), verdict);
        edit.apply();
        tell(context, name, verdict);
        return !threat;
    }

    /** Looks at a file that the browser wrote itself. */
    static boolean admit(Context context, Uri file, String name) {
        if (!ready(context)) return true;
        try (ParcelFileDescriptor open = context.getContentResolver().openFileDescriptor(file, "r")) {
            if (open == null) return true;
            String verdict = check(context, open);
            tell(context, name, verdict);
            return !verdict.startsWith("threat");
        } catch (IOException | RuntimeException e) {
            Log.w("IngUn", "cannot read the file", e);
            return true;
        }
    }

    private static void tell(Context context, String name, String verdict) {
        if (verdict.isEmpty() || verdict.equals("clean")) return;
        boolean threat = verdict.startsWith("threat");
        String text = context.getString(threat ? R.string.guard_deleted : R.string.guard_suspicious, name, verdict.substring(verdict.indexOf(' ') + 1));
        Log.i("IngUn", threat ? "deleted a threat" : "a suspicious file");
        new Handler(Looper.getMainLooper()).post(() -> Toast.makeText(context, text, Toast.LENGTH_LONG).show());
    }
}
