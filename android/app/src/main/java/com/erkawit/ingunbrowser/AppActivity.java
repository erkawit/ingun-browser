package com.erkawit.ingunbrowser;

import android.app.ActivityManager;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import android.graphics.drawable.AdaptiveIconDrawable;
import android.graphics.drawable.BitmapDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.Gravity;
import android.view.Menu;
import android.view.View;
import android.view.WindowInsetsController;
import android.webkit.WebBackForwardList;
import android.widget.ImageButton;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.PopupMenu;
import android.widget.TextView;

/**
 * A website from the home screen in a window of its own: no toolbar, its own name and icon in the recent apps.
 * Logins, settings and the block list are those of the browser. The address is shown as soon as the window leaves the site.
 */
public final class AppActivity extends BrowserActivity {
    static final String NAME = "name";
    private String start;
    private ImageButton leave;
    private View splash;
    private View failure;
    private Integer color;

    @Override
    Session openSession() {
        return getLastNonConfigurationInstance() instanceof Session kept ? kept : Session.get(this).window();
    }

    /** Keeps the page when the theme or the language changes. */
    @Override
    public Object onRetainNonConfigurationInstance() {
        return session;
    }

    @Override
    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        if (session.active != null && Address.isWeb(session.active.url)) state.putString("url", session.active.url);
    }

    @Override
    void begin(Bundle state) {
        start = getIntent().getDataString();
        if (!Address.isWeb(start)) {
            finish();
            return;
        }
        String name = getIntent().getStringExtra(NAME);
        if (name == null) name = Address.host(start);
        Bitmap icon = BitmapFactory.decodeFile(WebApp.picture(this, start).getPath());
        describe(name, icon);
        if (session.active == null) {
            session.active = addTab(state == null ? start : state.getString("url", start), false, null);
            showSplash(name, icon);
        }
        show(session.active);
    }

    /** The icon was pressed while the app was open. It stays where it was. */
    @Override
    boolean open(Intent intent) {
        return true;
    }

    @SuppressWarnings("deprecation")
    private void describe(String name, Bitmap icon) {
        setTitle(name);
        setTaskDescription(new ActivityManager.TaskDescription(name, icon));
    }

    @Override
    void leaveSite(Tab tab) {
        finish();
    }

    // ---- Layout ----

    @Override
    void build() {
        super.build();
        findViewById(R.id.tabs).setVisibility(View.GONE);
        address.setFocusable(false);
        leave = ui.button(R.drawable.ic_close, R.string.app_return, v -> comeBack());
        bar.addView(leave, 0);
    }

    private void showSplash(String name, Bitmap icon) {
        LinearLayout view = ui.column();
        view.setGravity(Gravity.CENTER);
        view.setBackgroundColor(ui.color(R.color.page));
        if (icon != null) {
            ImageView picture = new ImageView(this);
            picture.setImageDrawable(new AdaptiveIconDrawable(new BitmapDrawable(getResources(), icon), null));
            view.addView(picture, new LinearLayout.LayoutParams(ui.dp(96), ui.dp(96)));
        }
        TextView label = ui.text(name, 18, R.color.ink);
        label.setPadding(ui.dp(24), ui.dp(18), ui.dp(24), 0);
        view.addView(label, new LinearLayout.LayoutParams(Ui.WRAP, Ui.WRAP));
        splash = view;
        root.addView(view, Ui.cover());
    }

    private void hideSplash() {
        if (splash == null) return;
        root.removeView(splash);
        splash = null;
    }

    boolean outside() {
        Tab tab = session.active;
        return tab.opener != null || !WebApp.inside(start, tab.url);
    }

    @Override
    void refresh() {
        super.refresh();
        Tab tab = session.active;
        if (tab.view == null) hideSplash();
        boolean outside = outside();
        // A login page of the app gets the bar for its key button.
        boolean tools = outside || key.getVisibility() == View.VISIBLE;
        leave.setVisibility(outside ? View.VISIBLE : View.GONE);
        if (!panelOpen()) bar.setVisibility(tools ? View.VISIBLE : View.GONE);
        if (tools || panelOpen()) return;
        progress.setVisibility(View.GONE);
        if (color == null) return;
        column.setBackgroundColor(color);
        if (Build.VERSION.SDK_INT >= 30) {
            int light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            getWindow().getInsetsController().setSystemBarsAppearance(Color.luminance(color) > 0.4f ? light : 0, light);
        }
    }

    @Override
    void showMenu(View anchor) {
        Tab tab = session.active;
        if (tab.view == null) return;
        PopupMenu popup = new PopupMenu(this, anchor, Gravity.END);
        Menu menu = popup.getMenu();
        if (tab.view.canGoForward()) add(menu, R.string.forward, () -> tab.view.goForward());
        add(menu, R.string.reload, () -> tab.view.reload());
        if (Address.isWeb(tab.url)) {
            add(menu, R.string.share, () -> share(tab.url));
            add(menu, R.string.app_browser, () -> openTab(tab.url));
        }
        add(menu, R.string.find, this::openFind);
        popup.show();
    }

    // ---- Pages ----

    @Override
    void started(Tab tab) {
        if (tab == session.active) hideFailure();
    }

    @Override
    void visible(Tab tab) {
        hideSplash();
        if (tab.view == null || !WebApp.inside(start, tab.url)) return;
        // Drawing turns every way to write a color into one.
        tab.view.evaluateJavascript("(()=>{const e=[...document.querySelectorAll('meta[name=theme-color]')].find(e=>!e.media||matchMedia(e.media).matches);"
            + "if(!e)return'';const c=document.createElement('canvas').getContext('2d');c.fillStyle='#010203';c.fillStyle=e.content;return c.fillStyle})()", answer -> {
            String text = answer == null ? "" : answer.replace("\"", "");
            color = text.matches("#[0-9a-f]{6}") && !text.equals("#010203") ? Color.parseColor(text) : null;
            if (!isDestroyed()) changed(tab);
        });
    }

    @Override
    void failed(Tab tab) {
        hideSplash();
        if (tab != session.active || tab.view == null) return;
        hideFailure();
        LinearLayout view = ui.column();
        view.setGravity(Gravity.CENTER);
        view.setClickable(true);
        view.setBackgroundColor(ui.color(R.color.page));
        TextView note = ui.text(getString(R.string.app_offline, Address.host(tab.url)), 16, R.color.ink);
        note.setGravity(Gravity.CENTER);
        note.setPadding(ui.dp(32), 0, ui.dp(32), ui.dp(8));
        view.addView(note, Ui.wide(Ui.WRAP));
        view.addView(action(R.string.reload, v -> {
            hideFailure();
            tab.view.reload();
        }), new LinearLayout.LayoutParams(Ui.WRAP, Ui.WRAP));
        failure = view;
        page.addView(view, Ui.cover());
    }

    private void hideFailure() {
        if (failure != null) page.removeView(failure);
        failure = null;
    }

    /** From another site back to the last page of the app. */
    void comeBack() {
        Tab tab = session.active;
        if (tab.opener != null) {
            close(tab);
            return;
        }
        if (tab.view == null) {
            tab.url = start;
            tab.state = null;
            show(tab);
            return;
        }
        WebBackForwardList list = tab.view.copyBackForwardList();
        for (int i = list.getCurrentIndex() - 1; i >= 0; i--) {
            if (WebApp.inside(start, list.getItemAtIndex(i).getUrl())) {
                String url = tab.url;
                tab.view.goBackOrForward(i - list.getCurrentIndex());
                // The engine does not always go back over pages that a script opened.
                root.postDelayed(() -> {
                    if (tab == session.active && tab.view != null && tab.url.equals(url)) tab.view.loadUrl(start);
                }, 1000);
                return;
            }
        }
        tab.view.loadUrl(start);
    }

    /** Tabs belong to the browser. */
    @Override
    void openTab(String url) {
        startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url), this, BrowserActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
    }

    @Override
    boolean hasTabs() {
        return false;
    }
}
