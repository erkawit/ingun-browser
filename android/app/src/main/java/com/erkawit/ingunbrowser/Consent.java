package com.erkawit.ingunbrowser;

import android.app.AlertDialog;
import android.widget.CheckBox;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/** Asks whether passwords and keys may be kept, and what may be deleted when the user no longer wants that. */
final class Consent {
    private static final String SETTING = "consent";

    private Consent() {}

    static boolean given(Store store) {
        return store.text(SETTING, "").equals("yes");
    }

    static boolean asked(Store store) {
        return !store.text(SETTING, "").isEmpty();
    }

    private static void set(BrowserActivity browser, boolean yes) {
        browser.session.store.settings.edit().putString(SETTING, yes ? "yes" : "no").apply();
    }

    /** The question. At the first start it stays until it is answered. */
    static void ask(BrowserActivity browser, Runnable then) {
        boolean first = !asked(browser.session.store);
        AlertDialog.Builder dialog = new AlertDialog.Builder(browser)
            .setTitle(R.string.consent_title)
            .setMessage(R.string.consent_text)
            .setCancelable(!first)
            .setPositiveButton(R.string.consent_yes, (d, w) -> {
                set(browser, true);
                then.run();
            });
        if (first) {
            dialog.setNegativeButton(R.string.consent_no, (d, w) -> {
                if (browser.session.account.exists()) {
                    stop(browser, then);
                } else {
                    set(browser, false);
                    then.run();
                }
            });
        } else {
            dialog.setNegativeButton(R.string.cancel, null);
        }
        dialog.show();
    }

    /** Says what is deleted. The button for it works only once the user ticked that they read and agree. */
    static void stop(BrowserActivity browser, Runnable then) {
        Account account = browser.session.account;
        Ui ui = new Ui(browser);
        LinearLayout content = ui.column();
        content.setPadding(ui.dp(24), ui.dp(10), ui.dp(24), 0);
        StringBuilder text = new StringBuilder(browser.getString(R.string.stop_lead));
        if (account.exists()) text.append("\n\n• ").append(browser.getString(R.string.stop_account, account.name()));
        text.append("\n• ").append(browser.getString(R.string.stop_later)).append("\n\n").append(browser.getString(R.string.stop_forever));
        if (account.exists()) text.append(' ').append(browser.getString(account.hasBackup() ? R.string.stop_backup : R.string.stop_no_backup));
        text.append("\n\n").append(browser.getString(R.string.stop_keeps));
        TextView words = ui.text(text, 15, R.color.ink);
        words.setLineSpacing(ui.dp(3), 1);
        content.addView(words, Ui.wide(Ui.WRAP));
        CheckBox agree = new CheckBox(browser);
        agree.setText(R.string.stop_agree);
        agree.setTextSize(15);
        agree.setTextColor(ui.color(R.color.ink));
        LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
        params.topMargin = ui.dp(14);
        content.addView(agree, params);
        ScrollView scroll = new ScrollView(browser);
        scroll.addView(content);
        AlertDialog dialog = new AlertDialog.Builder(browser)
            .setTitle(R.string.stop_title)
            .setView(scroll)
            .setPositiveButton(R.string.stop_yes, (d, w) -> {
                if (!account.delete()) {
                    browser.toast(R.string.stop_failed);
                    return;
                }
                browser.offered = null;
                set(browser, false);
                then.run();
            })
            .setNegativeButton(R.string.stop_cancel, null)
            .setOnDismissListener(d -> {
                // Whoever has not answered yet is asked again.
                if (!asked(browser.session.store) && !browser.isFinishing() && !browser.isDestroyed()) ask(browser, then);
            })
            .create();
        dialog.show();
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);
        agree.setOnCheckedChangeListener((box, on) -> dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(on));
    }
}
