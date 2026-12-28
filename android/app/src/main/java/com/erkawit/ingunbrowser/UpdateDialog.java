package com.erkawit.ingunbrowser;

import android.app.AlertDialog;
import android.graphics.Typeface;
import android.text.format.DateUtils;
import android.text.format.Formatter;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.time.LocalDate;
import java.time.ZoneId;
import java.time.format.DateTimeParseException;

/** Shows a new version: what changed, how far it is, and the buttons for the next step. */
final class UpdateDialog {
    final BrowserActivity browser;
    private final Updates updates;
    private final Ui ui;
    private final AlertDialog dialog;
    private final LinearLayout content;
    private TextView amount;
    private Meter meter;

    UpdateDialog(BrowserActivity browser, Updates updates) {
        this.browser = browser;
        this.updates = updates;
        ui = browser.ui;
        content = ui.column();
        content.setPadding(ui.dp(24), ui.dp(8), ui.dp(24), ui.dp(4));
        ScrollView scroll = new ScrollView(browser);
        scroll.addView(content);
        dialog = new AlertDialog.Builder(browser)
            .setTitle(R.string.update_new)
            .setView(scroll)
            // The real buttons come with each step.
            .setPositiveButton(R.string.update_get, null)
            .setNegativeButton(R.string.close, null)
            .setNeutralButton(R.string.update_page, null)
            .setOnDismissListener(d -> updates.closed(this))
            .show();
        draw();
    }

    void close() {
        dialog.dismiss();
    }

    void draw() {
        Release release = updates.release();
        Updates.Step step = updates.step();
        boolean urgent = updates.isUrgent(), blocking = updates.isBlocking();
        dialog.setCancelable(!blocking);
        dialog.setTitle(step == Updates.Step.READY ? R.string.update_ready : urgent ? R.string.update_urgent : R.string.update_new);
        content.removeAllViews();
        amount = null;
        meter = null;

        StringBuilder facts = new StringBuilder(browser.getString(R.string.update_version, release.version));
        String day = day(release.date);
        if (!day.isEmpty()) facts.append(" · ").append(day);
        facts.append(" · ").append(Formatter.formatShortFileSize(browser, release.size));
        add(facts, 14, R.color.ink, 0);
        add(browser.getString(R.string.update_from, updates.current), 13, R.color.dim, 2);
        int note = switch (step) {
            case FOUND -> urgent ? R.string.update_urgent_note : 0;
            case LOADING -> 0;
            case READY -> updates.isAllowed() ? R.string.update_ready_note : R.string.update_allow_note;
            case INSTALLING -> R.string.update_installing;
            case FAILED -> R.string.update_failed;
        };
        if (note != 0) add(browser.getString(note), 14.5f, step == Updates.Step.FAILED || step == Updates.Step.FOUND ? R.color.warn : R.color.ink, 14);
        if (step == Updates.Step.LOADING) {
            amount = add("", 14.5f, R.color.ink, 14);
            meter = new Meter(browser, ui.color(R.color.line));
            LinearLayout.LayoutParams params = Ui.wide(ui.dp(6));
            params.topMargin = ui.dp(8);
            content.addView(meter, params);
            drawAmount();
        }
        String language = browser.getResources().getConfiguration().getLocales().get(0).getLanguage();
        for (Release.Part part : release.notes(language.equals("th") ? "th" : "en")) {
            add(part.title(), 15, R.color.ink, 16).setTypeface(Typeface.DEFAULT_BOLD);
            for (String item : part.items()) add("• " + item, 14, R.color.ink, 5);
        }

        Runnable later = dialog::dismiss;
        // An urgent update can only be put off when it does not work.
        if (blocking) later = step == Updates.Step.FAILED || (step == Updates.Step.READY && updates.isRefused()) ? () -> {
            updates.waive();
            dialog.dismiss();
        } : null;
        button(AlertDialog.BUTTON_NEGATIVE, blocking ? R.string.update_without : R.string.close, later);
        button(AlertDialog.BUTTON_NEUTRAL, R.string.update_page, step == Updates.Step.FAILED ? updates::openPage : null);
        switch (step) {
            case FOUND -> button(AlertDialog.BUTTON_POSITIVE, R.string.update_get, updates::load);
            case READY -> button(AlertDialog.BUTTON_POSITIVE, R.string.update_now, updates::install);
            case FAILED -> button(AlertDialog.BUTTON_POSITIVE, R.string.update_retry, updates::load);
            default -> button(AlertDialog.BUTTON_POSITIVE, R.string.update_now, null);
        }
    }

    void drawAmount() {
        if (amount == null) return;
        amount.setText(browser.getString(R.string.update_loading, updates.percent()));
        meter.set(updates.percent() / 100f);
    }

    private TextView add(CharSequence text, float size, int color, int above) {
        TextView view = ui.text(text, size, color);
        view.setLineSpacing(ui.dp(2), 1);
        LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
        params.topMargin = ui.dp(above);
        content.addView(view, params);
        return view;
    }

    private void button(int which, int text, Runnable run) {
        Button button = dialog.getButton(which);
        button.setVisibility(run == null ? View.GONE : View.VISIBLE);
        button.setText(text);
        // Set here, a click does not close the dialog.
        button.setOnClickListener(run == null ? null : v -> run.run());
    }

    private String day(String date) {
        try {
            long noon = LocalDate.parse(date).atTime(12, 0).atZone(ZoneId.systemDefault()).toInstant().toEpochMilli();
            return DateUtils.formatDateTime(browser, noon, DateUtils.FORMAT_SHOW_DATE | DateUtils.FORMAT_SHOW_YEAR);
        } catch (DateTimeParseException e) {
            return "";
        }
    }
}
