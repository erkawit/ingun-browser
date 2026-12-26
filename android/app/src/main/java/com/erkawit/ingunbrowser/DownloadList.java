package com.erkawit.ingunbrowser;

import android.app.AlertDialog;
import android.app.DownloadManager;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.text.format.DateUtils;
import android.text.format.Formatter;
import android.view.Gravity;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;

/** The page with the files that the browser downloaded, and what can be done with them. */
final class DownloadList {
    private static final int MOST = 200;

    private static final class Item {
        long id;
        String name;
        String type;
        int state;
        long size;
        long time;
    }

    private final BrowserActivity browser;
    private final DownloadManager downloads;

    DownloadList(BrowserActivity browser) {
        this.browser = browser;
        downloads = browser.getSystemService(DownloadManager.class);
    }

    private List<Item> items() {
        List<Item> items = new ArrayList<>();
        try (Cursor row = downloads.query(new DownloadManager.Query())) {
            while (row != null && row.moveToNext()) {
                Item item = new Item();
                item.id = row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_ID));
                item.type = row.getString(row.getColumnIndexOrThrow(DownloadManager.COLUMN_MEDIA_TYPE));
                item.state = row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS));
                item.size = row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_TOTAL_SIZE_BYTES));
                item.time = row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_LAST_MODIFIED_TIMESTAMP));
                String name = row.getString(row.getColumnIndexOrThrow(DownloadManager.COLUMN_TITLE));
                // The system adds a number to a name that is taken.
                String file = row.getString(row.getColumnIndexOrThrow(DownloadManager.COLUMN_LOCAL_URI));
                String real = file == null || !file.startsWith("file:") ? null : Uri.parse(file).getLastPathSegment();
                item.name = real == null || real.startsWith("arriving-") ? name : real;
                items.add(item);
            }
        }
        items.sort((a, b) -> Long.compare(b.id, a.id));
        return items.size() > MOST ? items.subList(0, MOST) : items;
    }

    void show() {
        Ui ui = browser.ui;
        LinearLayout content = browser.openPage(R.string.downloads, browser.action(R.string.downloads_all, v -> system()));
        List<Item> items = items();
        Set<Addons> ready = Addons.allReady(browser, browser.session.store);
        for (Item item : items) {
            LinearLayout row = browser.setting(content, item.name, note(item), v -> open(item));
            if (item.state == DownloadManager.STATUS_SUCCESSFUL) row.addView(ui.button(R.drawable.ic_more, R.string.more, v -> choose(item, ready)));
        }
        if (items.isEmpty()) {
            TextView empty = ui.text(browser.getString(R.string.nothing), 15, R.color.dim);
            empty.setGravity(Gravity.CENTER);
            empty.setPadding(0, ui.dp(48), 0, 0);
            content.addView(empty, Ui.wide(Ui.WRAP));
        }
    }

    private String note(Item item) {
        String when = DateUtils.getRelativeTimeSpanString(item.time, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS).toString();
        if (item.state == DownloadManager.STATUS_FAILED) return browser.getString(R.string.download_failed) + " · " + when;
        if (item.state != DownloadManager.STATUS_SUCCESSFUL) return browser.getString(R.string.download_active);
        String verdict = Antivirus.verdict(browser, item.id);
        String word = verdict.equals("clean") ? browser.getString(R.string.guard_clean) + " · " : verdict.startsWith("suspicious ") ? browser.getString(R.string.guard_odd, verdict.substring(11)) + " · " : "";
        return word + Formatter.formatShortFileSize(browser, item.size) + " · " + when;
    }

    private void open(Item item) {
        Uri uri = item.state == DownloadManager.STATUS_SUCCESSFUL ? downloads.getUriForDownloadedFile(item.id) : null;
        // Only the system's own list may start the installation of an app.
        if (uri == null || item.name.toLowerCase(java.util.Locale.ROOT).endsWith(".apk")) {
            system();
            return;
        }
        Intent view = new Intent(Intent.ACTION_VIEW).setDataAndType(uri, type(item)).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        if (!Addons.run(browser, view)) browser.toast(R.string.no_app);
    }

    private String type(Item item) {
        String type = downloads.getMimeTypeForDownloadedFile(item.id);
        return type == null ? "application/octet-stream" : type;
    }

    private void choose(Item item, Set<Addons> ready) {
        Uri uri = downloads.getUriForDownloadedFile(item.id);
        if (uri == null) {
            browser.toast(R.string.download_gone);
            return;
        }
        List<Addons.Task> tasks = Addons.tasks(ready, item.name, uri, type(item));
        List<String> names = new ArrayList<>();
        for (Addons.Task task : tasks) names.add(browser.getString(task.name));
        names.add(browser.getString(R.string.open));
        names.add(browser.getString(R.string.share));
        new AlertDialog.Builder(browser)
            .setTitle(item.name)
            .setItems(names.toArray(new String[0]), (dialog, which) -> {
                if (which < tasks.size()) {
                    if (!Addons.run(browser, tasks.get(which).intent)) browser.toast(R.string.no_app);
                } else if (which == tasks.size()) {
                    open(item);
                } else {
                    Intent send = new Intent(Intent.ACTION_SEND).setType(type(item)).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                    send.setClipData(android.content.ClipData.newRawUri(null, uri));
                    Addons.run(browser, Intent.createChooser(send, null));
                }
            })
            .show();
    }

    private void system() {
        if (!Addons.run(browser, new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS))) browser.toast(R.string.no_app);
    }
}
