package com.erkawit.ingunbrowser;

import android.app.AlertDialog;
import android.app.DownloadManager;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.ColorStateList;
import android.database.Cursor;
import android.graphics.Paint;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.ParcelFileDescriptor;
import android.os.SystemClock;
import android.text.TextUtils;
import android.text.format.DateFormat;
import android.text.format.DateUtils;
import android.text.format.Formatter;
import android.view.Gravity;
import android.view.View;
import android.view.ViewTreeObserver;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/** The page with the files that the browser downloaded, and what can be done with them. It looks like the one on computers. */
final class DownloadList {
    private static final int MOST = 200;
    /** How often running downloads are measured, in milliseconds. */
    private static final int PACE = 700;
    /** How many more times the list is read after the last download ended, because IngUn Antivirus answers a little later. */
    private static final int AFTER = 8;

    private static final class Item {
        long id;
        String name;
        String type;
        String url;
        int state;
        long got;
        long size;
        long time;
        /** Finished, but the file was moved or deleted since. */
        boolean gone;
        String verdict;

        boolean done() {
            return state == DownloadManager.STATUS_SUCCESSFUL;
        }

        boolean active() {
            return !done() && state != DownloadManager.STATUS_FAILED;
        }

        /** Changes when the row has to be drawn again. The amount of a running download does not count. */
        String look() {
            return id + " " + (active() ? "active" : state) + " " + gone + " " + verdict + " " + name;
        }
    }

    /** The last measurement of a running download, for its speed. */
    private static final class Mark {
        long got;
        long at;
        double speed;
    }

    /** The parts of a row that move while the file arrives. */
    private static final class Live {
        Meter meter;
        TextView facts;
    }

    private final BrowserActivity browser;
    private final Ui ui;
    private final DownloadManager downloads;
    /** Whether each finished file is still there. Asking takes a moment, so it is only done when the page is looked at. */
    private final Map<Long, Boolean> there = new HashMap<>();
    private final Map<Long, Mark> marks = new HashMap<>();
    private final Map<Long, Live> live = new HashMap<>();
    private final Runnable again = () -> load(false);
    private List<Item> items = new ArrayList<>();
    private String drawn;
    private int rounds;
    private boolean loading;
    private boolean fresh;
    private LinearLayout rows;
    private EditText search;
    private View clear;

    DownloadList(BrowserActivity browser) {
        this.browser = browser;
        ui = browser.ui;
        downloads = browser.getSystemService(DownloadManager.class);
    }

    // ---- The list ----

    /** Finished downloads that the user took off the list. The system would delete the file along with its entry. */
    private static SharedPreferences unlisted(Context context) {
        return context.getSharedPreferences("unlisted", Context.MODE_PRIVATE);
    }

    private static String text(Cursor row, String column) {
        return row.getString(row.getColumnIndexOrThrow(column));
    }

    private static long number(Cursor row, String column) {
        return row.getLong(row.getColumnIndexOrThrow(column));
    }

    private List<Item> read(boolean look) {
        SharedPreferences hidden = unlisted(browser);
        Set<String> left = new HashSet<>(hidden.getAll().keySet());
        List<Item> items = new ArrayList<>();
        try (Cursor row = downloads.query(new DownloadManager.Query())) {
            if (row == null) return items;
            while (row.moveToNext()) {
                Item item = new Item();
                item.id = number(row, DownloadManager.COLUMN_ID);
                if (left.remove(String.valueOf(item.id))) continue;
                item.type = text(row, DownloadManager.COLUMN_MEDIA_TYPE);
                item.url = text(row, DownloadManager.COLUMN_URI);
                item.state = (int) number(row, DownloadManager.COLUMN_STATUS);
                item.got = number(row, DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR);
                item.size = number(row, DownloadManager.COLUMN_TOTAL_SIZE_BYTES);
                item.time = number(row, DownloadManager.COLUMN_LAST_MODIFIED_TIMESTAMP);
                String name = text(row, DownloadManager.COLUMN_TITLE);
                // The system adds a number to a name that is taken.
                String file = text(row, DownloadManager.COLUMN_LOCAL_URI);
                String real = file == null || !file.startsWith("file:") ? null : Uri.parse(file).getLastPathSegment();
                item.name = real == null || real.startsWith("arriving-") ? name == null ? "" : name : real;
                items.add(item);
            }
        }
        // The system has forgotten these too.
        if (!left.isEmpty()) {
            SharedPreferences.Editor edit = hidden.edit();
            left.forEach(edit::remove);
            edit.apply();
        }
        items.sort((a, b) -> Long.compare(b.id, a.id));
        if (items.size() > MOST) items = new ArrayList<>(items.subList(0, MOST));
        if (look) there.clear();
        for (Item item : items) {
            item.verdict = item.done() ? Antivirus.verdict(browser, item.id) : "";
            item.gone = item.done() && !there.computeIfAbsent(item.id, this::exists);
        }
        return items;
    }

    private boolean exists(long id) {
        try (ParcelFileDescriptor file = downloads.openDownloadedFile(id)) {
            return file != null;
        } catch (IOException | RuntimeException e) {
            return false;
        }
    }

    /** Reads the list away from the screen's thread. With look, it also checks which files are still there. */
    private void load(boolean look) {
        rows.removeCallbacks(again);
        fresh |= look;
        if (loading) return;
        loading = true;
        boolean all = fresh;
        fresh = false;
        new Thread(() -> {
            List<Item> found = read(all);
            browser.runOnUiThread(() -> {
                loading = false;
                if (!rows.isAttachedToWindow() || browser.isDestroyed()) return;
                items = found;
                measure();
                draw();
                if (fresh) {
                    load(true);
                    return;
                }
                rounds = found.stream().anyMatch(Item::active) ? AFTER : rounds - 1;
                // It goes on when the user comes back to the page.
                if (rounds > 0 && rows.getWindowVisibility() == View.VISIBLE) rows.postDelayed(again, PACE);
            });
        }).start();
    }

    private void measure() {
        long now = SystemClock.elapsedRealtime();
        Map<Long, Mark> old = new HashMap<>(marks);
        marks.clear();
        for (Item item : items) {
            if (!item.active()) continue;
            Mark last = old.get(item.id);
            Mark mark = new Mark();
            mark.got = item.got;
            mark.at = now;
            if (last != null && now > last.at) {
                double latest = Math.max(0, item.got - last.got) * 1000.0 / (now - last.at);
                mark.speed = last.speed > 0 ? last.speed * .8 + latest * .2 : latest;
            }
            marks.put(item.id, mark);
        }
    }

    // ---- The page ----

    void show() {
        LinearLayout actions = ui.row();
        clear = browser.action(R.string.downloads_clear, v -> browser.confirm(R.string.downloads_clear, R.string.downloads_clear_note, this::clear));
        clear.setVisibility(View.GONE);
        actions.addView(clear);
        actions.addView(ui.button(R.drawable.ic_folder, R.string.downloads_all, v -> system()));
        LinearLayout content = browser.openPage(R.string.downloads, actions);
        search = browser.searchField(content, browser.getString(R.string.downloads_find), this::draw);
        search.setVisibility(View.GONE);
        rows = ui.column();
        content.addView(rows, Ui.wide(Ui.WRAP));
        // Files may have changed while another app or a dialog was in front.
        ViewTreeObserver.OnWindowFocusChangeListener back = focus -> {
            if (focus) load(true);
        };
        rows.addOnAttachStateChangeListener(new View.OnAttachStateChangeListener() {
            @Override
            public void onViewAttachedToWindow(View view) {
                view.getViewTreeObserver().addOnWindowFocusChangeListener(back);
            }

            @Override
            public void onViewDetachedFromWindow(View view) {
                view.getViewTreeObserver().removeOnWindowFocusChangeListener(back);
                view.removeCallbacks(again);
            }
        });
        if (rows.isAttachedToWindow()) rows.getViewTreeObserver().addOnWindowFocusChangeListener(back);
        load(true);
    }

    private void draw() {
        String[] words = search.getText().toString().toLowerCase(Locale.ROOT).trim().split("\\s+");
        List<Item> found = new ArrayList<>();
        StringBuilder look = new StringBuilder(items.isEmpty() ? "none" : "some");
        for (Item item : items) {
            String all = (item.name + " " + item.url).toLowerCase(Locale.ROOT);
            boolean fits = true;
            for (String word : words) fits &= all.contains(word);
            if (!fits) continue;
            found.add(item);
            look.append('\n').append(item.look());
        }
        if (!look.toString().equals(drawn)) {
            drawn = look.toString();
            build(found);
        }
        for (Item item : found) if (live.containsKey(item.id)) drawAmount(item, live.get(item.id));
    }

    private void build(List<Item> found) {
        rows.removeAllViews();
        live.clear();
        search.setVisibility(items.isEmpty() ? View.GONE : View.VISIBLE);
        clear.setVisibility(items.stream().allMatch(Item::active) ? View.GONE : View.VISIBLE);
        if (found.isEmpty()) {
            rows.addView(items.isEmpty() ? empty() : nothing(), Ui.wide(Ui.WRAP));
            return;
        }
        Set<Addons> ready = Addons.allReady(browser, browser.session.store);
        String last = "";
        LinearLayout group = null;
        for (Item item : found) {
            String day = day(item.time);
            if (group == null || !day.equals(last)) {
                last = day;
                TextView when = ui.text(day, 13, R.color.dim);
                when.setTypeface(Typeface.DEFAULT_BOLD);
                if (Build.VERSION.SDK_INT >= 28) when.setAccessibilityHeading(true);
                when.setPadding(ui.dp(18), ui.dp(12), ui.dp(18), ui.dp(8));
                rows.addView(when, Ui.wide(Ui.WRAP));
                group = group();
            } else {
                View line = new View(browser);
                line.setBackgroundColor(ui.color(R.color.line));
                group.addView(line, Ui.wide(Math.max(1, ui.dp(.5f))));
            }
            group.addView(row(item, ready), Ui.wide(Ui.WRAP));
        }
    }

    private LinearLayout group() {
        LinearLayout group = ui.column();
        GradientDrawable card = ui.rounded(ui.color(R.color.card), 14);
        card.setStroke(ui.dp(1), ui.color(R.color.line));
        group.setBackground(card);
        group.setClipToOutline(true);
        int edge = ui.dp(1);
        group.setPadding(edge, edge, edge, edge);
        LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
        params.setMargins(ui.dp(14), 0, ui.dp(14), ui.dp(8));
        rows.addView(group, params);
        return group;
    }

    private View nothing() {
        TextView view = ui.text(browser.getString(R.string.downloads_unfound), 15, R.color.dim);
        view.setGravity(Gravity.CENTER);
        view.setPadding(ui.dp(24), ui.dp(48), ui.dp(24), 0);
        return view;
    }

    private View empty() {
        LinearLayout box = ui.column();
        box.setGravity(Gravity.CENTER_HORIZONTAL);
        box.setPadding(ui.dp(24), ui.dp(96), ui.dp(24), 0);
        ImageView sign = new ImageView(browser);
        sign.setImageResource(R.drawable.ic_download);
        sign.setImageTintList(ColorStateList.valueOf(ui.color(R.color.accent)));
        sign.setPadding(ui.dp(22), ui.dp(22), ui.dp(22), ui.dp(22));
        sign.setBackground(ui.rounded(ui.color(R.color.accent) & 0xffffff | 0x1f000000, 38));
        box.addView(sign, new LinearLayout.LayoutParams(ui.dp(76), ui.dp(76)));
        TextView title = ui.text(browser.getString(R.string.downloads_none), 17, R.color.ink);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setPadding(0, ui.dp(16), 0, ui.dp(4));
        title.setGravity(Gravity.CENTER);
        box.addView(title, Ui.wide(Ui.WRAP));
        TextView note = ui.text(browser.getString(R.string.downloads_none_note), 14, R.color.dim);
        note.setGravity(Gravity.CENTER);
        box.addView(note, Ui.wide(Ui.WRAP));
        return box;
    }

    // ---- One file ----

    private View row(Item item, Set<Addons> ready) {
        LinearLayout row = ui.row();
        row.setPadding(ui.dp(13), ui.dp(11), ui.dp(3), ui.dp(11));
        row.setMinimumHeight(ui.dp(66));
        LinearLayout.LayoutParams size = new LinearLayout.LayoutParams(ui.dp(42), ui.dp(42));
        size.setMarginEnd(ui.dp(12));
        row.addView(kind(item.name), size);

        LinearLayout about = ui.column();
        TextView name = ui.line(item.name, 15, item.gone ? R.color.dim : R.color.ink);
        // The ending stays in sight.
        name.setEllipsize(TextUtils.TruncateAt.MIDDLE);
        name.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        if (item.gone) name.setPaintFlags(name.getPaintFlags() | Paint.STRIKE_THRU_TEXT_FLAG);
        about.addView(name);
        if (!item.gone && !item.verdict.isEmpty()) {
            boolean clean = item.verdict.equals("clean");
            TextView verdict = ui.line(clean ? browser.getString(R.string.guard_clean) : browser.getString(R.string.guard_odd, item.verdict.replaceFirst("^suspicious ", "")),
                12.5f, clean ? R.color.good : R.color.odd);
            verdict.setTypeface(Typeface.DEFAULT_BOLD);
            about.addView(verdict);
        }
        boolean failed = item.state == DownloadManager.STATUS_FAILED;
        TextView facts = ui.line("", 12.5f, failed ? R.color.warn : R.color.dim);
        facts.setFontFeatureSettings("tnum");
        if (item.active()) {
            Live parts = new Live();
            parts.meter = new Meter(browser, ui.color(R.color.line));
            LinearLayout.LayoutParams line = Ui.wide(ui.dp(5));
            line.setMargins(0, ui.dp(6), 0, ui.dp(4));
            about.addView(parts.meter, line);
            parts.facts = facts;
            live.put(item.id, parts);
        } else {
            String state = failed ? browser.getString(R.string.download_unfinished) : item.gone ? browser.getString(R.string.download_missing) : Formatter.formatShortFileSize(browser, item.size);
            // The site is last, because the end is cut off on a narrow screen.
            facts.setText(join(state, DateFormat.getTimeFormat(browser).format(item.time), Address.host(item.url)));
        }
        about.addView(facts);
        row.addView(about, Ui.fill());

        if (item.active()) {
            row.addView(button(R.drawable.ic_close, R.string.download_stop, () -> stop(item)));
        } else if (failed || item.gone) {
            if (failed && Address.isWeb(item.url)) row.addView(button(R.drawable.ic_reload, R.string.retry, () -> retry(item)));
            row.addView(button(R.drawable.ic_close, R.string.download_unlist, () -> unlist(item)));
        } else {
            row.addView(button(R.drawable.ic_more, R.string.more, () -> choose(item, ready)));
            row.setBackground(ui.ripple(ui.rounded(0, 0)));
            row.setOnClickListener(v -> open(item));
        }
        return row;
    }

    private View button(int icon, int label, Runnable run) {
        android.widget.ImageButton view = ui.button(icon, label, v -> run.run());
        view.setImageTintList(ColorStateList.valueOf(ui.color(R.color.dim)));
        view.setLayoutParams(new LinearLayout.LayoutParams(ui.dp(44), ui.dp(44)));
        return view;
    }

    /** A sign with the ending of the name, in a color for the type of file. */
    private View kind(String name) {
        String ending = FileKind.ending(name);
        int tone = FileKind.tone(ending);
        int ink = ui.isDark() ? FileKind.lighter(tone) : tone;
        GradientDrawable shape = ui.rounded(tone & 0xffffff | (ui.isDark() ? 0x4d000000 : 0x26000000), 10);
        if (ending.isEmpty() || ending.length() > 4) {
            ImageView sign = new ImageView(browser);
            sign.setImageResource(R.drawable.ic_download);
            sign.setImageTintList(ColorStateList.valueOf(ink));
            sign.setScaleType(ImageView.ScaleType.CENTER);
            sign.setBackground(shape);
            return sign;
        }
        TextView sign = ui.text(ending.toUpperCase(Locale.ROOT), 11, R.color.ink);
        // The tile does not grow with the size of the system's text.
        sign.setTextSize(android.util.TypedValue.COMPLEX_UNIT_DIP, 11);
        sign.setTextColor(ink);
        sign.setTypeface(Typeface.DEFAULT_BOLD);
        sign.setGravity(Gravity.CENTER);
        sign.setBackground(shape);
        sign.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        return sign;
    }

    private void drawAmount(Item item, Live parts) {
        double share = item.size > 0 ? Math.min(1, (double) item.got / item.size) : -1;
        parts.meter.set((float) share);
        Mark mark = marks.get(item.id);
        double speed = mark == null || item.state != DownloadManager.STATUS_RUNNING ? 0 : mark.speed;
        String got = Formatter.formatShortFileSize(browser, item.got);
        parts.facts.setText(join(
            item.state == DownloadManager.STATUS_PAUSED ? browser.getString(R.string.download_waiting) : "",
            share >= 0 ? (int) (share * 100) + "%" : "",
            share >= 0 ? browser.getString(R.string.download_amount, got, Formatter.formatShortFileSize(browser, item.size)) : item.got > 0 ? got : browser.getString(R.string.download_active),
            speed >= 1 && item.size > item.got ? left((item.size - item.got) / speed) : speed >= 1 ? Formatter.formatShortFileSize(browser, (long) speed) + "/s" : ""));
    }

    private String left(double seconds) {
        if (seconds < 60) return browser.getString(R.string.left_seconds, Math.max(1, Math.round(seconds)));
        if (seconds < 5400) return browser.getString(R.string.left_minutes, Math.round(seconds / 60));
        return browser.getString(R.string.left_hours, seconds / 3600);
    }

    private static String join(String... parts) {
        StringBuilder all = new StringBuilder();
        for (String part : parts) if (!part.isEmpty()) all.append(all.length() == 0 ? "" : " · ").append(part);
        return all.toString();
    }

    private String day(long time) {
        if (DateUtils.isToday(time)) return browser.getString(R.string.today);
        if (DateUtils.isToday(time + DateUtils.DAY_IN_MILLIS)) return browser.getString(R.string.yesterday);
        // Unlike DateUtils, this counts the years the way the language does, as on computers.
        Locale locale = browser.getResources().getConfiguration().getLocales().get(0);
        return android.icu.text.DateFormat.getInstanceForSkeleton("yMMMMEEEEd", locale).format(new java.util.Date(time));
    }

    // ---- What can be done with it ----

    private void stop(Item item) {
        new Thread(() -> {
            Arrivals.cancel(browser.getApplicationContext(), item.id);
            browser.runOnUiThread(() -> load(false));
        }).start();
    }

    private void retry(Item item) {
        Downloads.retry(browser, item.url, item.name, item.type, () -> {
            downloads.remove(item.id);
            load(true);
        });
    }

    private void unlist(Item item) {
        unlist(Collections.singletonList(item));
    }

    private void clear() {
        List<Item> ended = new ArrayList<>();
        for (Item item : items) if (!item.active()) ended.add(item);
        unlist(ended);
    }

    /** Takes entries off the list. Finished files stay on the phone. */
    private void unlist(List<Item> list) {
        SharedPreferences.Editor edit = unlisted(browser).edit();
        for (Item item : list) {
            if (item.done()) edit.putBoolean(String.valueOf(item.id), true);
            else downloads.remove(item.id);
        }
        edit.apply();
        load(true);
    }

    private void open(Item item) {
        Uri uri = downloads.getUriForDownloadedFile(item.id);
        // Only the system's own list may start the installation of an app.
        if (uri == null || item.name.toLowerCase(Locale.ROOT).endsWith(".apk")) {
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
        List<String> names = new ArrayList<>();
        List<Runnable> runs = new ArrayList<>();
        for (Addons.Task task : Addons.tasks(ready, item.name, uri, type(item))) {
            names.add(browser.getString(task.name));
            runs.add(() -> {
                if (!Addons.run(browser, task.intent)) browser.toast(R.string.no_app);
            });
        }
        names.add(browser.getString(R.string.open));
        runs.add(() -> open(item));
        names.add(browser.getString(R.string.share));
        runs.add(() -> {
            Intent send = new Intent(Intent.ACTION_SEND).setType(type(item)).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            send.setClipData(android.content.ClipData.newRawUri(null, uri));
            Addons.run(browser, Intent.createChooser(send, null));
        });
        names.add(browser.getString(R.string.download_unlist));
        runs.add(() -> unlist(item));
        new AlertDialog.Builder(browser)
            .setTitle(item.name)
            .setItems(names.toArray(new String[0]), (dialog, which) -> runs.get(which).run())
            .show();
    }

    private void system() {
        if (!Addons.run(browser, new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS))) browser.toast(R.string.no_app);
    }
}
