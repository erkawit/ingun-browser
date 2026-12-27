package com.erkawit.ingunbrowser;

import android.app.DownloadManager;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract;
import android.util.Log;
import android.widget.Toast;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * Moves finished downloads to the places that the user chose. The system calls this even when the app has ended.
 * Other apps can call it too, which does no harm: it only looks at the app's own list.
 */
public final class Arrivals extends BroadcastReceiver {
    private static final int KEPT = Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;

    private static SharedPreferences list(Context context) {
        return context.getSharedPreferences("arrivals", Context.MODE_PRIVATE);
    }

    static void expect(Context context, long id, Uri place, String name) {
        try {
            context.getContentResolver().takePersistableUriPermission(place, KEPT);
        } catch (SecurityException e) {
            Log.w("IngUn", "the place is only open until the app ends", e);
        }
        list(context).edit().putString(String.valueOf(id), place + "\n" + name).commit();
        // A small file may have arrived before it was on the list.
        new Thread(() -> settle(context.getApplicationContext())).start();
    }

    /** Stops a download that is still running, and removes the empty file at the place that the user chose for it. */
    static void cancel(Context context, long id) {
        context.getSystemService(DownloadManager.class).remove(id);
        settle(context);
    }

    @Override
    public void onReceive(Context context, Intent intent) {
        if (!DownloadManager.ACTION_DOWNLOAD_COMPLETE.equals(intent.getAction())) return;
        PendingResult pending = goAsync();
        long id = intent.getLongExtra(DownloadManager.EXTRA_DOWNLOAD_ID, -1);
        new Thread(() -> {
            Context app = context.getApplicationContext();
            // Those that still have to move are looked at on the way.
            if (id >= 0 && !list(app).contains(String.valueOf(id))) look(app, id);
            settle(app);
            pending.finish();
        }).start();
    }

    private static void look(Context context, long id) {
        try (Cursor row = context.getSystemService(DownloadManager.class).query(new DownloadManager.Query().setFilterById(id).setFilterByStatus(DownloadManager.STATUS_SUCCESSFUL))) {
            if (row != null && row.moveToFirst()) Antivirus.admit(context, id, row.getString(row.getColumnIndexOrThrow(DownloadManager.COLUMN_TITLE)));
        }
    }

    /** Also runs when the app starts, for files that were left when the phone was turned off. */
    static synchronized void settle(Context context) {
        DownloadManager downloads = context.getSystemService(DownloadManager.class);
        for (String key : list(context).getAll().keySet()) {
            String[] entry = list(context).getString(key, "\n").split("\n", 2);
            long id = Long.parseLong(key);
            Uri place = Uri.parse(entry[0]);
            int state = DownloadManager.STATUS_FAILED;
            boolean canceled = true;
            try (Cursor row = downloads.query(new DownloadManager.Query().setFilterById(id))) {
                if (row != null && row.moveToFirst()) {
                    state = row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS));
                    canceled = false;
                }
            }
            if (state != DownloadManager.STATUS_SUCCESSFUL && state != DownloadManager.STATUS_FAILED) continue;
            boolean arrived = state == DownloadManager.STATUS_SUCCESSFUL;
            boolean refused = arrived && !Antivirus.admit(context, id, entry[1]);
            boolean saved = arrived && !refused && move(context, downloads, id, place);
            // Choosing a place already made an empty file there. An older file that was to be replaced stays.
            if (!saved && (arrived || isEmpty(context, place))) discard(context, place);
            downloads.remove(id);
            list(context).edit().remove(key).commit();
            try {
                context.getContentResolver().releasePersistableUriPermission(place, KEPT);
            } catch (SecurityException e) {
                // It was never kept.
            }
            if (refused || canceled) continue;
            String note = saved ? context.getString(R.string.saved, entry[1]) : context.getString(R.string.download_failed);
            new Handler(Looper.getMainLooper()).post(() -> Toast.makeText(context, note, Toast.LENGTH_SHORT).show());
        }
    }

    private static boolean move(Context context, DownloadManager downloads, long id, Uri place) {
        try (InputStream in = new ParcelFileDescriptor.AutoCloseInputStream(downloads.openDownloadedFile(id));
            OutputStream out = context.getContentResolver().openOutputStream(place, "wt")) {
            if (out == null) return false;
            PdfActivity.copy(in, out);
            return true;
        } catch (IOException | RuntimeException e) {
            Log.w("IngUn", "could not move the file", e);
            return false;
        }
    }

    private static boolean isEmpty(Context context, Uri place) {
        try (ParcelFileDescriptor file = context.getContentResolver().openFileDescriptor(place, "r")) {
            return file != null && file.getStatSize() == 0;
        } catch (IOException | RuntimeException e) {
            return false;
        }
    }

    private static void discard(Context context, Uri place) {
        try {
            DocumentsContract.deleteDocument(context.getContentResolver(), place);
        } catch (IOException | RuntimeException e) {
            Log.w("IngUn", "could not remove the unfinished file", e);
        }
    }
}
