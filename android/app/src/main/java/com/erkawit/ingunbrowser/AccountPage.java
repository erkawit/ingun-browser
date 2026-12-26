package com.erkawit.ingunbrowser;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipDescription;
import android.content.ClipboardManager;
import android.content.Intent;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.os.PersistableBundle;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.function.Consumer;
import org.json.JSONObject;

/** The account's page and the questions about passwords. */
final class AccountPage {
    private static final long CLIPBOARD_TIME = 30_000;
    private static final String CLIP = "IngUn";

    private final BrowserActivity browser;
    private final Account account;
    private final Ui ui;

    AccountPage(BrowserActivity browser, Ui ui) {
        this.browser = browser;
        this.ui = ui;
        account = browser.session.account;
    }

    void show() {
        LinearLayout content = browser.openPage(R.string.account, null);
        browser.keepSecret(true);
        content.setPadding(0, 0, 0, ui.dp(24));
        if (!account.exists()) showStart(content);
        else if (account.open() == null) showLocked(content);
        else if (account.code != null) showCode(content);
        else showEntries(content);
    }

    // ---- Small parts ----

    private void note(LinearLayout parent, String text) {
        TextView view = ui.text(text, 14.5f, R.color.dim);
        view.setLineSpacing(ui.dp(3), 1);
        view.setPadding(ui.dp(20), ui.dp(8), ui.dp(20), ui.dp(8));
        parent.addView(view, Ui.wide(Ui.WRAP));
    }

    private EditText field(LinearLayout parent, int hint, boolean secret) {
        EditText field = new EditText(browser);
        field.setHint(hint);
        field.setSingleLine();
        field.setTextSize(16);
        field.setTextColor(ui.color(R.color.ink));
        field.setHintTextColor(ui.color(R.color.dim));
        field.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS | (secret ? InputType.TYPE_TEXT_VARIATION_PASSWORD : 0));
        // Password fields would otherwise show their hint in another font.
        field.setTypeface(android.graphics.Typeface.DEFAULT);
        field.setImeOptions(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        field.setImportantForAutofill(android.view.View.IMPORTANT_FOR_AUTOFILL_NO);
        LinearLayout.LayoutParams params = Ui.wide(ui.dp(50));
        params.setMargins(ui.dp(20), ui.dp(4), ui.dp(20), ui.dp(4));
        parent.addView(field, params);
        return field;
    }

    private void button(LinearLayout parent, int text, Runnable run) {
        TextView button = ui.text(browser.getString(text), 15.5f, R.color.card);
        button.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        button.setGravity(android.view.Gravity.CENTER);
        button.setBackground(ui.ripple(ui.rounded(ui.color(R.color.accent), 14)));
        button.setOnClickListener(v -> run.run());
        LinearLayout.LayoutParams params = Ui.wide(ui.dp(48));
        params.setMargins(ui.dp(20), ui.dp(10), ui.dp(20), ui.dp(6));
        parent.addView(button, params);
    }

    private void result(int error) {
        if (error != 0) browser.toast(error);
        // The user may have gone somewhere else in the meantime.
        if (browser.keepsSecret()) show();
        else browser.accountChanged();
    }

    private static String text(EditText field) {
        return field.getText().toString();
    }

    private boolean goodPassword(EditText password, EditText again) {
        if (text(password).codePointCount(0, password.length()) < Account.SHORTEST_PASSWORD) browser.toast(R.string.account_short);
        else if (!text(password).equals(text(again))) browser.toast(R.string.account_differ);
        else return true;
        return false;
    }

    /** A dialog with fields that stays out of screenshots. */
    private void form(String title, LinearLayout fields, int yes, Runnable run) {
        fields.setPadding(0, ui.dp(8), 0, 0);
        secure(new AlertDialog.Builder(browser).setTitle(title).setView(fields).setPositiveButton(yes, (d, w) -> run.run()).setNegativeButton(R.string.cancel, null).create());
    }

    private static void secure(AlertDialog dialog) {
        dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        dialog.show();
    }

    // ---- Without an account ----

    private void showStart(LinearLayout content) {
        if (!Consent.given(browser.session.store)) {
            note(content, browser.getString(R.string.consent_first));
            button(content, R.string.consent_yes, () -> Consent.ask(browser, this::show));
            return;
        }
        note(content, browser.getString(R.string.account_lead));
        EditText name = field(content, R.string.account_name, false);
        EditText password = field(content, R.string.account_password, true);
        EditText again = field(content, R.string.account_again, true);
        note(content, browser.getString(R.string.account_password_note));
        button(content, R.string.account_create, () -> {
            if (!goodPassword(password, again)) return;
            browser.toast(R.string.account_working);
            account.create(text(name).trim().isEmpty() ? "IngUn" : text(name).trim(), text(password), error -> {
                browser.watchLogins();
                result(error);
            });
        });
        browser.setting(content, browser.getString(R.string.account_restore), browser.getString(R.string.account_restore_note), v -> browser.pickFile(this::restore));
    }

    void restore(String file) {
        LinearLayout fields = ui.column();
        EditText secret = field(fields, R.string.account_password_or_code, true);
        form(browser.getString(R.string.account_restore), fields, R.string.account_restore_yes, () -> {
            browser.toast(R.string.account_working);
            account.restore(file, slot(text(secret)), text(secret), error -> {
                if (error == 0) {
                    browser.session.applySettings();
                    browser.watchLogins();
                    browser.toast(R.string.account_restored);
                }
                result(error);
            });
        });
    }

    /** A recovery code has a form of its own, so one field is enough for both. */
    private static String slot(String secret) {
        return Vault.plainCode(secret).length() == 32 && secret.trim().matches("(?i)([0-9a-z]{4}[- ]?){8}") ? Vault.RECOVERY : Vault.PASSWORD;
    }

    // ---- Locked ----

    private void showLocked(LinearLayout content) {
        note(content, account.name());
        EditText secret = field(content, R.string.account_password_or_code, true);
        Runnable open = () -> unlock(text(secret), this::result);
        secret.setOnEditorActionListener((v, action, event) -> {
            open.run();
            return true;
        });
        button(content, R.string.account_unlock, open);
        if (account.hasDevice()) {
            browser.setting(content, browser.getString(R.string.account_finger), null, v -> {
                if (!fingerprint(this::result)) browser.toast(R.string.account_finger_gone);
            });
        }
        browser.setting(content, browser.getString(R.string.account_delete), browser.getString(R.string.account_delete_note), v -> askDelete());
    }

    private void unlock(String secret, Consumer<Integer> done) {
        if (secret.isEmpty()) return;
        browser.toast(R.string.account_working);
        account.unlock(slot(secret), secret, done);
    }

    private boolean fingerprint(Consumer<Integer> done) {
        return account.hasDevice() && Fingerprint.read(browser, browser.session.store.settings, secret -> account.unlock(Vault.DEVICE, secret, done));
    }

    /** Opens the account, asking for the password if needed, and then goes on. */
    private void withOpen(Consumer<Vault.Open> then) {
        if (account.open() != null) {
            account.touch();
            then.accept(account.open());
            return;
        }
        Consumer<Integer> done = error -> {
            if (error != 0) browser.toast(error);
            browser.accountChanged();
            if (account.open() != null) then.accept(account.open());
        };
        if (fingerprint(done)) return;
        LinearLayout fields = ui.column();
        EditText secret = field(fields, R.string.account_password_or_code, true);
        form(browser.getString(R.string.account_unlock), fields, R.string.account_unlock, () -> unlock(text(secret), done));
    }

    private void askDelete() {
        new AlertDialog.Builder(browser)
            .setTitle(R.string.account_delete)
            .setMessage(R.string.account_delete_note)
            .setNegativeButton(R.string.cancel, null)
            .setPositiveButton(R.string.account_delete_yes, (d, w) -> {
                account.delete();
                show();
            })
            .show();
    }

    // ---- The recovery code ----

    private void showCode(LinearLayout content) {
        note(content, browser.getString(R.string.account_code_lead));
        TextView code = ui.text(new StringBuilder(account.code).insert(20, "\n"), 20, R.color.ink);
        code.setTypeface(android.graphics.Typeface.MONOSPACE);
        code.setPadding(ui.dp(20), ui.dp(12), ui.dp(20), ui.dp(12));
        content.addView(code, Ui.wide(Ui.WRAP));
        browser.setting(content, browser.getString(R.string.copy), null, v -> copy(account.code));
        EditText last = field(content, R.string.account_code_check, false);
        button(content, R.string.account_confirm, () -> {
            String known = Vault.plainCode(account.code == null ? "" : account.code);
            if (known.isEmpty() || !Vault.plainCode(text(last)).equals(known.substring(known.length() - 4))) {
                browser.toast(R.string.account_code_wrong);
                return;
            }
            account.code = null;
            show();
        });
    }

    // ---- The open account ----

    private void showEntries(LinearLayout content) {
        account.touch();
        Vault.Open open = account.open();
        boolean noBackup = browser.session.store.text("backup", "").isEmpty();
        if (noBackup || account.backupFailed) {
            browser.setting(content, browser.getString(R.string.account_backup),
                browser.getString(noBackup ? R.string.account_backup_none : R.string.account_backup_failed), v -> chooseBackup());
        }
        EditText search = field(content, R.string.account_search, false);
        LinearLayout rows = ui.column();
        content.addView(rows, Ui.wide(Ui.WRAP));
        search.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {}

            @Override
            public void afterTextChanged(Editable s) {
                fill(rows, open, s.toString());
            }
        });
        fill(rows, open, "");
        browser.setting(content, browser.getString(R.string.account_add), null, v -> edit(null, "login"));
        browser.setting(content, browser.getString(R.string.account_add_key), null, v -> edit(null, "key"));
        browser.setting(content, browser.getString(R.string.import_data), browser.getString(R.string.import_note), v -> browser.pickFile(browser::importFile));
        if (!noBackup && !account.backupFailed) {
            browser.setting(content, browser.getString(R.string.account_backup), browser.getString(R.string.account_backup_on), v -> chooseBackup());
        }
        if (account.hasDevice()) {
            browser.setting(content, browser.getString(R.string.account_finger_off), null, v -> {
                account.removeDevice();
                show();
            });
        } else if (Fingerprint.available(browser)) {
            browser.setting(content, browser.getString(R.string.account_finger), null, v -> Fingerprint.create(browser, browser.session.store.settings,
                secret -> account.change(Vault.DEVICE, secret, null, null, this::result)));
        }
        browser.setting(content, browser.getString(R.string.account_change), null, v -> changePassword());
        browser.setting(content, browser.getString(R.string.account_new_code), browser.getString(R.string.account_new_code_note), v -> newCode());
        for (int i = 0; i < open.never().length(); i++) {
            int index = i;
            browser.setting(content, open.never().optString(i), browser.getString(R.string.account_never_note), v -> {
                open.never().remove(index);
                save(open);
                show();
            });
        }
        browser.setting(content, browser.getString(R.string.account_lock), null, v -> {
            account.lock();
            show();
        });
        browser.setting(content, browser.getString(R.string.account_delete), browser.getString(R.string.account_delete_note), v -> askDelete());
    }

    private void fill(LinearLayout rows, Vault.Open open, String query) {
        rows.removeAllViews();
        String wanted = query.trim().toLowerCase(Locale.ROOT);
        for (int i = 0; i < open.entries().length(); i++) {
            JSONObject entry = open.entries().optJSONObject(i);
            String all = entry.optString("site") + " " + entry.optString("user") + " " + entry.optString("note");
            if (!all.toLowerCase(Locale.ROOT).contains(wanted)) continue;
            browser.setting(rows, entry.optString("site").replaceFirst("^https?://(www\\.)?", ""), entry.optString("user"), v -> showEntry(open, entry));
        }
        if (rows.getChildCount() == 0) note(rows, browser.getString(R.string.account_empty));
    }

    private void showEntry(Vault.Open open, JSONObject entry) {
        account.touch();
        boolean login = entry.optString("kind").equals("login");
        List<String> names = new ArrayList<>();
        List<Runnable> runs = new ArrayList<>();
        names.add(browser.getString(login ? R.string.account_copy_password : R.string.account_copy_key));
        runs.add(() -> copy(entry.optString("secret")));
        names.add(browser.getString(R.string.account_reveal));
        runs.add(() -> secure(new AlertDialog.Builder(browser).setTitle(entry.optString("site"))
            .setMessage(entry.optString("secret") + (entry.optString("note").isEmpty() ? "" : "\n\n" + entry.optString("note")))
            .setPositiveButton(R.string.close, null).create()));
        if (!entry.optString("user").isEmpty()) {
            names.add(browser.getString(R.string.account_copy_user));
            runs.add(() -> clipboard().setPrimaryClip(ClipData.newPlainText(null, entry.optString("user"))));
        }
        if (login) {
            names.add(browser.getString(R.string.open_new_tab));
            runs.add(() -> browser.openTab(entry.optString("site")));
        }
        names.add(browser.getString(R.string.account_edit));
        runs.add(() -> edit(entry, entry.optString("kind")));
        names.add(browser.getString(R.string.account_remove));
        runs.add(() -> new AlertDialog.Builder(browser).setTitle(R.string.account_remove).setMessage(entry.optString("site") + "\n" + entry.optString("user"))
            .setNegativeButton(R.string.cancel, null)
            .setPositiveButton(R.string.account_remove, (d, w) -> {
                open.remove(entry.optLong("id"));
                save(open);
                show();
            }).show());
        secure(new AlertDialog.Builder(browser).setTitle(entry.optString("site")).setItems(names.toArray(new String[0]), (d, which) -> runs.get(which).run()).create());
    }

    private void edit(JSONObject old, String kind) {
        boolean login = kind.equals("login");
        LinearLayout fields = ui.column();
        EditText site = field(fields, login ? R.string.account_site : R.string.account_key_name, false);
        EditText user = field(fields, R.string.account_user, false);
        EditText secret = field(fields, old != null ? R.string.account_keep : login ? R.string.password : R.string.account_key, true);
        EditText note = field(fields, R.string.account_note, false);
        if (old != null) {
            site.setText(old.optString("site"));
            user.setText(old.optString("user"));
            note.setText(old.optString("note"));
        }
        form(browser.getString(old != null ? R.string.account_edit : login ? R.string.account_add : R.string.account_add_key), fields, R.string.save, () -> {
            Vault.Open open = account.open();
            if (open == null) {
                show();
                return;
            }
            String where = text(site).trim();
            if (login) where = Vault.origin(where.contains("://") ? where : "https://" + where);
            String value = text(secret).isEmpty() && old != null ? old.optString("secret") : text(secret);
            if (where == null || where.isEmpty()) {
                browser.toast(R.string.account_bad_site);
            } else if (value.isEmpty()) {
                browser.toast(R.string.account_bad_secret);
            } else {
                JSONObject entry = Vault.entry(kind, where, text(user), value, text(note));
                if (old != null) Vault.set(entry, "id", old.optLong("id"));
                open.put(entry);
                save(open);
                show();
            }
        });
    }

    private void changePassword() {
        LinearLayout fields = ui.column();
        EditText old = field(fields, R.string.account_password_or_code, true);
        EditText password = field(fields, R.string.account_new_password, true);
        EditText again = field(fields, R.string.account_again, true);
        form(browser.getString(R.string.account_change), fields, R.string.save, () -> {
            if (!goodPassword(password, again)) return;
            browser.toast(R.string.account_working);
            account.change(Vault.PASSWORD, text(password), slot(text(old)), text(old), error -> {
                if (error == 0) browser.toast(R.string.account_changed);
                result(error);
            });
        });
    }

    private void newCode() {
        LinearLayout fields = ui.column();
        EditText password = field(fields, R.string.account_password, true);
        form(browser.getString(R.string.account_new_code), fields, R.string.account_confirm, () -> {
            browser.toast(R.string.account_working);
            account.change(Vault.RECOVERY, Vault.newCode(), Vault.PASSWORD, text(password), this::result);
        });
    }

    private void chooseBackup() {
        Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/octet-stream")
            .putExtra(Intent.EXTRA_TITLE, "IngUn " + account.name().replaceAll("[\\p{Cntrl}/\\\\:*?\"<>|]", "_") + ".ingun");
        browser.chooseFiles(intent, uris -> {
            if (uris == null || uris.length == 0) return;
            Uri uri = uris[0];
            try {
                browser.getContentResolver().takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            } catch (SecurityException e) {
                // Some providers only allow writing until the app restarts. The page then says that the backup failed.
                android.util.Log.w("IngUn", "no lasting permission", e);
            }
            browser.session.store.settings.edit().putString("backup", uri.toString()).apply();
            account.backupFailed = false;
            account.backupSoon();
            account.backup();
            show();
        });
    }

    private void save(Vault.Open open) {
        if (!account.save(open)) browser.toast(R.string.account_failed);
        browser.accountChanged();
    }

    // ---- Clipboard ----

    private ClipboardManager clipboard() {
        return browser.getSystemService(ClipboardManager.class);
    }

    /** Copies a secret, keeps it out of the keyboard's previews and removes it after a moment. */
    private void copy(String secret) {
        ClipData clip = ClipData.newPlainText(CLIP, secret);
        PersistableBundle extras = new PersistableBundle();
        extras.putBoolean("android.content.extra.IS_SENSITIVE", true);
        clip.getDescription().setExtras(extras);
        ClipboardManager clipboard = clipboard();
        clipboard.setPrimaryClip(clip);
        browser.toast(R.string.account_copied);
        new Handler(Looper.getMainLooper()).postDelayed(() -> {
            // While another app is in front, Android does not say what the clipboard holds.
            ClipDescription now = clipboard.getPrimaryClipDescription();
            if (now != null && !CLIP.contentEquals(now.getLabel() == null ? "" : now.getLabel())) return;
            if (android.os.Build.VERSION.SDK_INT >= 28) clipboard.clearPrimaryClip();
            else clipboard.setPrimaryClip(ClipData.newPlainText(null, ""));
        }, CLIPBOARD_TIME);
    }

    // ---- Logins in pages ----

    /** Fills in a login after the user tapped the key button. */
    void fillIn(Tab tab) {
        withOpen(open -> {
            if (tab.view == null) return;
            String origin = Vault.origin(tab.view.getUrl() == null ? "" : tab.view.getUrl());
            List<JSONObject> logins = open.logins(origin);
            if (logins.isEmpty()) {
                browser.toast(R.string.account_none);
            } else if (logins.size() == 1) {
                type(tab, origin, logins.get(0));
            } else {
                String[] names = new String[logins.size()];
                for (int i = 0; i < names.length; i++) names[i] = logins.get(i).optString("user");
                new AlertDialog.Builder(browser).setTitle(R.string.account_which).setItems(names, (d, which) -> type(tab, origin, logins.get(which))).show();
            }
        });
    }

    /** The script checks the origin again, in case the page changed in the meantime. */
    private void type(Tab tab, String origin, JSONObject login) {
        if (tab.view == null) return;
        tab.view.evaluateJavascript("(" + browser.session.fillScript + ")(" + JSONObject.quote(origin) + "," + JSONObject.quote(login.optString("user")) + ","
            + JSONObject.quote(login.optString("secret")) + ")", null);
    }

    /** Asks whether to keep a login that the user has just typed. */
    void offer(JSONObject login) {
        String site = login.optString("site");
        Vault.Open open = account.open();
        boolean known = false;
        if (open != null) for (JSONObject old : open.logins(site)) known |= old.optString("user").equals(login.optString("user"));
        secure(new AlertDialog.Builder(browser)
            .setTitle(browser.getString(known ? R.string.account_ask_update : R.string.account_ask_save, Address.host(site)))
            .setMessage(login.optString("user"))
            .setPositiveButton(R.string.save, (d, w) -> withOpen(contents -> {
                contents.put(login);
                save(contents);
                browser.toast(R.string.account_saved);
            }))
            .setNegativeButton(R.string.account_not_now, null)
            .setNeutralButton(R.string.account_never, (d, w) -> withOpen(contents -> {
                contents.never().put(site);
                save(contents);
            }))
            .create());
    }
}
