package com.erkawit.ingunbrowser;

import android.Manifest;
import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.AlertDialog;
import android.app.SearchManager;
import android.app.role.RoleManager;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.content.res.ColorStateList;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.print.PrintAttributes;
import android.print.PrintManager;
import android.provider.Settings;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.util.Log;
import android.view.Gravity;
import android.view.HapticFeedbackConstants;
import android.view.KeyEvent;
import android.view.Menu;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.webkit.CookieManager;
import android.webkit.URLUtil;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebStorage;
import android.webkit.WebView;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.GridLayout;
import android.widget.ImageButton;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.PopupMenu;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import android.window.OnBackInvokedDispatcher;
import androidx.webkit.ProfileStore;
import androidx.webkit.WebSettingsCompat;
import androidx.webkit.WebViewCompat;
import androidx.webkit.WebViewFeature;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.function.BiConsumer;
import java.util.function.Consumer;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** The browser window: toolbar, page and the panels that cover them. */
public class BrowserActivity extends Activity {
    private static final int FILES = 1;
    private static final int PERMISSIONS = 2;
    private static final int ROLE = 3;
    /** What waits for an answer of another app, by the number of the request. It outlives the window. */
    private static final Map<Integer, BiConsumer<BrowserActivity, Intent>> ANSWERS = new HashMap<>();
    private static int nextAnswer = 100;

    Session session;
    Ui ui;
    private final Handler handler = new Handler(Looper.getMainLooper());

    FrameLayout root;
    LinearLayout column;
    LinearLayout bar;
    private LinearLayout field;
    private ImageView lock;
    EditText address;
    private TextView count;
    private ImageButton more;
    ImageButton key;
    ImageButton home;
    ImageButton reload;
    /** Is there while a new version of the app waits. */
    private ImageButton renew;
    ProgressBar progress;
    FrameLayout page;
    private LinearLayout findBar;
    /** Suggestions, tabs, history or settings, whichever covers the page. */
    private View panel;
    private Runnable onPanelClosed;
    private View fullscreen;
    private WebChromeClient.CustomViewCallback fullscreenDone;

    private ValueCallback<Uri[]> files;
    private Consumer<Boolean> permission;
    private boolean refreshing;
    /** Something secret is on the screen, so it stays out of screenshots and the recent apps list. */
    private boolean secretPage;
    private AccountPage account;

    // ---- Life cycle ----

    @Override
    protected void attachBaseContext(Context base) {
        Ui.applyTheme(this, base);
        super.attachBaseContext(base);
    }

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        session = openSession();
        ui = new Ui(this);
        account = new AccountPage(this, ui);
        build();
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::back);
        }
        begin(state);
    }

    Session openSession() {
        return Session.get(this);
    }

    /** Shows the first page. */
    void begin(Bundle state) {
        boolean handled = state == null && open(getIntent());
        if (!handled) {
            if (session.active == null) session.active = session.tabs.isEmpty() ? addTab("", false, null) : session.tabs.get(0);
            show(session.active);
        }
        if (!Consent.asked(session.store)) Consent.ask(this, () -> Updates.get(this).greet());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        open(intent);
    }

    boolean open(Intent intent) {
        String text = null;
        if (Handoff.WISH.equals(intent.getAction())) {
            if (Handoff.installed(this) && !session.store.text(Handoff.SETTING, "").equals("always")) Handoff.ask(this, answer -> {});
            return false;
        }
        if (Intent.ACTION_VIEW.equals(intent.getAction())) {
            text = intent.getDataString();
            if (!Address.isWeb(text)) return false;
        } else if (Intent.ACTION_WEB_SEARCH.equals(intent.getAction())) {
            text = intent.getStringExtra(SearchManager.QUERY);
        } else if (Intent.ACTION_SEND.equals(intent.getAction())) {
            text = intent.getStringExtra(Intent.EXTRA_TEXT);
        }
        if (text == null || text.trim().isEmpty()) return false;
        closePanel();
        show(addTab(Address.resolve(text, session.store.engine()), false, null));
        return true;
    }

    @Override
    protected void onStart() {
        super.onStart();
        Antivirus.refresh(this, session.crime, false);
        if (hasTabs()) Updates.get(this).attach(this);
        for (Tab tab : session.tabs) if (tab.view != null) tab.view.onResume();
    }

    @Override
    protected void onStop() {
        super.onStop();
        Updates.get(this).detach(this);
        session.save();
        session.account.backup();
        CookieManager.getInstance().flush();
        for (Tab tab : session.tabs) if (tab.view != null) tab.view.onPause();
    }

    @Override
    protected void onDestroy() {
        // Views belong to this activity. The tabs stay in the session and wake in the next one.
        for (Tab tab : session.tabs) tab.sleep();
        Updates.get(this).leave(this);
        handler.removeCallbacksAndMessages(null);
        super.onDestroy();
    }

    @Override
    public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (level >= TRIM_MEMORY_BACKGROUND) {
            for (Tab tab : session.tabs) if (tab != session.active) tab.sleep();
        }
    }

    // ---- Layout ----

    void build() {
        root = new FrameLayout(this);
        column = ui.column();
        root.addView(column, Ui.cover());

        bar = ui.row();
        bar.setPadding(ui.dp(4), ui.dp(4), 0, ui.dp(4));
        home = ui.button(R.drawable.ic_home, R.string.home, v -> goHome());
        bar.addView(home, new LinearLayout.LayoutParams(ui.dp(42), ui.dp(48)));
        field = ui.row();
        lock = new ImageView(this);
        lock.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
        lock.setPadding(ui.dp(11), ui.dp(11), ui.dp(11), ui.dp(11));
        field.addView(lock, new LinearLayout.LayoutParams(ui.dp(42), ui.dp(42)));
        address = new EditText(this);
        address.setBackground(null);
        address.setPadding(0, 0, ui.dp(12), 0);
        address.setSingleLine();
        address.setTextSize(15);
        address.setHint(R.string.address);
        address.setSelectAllOnFocus(true);
        address.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        address.setOnEditorActionListener((v, action, event) -> {
            if (action != EditorInfo.IME_ACTION_GO && (event == null || event.getKeyCode() != KeyEvent.KEYCODE_ENTER || event.getAction() != KeyEvent.ACTION_DOWN)) return false;
            go(address.getText().toString());
            return true;
        });
        address.setOnFocusChangeListener((v, focused) -> {
            if (focused) {
                address.setText(session.active.url);
                address.selectAll();
                suggest();
            }
            refresh();
        });
        address.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {}

            @Override
            public void afterTextChanged(Editable s) {
                if (address.hasFocus()) suggest();
            }
        });
        field.addView(address, new LinearLayout.LayoutParams(0, Ui.MATCH, 1));
        key = ui.button(R.drawable.ic_key, R.string.account_fill, v -> account.fillIn(session.active));
        field.addView(key, new LinearLayout.LayoutParams(ui.dp(42), ui.dp(42)));
        reload = ui.button(R.drawable.ic_reload, R.string.reload, v -> reload());
        field.addView(reload, new LinearLayout.LayoutParams(ui.dp(42), ui.dp(42)));
        bar.addView(field, new LinearLayout.LayoutParams(0, ui.dp(42), 1));

        renew = ui.button(R.drawable.ic_download, R.string.update_new, v -> Updates.get(this).show());
        renew.setVisibility(View.GONE);
        bar.addView(renew, new LinearLayout.LayoutParams(ui.dp(42), ui.dp(48)));

        count = ui.text("1", 13, R.color.ink);
        count.setGravity(Gravity.CENTER);
        FrameLayout tabs = new FrameLayout(this);
        tabs.addView(count, new FrameLayout.LayoutParams(ui.dp(24), ui.dp(24), Gravity.CENTER));
        tabs.setBackground(ui.ripple(null));
        tabs.setOnClickListener(v -> showTabs());
        tabs.setOnLongClickListener(v -> {
            show(addTab("", session.active.isPrivate, null));
            return true;
        });
        tabs.setId(R.id.tabs);
        bar.addView(tabs, new LinearLayout.LayoutParams(ui.dp(46), ui.dp(48)));
        more = ui.button(R.drawable.ic_more, R.string.menu, this::showMenu);
        bar.addView(more, new LinearLayout.LayoutParams(ui.dp(42), ui.dp(48)));
        column.addView(bar, Ui.wide(Ui.WRAP));

        progress = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        progress.setProgressTintList(ColorStateList.valueOf(ui.color(R.color.accent)));
        progress.setProgressBackgroundTintList(ColorStateList.valueOf(0));
        if (Build.VERSION.SDK_INT >= 29) progress.setMinHeight(0);
        column.addView(progress, Ui.wide(ui.dp(2)));

        page = new FrameLayout(this);
        column.addView(page, Ui.rest());
        setContentView(root);
        root.setOnApplyWindowInsetsListener((v, insets) -> {
            if (fullscreen != null) {
                column.setPadding(0, 0, 0, 0);
            } else if (Build.VERSION.SDK_INT >= 30) {
                Insets i = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                column.setPadding(i.left, i.top, i.right, i.bottom);
            } else {
                column.setPadding(insets.getSystemWindowInsetLeft(), insets.getSystemWindowInsetTop(), insets.getSystemWindowInsetRight(), insets.getSystemWindowInsetBottom());
            }
            return Build.VERSION.SDK_INT >= 30 ? WindowInsets.CONSUMED : insets.consumeSystemWindowInsets();
        });
        if (Build.VERSION.SDK_INT >= 30) getWindow().setDecorFitsSystemWindows(false);
    }

    /** The main page of a tab starts to load, appears, or cannot be loaded. */
    void started(Tab tab) {}

    void visible(Tab tab) {}

    void failed(Tab tab) {}

    /** Called often while a page loads, so the toolbar is updated at most once per frame. */
    void changed(Tab tab) {
        if (tab != session.active || refreshing) return;
        refreshing = true;
        root.postOnAnimation(() -> {
            refreshing = false;
            refresh();
        });
    }

    void refresh() {
        Tab tab = session.active;
        boolean secret = tab.isPrivate;
        int ink = ui.color(secret ? R.color.private_ink : R.color.ink);
        int dim = ui.color(secret ? R.color.private_dim : R.color.dim);
        int back = ui.color(secret ? R.color.private_bar : R.color.bar);
        column.setBackgroundColor(back);
        bar.setBackgroundColor(back);
        page.setBackgroundColor(ui.color(R.color.page));
        field.setBackground(ui.rounded(ui.color(secret ? R.color.private_field : R.color.field), 12));
        address.setTextColor(ink);
        address.setHintTextColor(dim);
        address.setImeOptions(EditorInfo.IME_ACTION_GO | (secret ? EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING : 0));
        count.setTextColor(ink);
        count.setBackground(outline(ink));
        more.setImageTintList(ColorStateList.valueOf(ink));
        boolean night = ui.isDark();
        if (Build.VERSION.SDK_INT >= 30) {
            int light = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            getWindow().getInsetsController().setSystemBarsAppearance(night || secret ? 0 : light, light);
        }
        // Private tabs stay out of screenshots and the recent apps list.
        if (secret || secretPage) getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_SECURE);

        if (!address.hasFocus()) address.setText(tab.url.isEmpty() ? "" : Address.isWeb(tab.url) ? Address.host(tab.url) : tab.url);
        boolean plain = tab.url.startsWith("http://");
        lock.setImageResource(tab.url.isEmpty() ? R.drawable.ic_search : plain ? R.drawable.ic_warn : R.drawable.ic_lock);
        lock.setImageTintList(ColorStateList.valueOf(plain && !secret ? ui.color(R.color.warn) : dim));
        lock.setContentDescription(tab.url.isEmpty() ? null : getString(plain ? R.string.not_secure : R.string.secure));
        lock.setOnClickListener(tab.url.isEmpty() ? null : v -> toast(plain ? R.string.not_secure : R.string.secure));
        key.setImageTintList(ColorStateList.valueOf(ink));
        key.setVisibility(canFill(tab) && !address.hasFocus() ? View.VISIBLE : View.GONE);
        int open = session.tabs.size();
        count.setText(open > 99 ? "∞" : String.valueOf(open));
        ((View) count.getParent()).setContentDescription(getString(R.string.tabs_count, open));
        int loaded = tab.view == null ? 100 : tab.view.getProgress();
        progress.setProgress(loaded);
        progress.setVisibility(loaded < 100 ? View.VISIBLE : View.INVISIBLE);
        // While the address is typed, it gets all the room.
        boolean typing = address.hasFocus();
        home.setVisibility(hasTabs() && !typing ? View.VISIBLE : View.GONE);
        tool(home, ink, !tab.url.isEmpty());
        Updates updates = Updates.get(this);
        renew.setVisibility(hasTabs() && !typing && updates.release() != null ? View.VISIBLE : View.GONE);
        renew.setImageTintList(ColorStateList.valueOf(secret ? ink : ui.color(updates.isUrgent() ? R.color.warn : R.color.accent)));
        reload.setVisibility(typing ? View.GONE : View.VISIBLE);
        tool(reload, ink, !tab.url.isEmpty() && tab.crime == null);
        reload.setImageResource(loaded < 100 ? R.drawable.ic_close : R.drawable.ic_reload);
        String label = getString(loaded < 100 ? R.string.stop : R.string.reload);
        reload.setContentDescription(label);
        reload.setTooltipText(label);
        // The page's process ended while the tab was showing.
        if (tab.view == null && !tab.url.isEmpty() && page.getChildCount() == 0) showCrash();
    }

    private static void tool(ImageButton button, int color, boolean on) {
        button.setImageTintList(ColorStateList.valueOf(color));
        button.setEnabled(on);
        button.setAlpha(on ? 1 : 0.32f);
    }

    private boolean canFill(Tab tab) {
        if (tab.view == null || !session.account.exists()) return false;
        Vault.Open open = session.account.open();
        return tab.hasLogin || (open != null && !open.logins(Vault.origin(tab.url)).isEmpty());
    }

    private android.graphics.drawable.GradientDrawable outline(int color) {
        android.graphics.drawable.GradientDrawable shape = ui.rounded(0, 7);
        shape.setStroke(ui.dp(1.6f), color);
        return shape;
    }

    // ---- Tabs ----

    Tab addTab(String url, boolean isPrivate, Tab opener) {
        Tab tab = new Tab(url, isPrivate);
        tab.opener = opener;
        session.tabs.add(opener == null ? session.tabs.size() : session.tabs.indexOf(opener) + 1, tab);
        return tab;
    }

    void show(Tab tab) {
        closeFind();
        leaveFullscreen();
        if (session.active != null) session.active.used = SystemClock.elapsedRealtime();
        session.active = tab;
        tab.used = SystemClock.elapsedRealtime();
        page.removeAllViews();
        if (tab.url.isEmpty()) {
            page.addView(startPage(tab), Ui.cover());
        } else {
            wake(tab);
            if (tab.view.getParent() instanceof FrameLayout parent) parent.removeView(tab.view);
            page.addView(tab.view, Ui.cover());
            tab.view.requestFocus();
            if (tab.crime != null) showWarning(tab);
        }
        refresh();
        limitAwake();
    }

    /** Gives the tab a web view and, if it slept, its history and scroll position. */
    void wake(Tab tab) {
        if (tab.view != null) return;
        WebView view = new WebView(this);
        if (tab.isPrivate) WebViewCompat.setProfile(view, Session.PRIVATE_PROFILE);
        tab.view = view;
        configure(tab);
        if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) WebViewCompat.addDocumentStartJavaScript(view, session.gamblingScript(), Set.of("*"));
        if (session.account.exists()) watchLogins(tab);
        if (Handoff.offered(this)) watchMedia(tab);
        if (tab.state != null && view.restoreState(tab.state) != null) {
            tab.state = null;
        } else if (!tab.url.equals("about:blank")) {
            view.loadUrl(tab.url);
        }
    }

    private void configure(Tab tab) {
        WebView view = tab.view;
        WebSettings settings = view.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setSupportMultipleWindows(true);
        settings.setUseWideViewPort(true);
        settings.setLoadWithOverviewMode(true);
        settings.setBuiltInZoomControls(true);
        settings.setDisplayZoomControls(false);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setUserAgentString(agent(tab.desktop));
        if (WebViewFeature.isFeatureSupported(WebViewFeature.ALGORITHMIC_DARKENING)) {
            WebSettingsCompat.setAlgorithmicDarkeningAllowed(settings, session.store.on("dark_pages", false));
        }
        if (WebViewFeature.isFeatureSupported(WebViewFeature.PAYMENT_REQUEST)) WebSettingsCompat.setPaymentRequestEnabled(settings, true);
        view.setWebViewClient(new WebHooks.Client(this, tab));
        view.setWebChromeClient(new WebHooks.Chrome(this, tab));
        view.setDownloadListener((url, agent, disposition, type, length) -> {
            Runnable save = () -> download(tab, url, agent, disposition, type, length);
            boolean attachment = disposition != null && disposition.toLowerCase(java.util.Locale.ROOT).startsWith("attachment");
            if ("application/pdf".equals(type) && !attachment && Address.isWeb(url)) Downloads.openPdf(this, view, cookies(tab), url, agent, tab.isPrivate, save);
            else save.run();
            // A new tab that only started a download has nothing to show.
            if (tab.opener != null && session.active == tab && view.copyBackForwardList().getSize() == 0 && !url.startsWith("blob:")) close(tab);
        });
        view.setOnLongClickListener(v -> longPress(tab));
        // With an account, two password managers would ask about the same login.
        boolean autofill = !tab.isPrivate && !session.account.exists();
        view.setImportantForAutofill(autofill ? View.IMPORTANT_FOR_AUTOFILL_AUTO : View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        // Lets the system end hidden tabs' processes before the visible one.
        view.setRendererPriorityPolicy(WebView.RENDERER_PRIORITY_IMPORTANT, true);
    }

    /** Leaves a download to IngUn Downloader if the user wants that. In every other case the browser does it. */
    private void download(Tab tab, String url, String agent, String disposition, String type, long size) {
        WebView view = tab.view;
        // A new tab that only started a download stands for the page that opened it.
        String own = view == null ? null : view.getUrl();
        Tab from = own == null && tab.opener != null ? tab.opener : tab;
        String page = own == null ? from.url : own;
        CookieManager cookies = cookies(tab);
        String wanted = session.store.text(Handoff.SETTING, "");
        // Private tabs keep theirs, and what a form got cannot be asked for again.
        boolean fits = !tab.isPrivate && Address.isWeb(url) && !url.equals(tab.posted) && (wanted.isEmpty() || wanted.equals("always")) && Handoff.installed(this);
        if (!fits) {
            Downloads.start(this, view, own, cookies, url, agent, disposition, type);
            return;
        }
        Handoff.Job job = job(from, url, page);
        job.name = URLUtil.guessFileName(url, disposition, type);
        job.type = type;
        job.size = size;
        job.agent = agent;
        Consumer<BrowserActivity> here = browser -> Downloads.start(browser, view, own, cookies, url, agent, disposition, type);
        Runnable give = () -> Handoff.give(this, "file", job, (browser, state) -> {
            if (state.equals("browser")) here.accept(browser);
        });
        if (wanted.isEmpty()) {
            Handoff.ask(this, answer -> {
                if (answer.equals("always")) give.run();
                else here.accept(this);
            });
        } else {
            give.run();
        }
    }

    private Handoff.Job job(Tab tab, String url, String page) {
        Handoff.Job job = new Handoff.Job(url);
        job.page = page == null ? "" : page;
        job.title = tab.title;
        job.agent = agent(tab.desktop);
        job.cookie = cookies(tab).getCookie(url);
        job.isPrivate = tab.isPrivate;
        return job;
    }

    // ---- Videos in pages ----

    /** Notices videos in the page and its frames. Pages can say anything here, so it only adds addresses to a list for the user. */
    private void watchMedia(Tab tab) {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER) || !WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) return;
        WebViewCompat.addWebMessageListener(tab.view, "ingunMedia", Set.of("*"), (view, message, origin, main, reply) -> {
            String text = message.getData();
            if (text == null || text.length() > 16_384) return;
            try {
                JSONObject found = new JSONObject(text);
                if (found.optBoolean("locked")) tab.isProtected = true;
                else tab.foundMedia(found.optString("url"), found.optString("page"));
            } catch (JSONException e) {
                Log.w("IngUn", "not a message about a video");
            }
        });
        WebViewCompat.addDocumentStartJavaScript(tab.view, "{const p=ingunMedia;(" + session.mediaScript + ")(o=>p.postMessage(JSON.stringify(o)))}", Set.of("*"));
    }

    /** The user picks a video, which is also the permission for this one. */
    void showMedia(Tab tab) {
        List<String> urls = new ArrayList<>(tab.media.keySet());
        String[] names = urls.stream().map(Handoff::name).toArray(String[]::new);
        new AlertDialog.Builder(this)
            .setTitle(R.string.hand)
            .setItems(names, (d, which) -> {
                Handoff.Job job = job(tab, urls.get(which), tab.url);
                job.frame = tab.media.get(urls.get(which));
                Handoff.give(this, "media", job, (browser, state) -> {
                    if (state.equals("browser")) browser.toast(R.string.hand_failed);
                });
            })
            .show();
    }

    /** The engine's own identity without the marker that makes sites refuse embedded views. */
    String agent(boolean desktop) {
        String agent = WebSettings.getDefaultUserAgent(this).replace("; wv)", ")").replaceAll("Version/\\S+ ", "").replaceAll(" Build/[^;)]+", "");
        return desktop ? agent.replaceFirst("\\([^)]*\\)", "(X11; Linux x86_64)").replace(" Mobile ", " ") : agent;
    }

    private CookieManager cookies(Tab tab) {
        return tab.isPrivate ? ProfileStore.getInstance().getOrCreateProfile(Session.PRIVATE_PROFILE).getCookieManager() : CookieManager.getInstance();
    }

    // ---- Logins in pages ----

    /** Called when an account was made while tabs are open. Their next page is watched. */
    void watchLogins() {
        if (!session.account.exists()) return;
        for (Tab tab : session.tabs) {
            if (tab.view == null) continue;
            configure(tab);
            watchLogins(tab);
        }
    }

    private void watchLogins(Tab tab) {
        if (tab.watched || !WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER) || !WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) return;
        tab.watched = true;
        WebViewCompat.addWebMessageListener(tab.view, "ingunLogin", Set.of("*"), (view, message, origin, main, reply) -> {
            if (main) loginMessage(tab, Vault.origin(origin.toString()), message.getData());
        });
        WebViewCompat.addDocumentStartJavaScript(tab.view,
            "if(window===top){const p=ingunLogin;(" + session.loginScript + ")(o=>p.postMessage(JSON.stringify(o)))}", Set.of("*"));
    }

    /**
     * A message from the script in a page. Anything in a page can send these, so they can do no more than
     * show the user a question about that same page.
     */
    private void loginMessage(Tab tab, String origin, String text) {
        if ("{\"k\":\"field\"}".equals(text)) scan(tab);
        if (origin == null || text == null || text.length() > 4096 || !session.account.exists()) return;
        JSONObject message;
        try {
            message = new JSONObject(text);
        } catch (JSONException e) {
            return;
        }
        String user = message.optString("user");
        switch (message.optString("k")) {
            case "field" -> {
                tab.hasLogin = true;
                changed(tab);
            }
            case "user" -> tab.loginUser = user;
            case "login" -> {
                if (tab.isPrivate || !Consent.given(session.store) || message.optString("secret").isEmpty()) return;
                JSONObject login = Vault.entry("login", origin, user.isEmpty() ? tab.loginUser : user, message.optString("secret"), "");
                Vault.Open open = session.account.open();
                if (open != null) {
                    for (int i = 0; i < open.never().length(); i++) if (open.never().optString(i).equals(origin)) return;
                    for (JSONObject old : open.logins(origin)) {
                        if (old.optString("user").equals(login.optString("user")) && old.optString("secret").equals(login.optString("secret"))) return;
                    }
                }
                offered = login;
                handler.postDelayed(() -> offer(tab, login, 6), 1500);
            }
            default -> {}
        }
    }

    /** The newest login that the user typed, until the question about it was asked. */
    JSONObject offered;

    /** Asks only once the login form is gone, because a form that stays usually means a wrong password. */
    private void offer(Tab tab, JSONObject login, int tries) {
        if (offered != login) return;
        if (tab.view == null || tries == 0) {
            offered = null;
            return;
        }
        tab.view.evaluateJavascript("[...document.querySelectorAll('input[type=password]')].some(e=>e.offsetWidth>0)", left -> {
            if ("true".equals(left)) {
                handler.postDelayed(() -> offer(tab, login, tries - 1), 1500);
            } else if (offered == login && !isFinishing()) {
                offered = null;
                account.offer(login);
            }
        });
    }

    void showAccount() {
        account.show();
    }

    AccountPage accounts() {
        return account;
    }

    void accountChanged() {
        refresh();
    }

    void keepSecret(boolean on) {
        secretPage = on;
        refresh();
    }

    boolean keepsSecret() {
        return secretPage;
    }

    /** A window without tabs opens links for a new tab in the browser. */
    boolean hasTabs() {
        return true;
    }

    boolean panelOpen() {
        return panel != null;
    }

    void openTab(String url) {
        closePanel();
        show(addTab(url, false, null));
    }

    /** Puts the least recently used tabs to sleep, unless that would lose sound or typed text. */
    private void limitAwake() {
        String mode = session.store.text("memory", "balanced");
        if (mode.equals("off")) return;
        List<Tab> awake = new ArrayList<>();
        for (Tab tab : session.tabs) if (tab.view != null && tab != session.active) awake.add(tab);
        awake.sort((a, b) -> Long.compare(a.used, b.used));
        int excess = awake.size() + 1 - (mode.equals("max") ? 1 : 3);
        for (int i = 0; i < excess; i++) {
            Tab tab = awake.get(i);
            tab.view.evaluateJavascript(BUSY, busy -> {
                if ("false".equals(busy) && tab != session.active) tab.sleep();
            });
        }
    }

    private static final String BUSY = "[...document.querySelectorAll('video,audio')].some(m=>!m.paused&&!m.ended&&!m.muted)"
        + "||[...document.querySelectorAll('input,textarea')].some(e=>!['hidden','submit','button','image','reset','password'].includes(e.type)"
        + "&&(e.type==='checkbox'||e.type==='radio'?e.checked!==e.defaultChecked:e.type==='file'?e.files.length>0:e.value!==e.defaultValue))";

    void close(Tab tab) {
        int index = session.tabs.indexOf(tab);
        if (index < 0) return;
        session.tabs.remove(tab);
        for (Tab other : session.tabs) if (other.opener == tab) other.opener = null;
        boolean active = session.active == tab;
        if (active) page.removeAllViews();
        tab.destroy();
        if (tab.isPrivate && !session.anyPrivate()) session.wipePrivate();
        if (session.tabs.isEmpty()) addTab("", false, null);
        if (active) show(tab.opener != null ? tab.opener : session.tabs.get(Math.min(index, session.tabs.size() - 1)));
        else refresh();
    }

    void go(String text) {
        if (text.trim().isEmpty()) return;
        String url = Address.resolve(text, session.store.engine());
        Tab tab = session.active;
        closePanel();
        boolean fresh = tab.view == null;
        tab.url = url;
        tab.state = fresh ? null : tab.state;
        tab.left = null;
        if (fresh) show(tab);
        else tab.view.loadUrl(url);
        if (tab.view != null) tab.view.requestFocus();
        refresh();
    }

    /** Shows the start page in this tab. Back returns to the page that was open. */
    void goHome() {
        Tab tab = session.active;
        if (tab.url.isEmpty()) return;
        tab.sleep();
        tab.left = tab.url;
        tab.url = "";
        tab.title = "";
        show(tab);
    }

    /** Loads the page again, or stops it while it loads. */
    void reload() {
        Tab tab = session.active;
        if (tab.url.isEmpty() || tab.crime != null) return;
        if (tab.view == null) show(tab);
        else if (tab.view.getProgress() < 100) tab.view.stopLoading();
        else tab.view.reload();
    }

    private void openPrivate(String url) {
        if (Session.hasPrivate()) show(addTab(url, true, null));
        else toast(R.string.private_unsupported);
    }

    // ---- Back ----

    @Override
    // Before Android 13. Newer versions use the callback from onCreate.
    @SuppressLint("GestureBackNavigation")
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        back();
    }

    void back() {
        Tab tab = session.active;
        if (fullscreen != null) leaveFullscreen();
        else if (panel != null) closePanel();
        else if (findBar != null) closeFind();
        else if (tab.crime != null) leaveCrime(tab);
        else if (tab.view != null && tab.view.canGoBack()) tab.view.goBack();
        else if (tab.left != null) {
            tab.url = tab.left;
            tab.left = null;
            show(tab);
        } else if (tab.opener != null) close(tab);
        else moveTaskToBack(true);
    }

    // ---- Panels ----

    private void openPanel(View view, Runnable closed) {
        Runnable previous = onPanelClosed;
        onPanelClosed = null;
        if (panel != null) column.removeView(panel);
        if (previous != null) previous.run();
        panel = view;
        secretPage = false;
        onPanelClosed = closed;
        page.setVisibility(View.GONE);
        column.addView(panel, Ui.rest());
    }

    void closePanel() {
        if (panel == null) return;
        column.removeView(panel);
        panel = null;
        secretPage = false;
        page.setVisibility(View.VISIBLE);
        bar.setVisibility(View.VISIBLE);
        Runnable closed = onPanelClosed;
        onPanelClosed = null;
        if (closed != null) closed.run();
        address.clearFocus();
        getSystemService(InputMethodManager.class).hideSoftInputFromWindow(root.getWindowToken(), 0);
        refresh();
    }

    private void suggest() {
        String text = address.getText().toString();
        LinearLayout list = ui.column();
        list.setBackgroundColor(ui.color(R.color.page));
        list.setPadding(0, ui.dp(6), 0, 0);
        // While the address is only selected, the most visited sites are more useful.
        boolean typed = !text.trim().isEmpty() && !text.equals(session.active.url);
        for (Store.Item item : typed ? session.store.suggest(text) : session.active.isPrivate ? List.<Store.Item>of() : session.store.topSites()) {
            list.addView(itemRow(item, () -> go(item.url), null));
        }
        openPanel(list, null);
    }

    private View itemRow(Store.Item item, Runnable open, Runnable remove) {
        LinearLayout row = ui.row();
        row.setPadding(ui.dp(16), ui.dp(9), remove == null ? ui.dp(16) : 0, ui.dp(9));
        row.setBackground(ui.ripple(null));
        ImageView icon = new ImageView(this);
        icon.setImageResource(item.bookmark ? R.drawable.ic_star : R.drawable.ic_clock);
        icon.setImageTintList(ColorStateList.valueOf(ui.color(R.color.dim)));
        LinearLayout.LayoutParams size = new LinearLayout.LayoutParams(ui.dp(20), ui.dp(20));
        size.setMarginEnd(ui.dp(16));
        row.addView(icon, size);
        LinearLayout text = ui.column();
        text.addView(ui.line(item.title, 15, R.color.ink));
        text.addView(ui.line(Uri.decode(item.url).replaceFirst("^https?://(www\\.)?", ""), 12.5f, R.color.dim));
        row.addView(text, Ui.fill());
        if (remove != null) row.addView(ui.button(R.drawable.ic_close, R.string.clear, v -> remove.run()));
        row.setOnClickListener(v -> open.run());
        return row;
    }

    /** A page-sized panel with a title, optional button and scrolling content. */
    LinearLayout openPage(int title, View action) {
        LinearLayout page = ui.column();
        page.setBackgroundColor(ui.color(R.color.page));
        LinearLayout head = ui.row();
        head.setPadding(ui.dp(4), ui.dp(4), ui.dp(8), ui.dp(4));
        head.addView(ui.button(R.drawable.ic_back, R.string.back, v -> closePanel()));
        TextView name = ui.line(getString(title), 19, R.color.ink);
        name.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        name.setPadding(ui.dp(6), 0, 0, 0);
        head.addView(name, Ui.fill());
        if (action != null) head.addView(action);
        page.addView(head, Ui.wide(Ui.WRAP));
        ScrollView scroll = new ScrollView(this);
        LinearLayout content = ui.column();
        content.setPadding(0, 0, 0, ui.dp(24));
        scroll.addView(content);
        page.addView(scroll, Ui.rest());
        openPanel(page, null);
        bar.setVisibility(View.GONE);
        return content;
    }

    TextView action(int text, View.OnClickListener click) {
        TextView view = ui.text(getString(text), 14.5f, R.color.accent);
        view.setPadding(ui.dp(12), ui.dp(12), ui.dp(12), ui.dp(12));
        view.setBackground(ui.ripple(null));
        view.setOnClickListener(click);
        return view;
    }

    void showTabs() {
        LinearLayout actions = ui.row();
        actions.addView(action(R.string.private_title, v -> openPrivate("")));
        actions.addView(ui.button(R.drawable.ic_plus, R.string.new_tab, v -> {
            closePanel();
            show(addTab("", false, null));
        }));
        LinearLayout content = openPage(R.string.tabs, actions);
        View current = null;
        for (Tab tab : session.tabs) {
            LinearLayout card = ui.row();
            card.setPadding(ui.dp(16), ui.dp(8), ui.dp(2), ui.dp(8));
            android.graphics.drawable.GradientDrawable shape = ui.rounded(ui.color(tab.isPrivate ? R.color.private_bar : R.color.card), 14);
            boolean on = tab == session.active;
            shape.setStroke(ui.dp(on ? 2 : 1), ui.color(on ? R.color.accent : R.color.line));
            card.setBackground(ui.ripple(shape));
            LinearLayout text = ui.column();
            String title = tab.url.isEmpty() ? getString(tab.isPrivate ? R.string.private_title : R.string.new_tab) : tab.title.isEmpty() ? tab.url : tab.title;
            text.addView(ui.line(title, 15, tab.isPrivate ? R.color.private_ink : R.color.ink));
            boolean asleep = tab.view == null && !tab.url.isEmpty();
            String detail = Address.host(tab.url) + (asleep ? " · " + getString(R.string.asleep) : "");
            if (!tab.url.isEmpty()) text.addView(ui.line(detail, 12.5f, tab.isPrivate ? R.color.private_dim : R.color.dim));
            card.addView(text, Ui.fill());
            ImageButton close = ui.button(R.drawable.ic_close, R.string.close, v -> {
                close(tab);
                showTabs();
            });
            if (tab.isPrivate) close.setImageTintList(ColorStateList.valueOf(ui.color(R.color.private_ink)));
            card.addView(close);
            card.setOnClickListener(v -> {
                closePanel();
                show(tab);
            });
            card.setMinimumHeight(ui.dp(64));
            LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
            params.setMargins(ui.dp(14), ui.dp(5), ui.dp(14), ui.dp(5));
            content.addView(card, params);
            if (on) current = card;
        }
        TextView all = action(R.string.close_all, v -> {
            for (Tab tab : new ArrayList<>(session.tabs)) if (tab != session.active) close(tab);
            close(session.active);
            closePanel();
        });
        all.setGravity(Gravity.CENTER);
        content.addView(all, Ui.wide(Ui.WRAP));
        View target = current;
        if (target != null) content.post(() -> target.requestRectangleOnScreen(new android.graphics.Rect(0, 0, target.getWidth(), target.getHeight()), true));
    }

    void showList(boolean bookmarks) {
        TextView clear = bookmarks ? null : action(R.string.clear, v -> confirm(R.string.history, 0, () -> {
            session.store.clearHistory();
            showList(false);
        }));
        LinearLayout content = openPage(bookmarks ? R.string.bookmarks : R.string.history, clear);
        LinearLayout rows = ui.column();
        EditText[] search = new EditText[1];
        Runnable fill = () -> fillList(rows, bookmarks, search[0].getText().toString());
        search[0] = searchField(content, getString(android.R.string.search_go), fill);
        content.addView(rows, Ui.wide(Ui.WRAP));
        fill.run();
    }

    /** A field above a list. The list follows what is typed. */
    EditText searchField(LinearLayout content, String hint, Runnable changed) {
        EditText search = new EditText(this);
        search.setHint(hint);
        search.setSingleLine();
        search.setTextSize(15);
        search.setTextColor(ui.color(R.color.ink));
        search.setHintTextColor(ui.color(R.color.dim));
        search.setPadding(ui.dp(14), 0, ui.dp(14), 0);
        search.setBackground(ui.rounded(ui.color(R.color.field), 12));
        LinearLayout.LayoutParams params = Ui.wide(ui.dp(44));
        params.setMargins(ui.dp(14), ui.dp(4), ui.dp(14), ui.dp(8));
        content.addView(search, params);
        search.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {}

            @Override
            public void afterTextChanged(Editable s) {
                changed.run();
            }
        });
        return search;
    }

    private void fillList(LinearLayout rows, boolean bookmarks, String query) {
        rows.removeAllViews();
        List<Store.Item> items = bookmarks ? session.store.bookmarks(query) : session.store.history(query);
        for (Store.Item item : items) {
            rows.addView(itemRow(item, () -> go(item.url), () -> {
                session.store.remove(bookmarks, item.url);
                fillList(rows, bookmarks, query);
            }));
        }
        if (items.isEmpty()) {
            TextView empty = ui.text(getString(R.string.nothing), 15, R.color.dim);
            empty.setGravity(Gravity.CENTER);
            empty.setPadding(0, ui.dp(48), 0, 0);
            rows.addView(empty, Ui.wide(Ui.WRAP));
        }
    }

    /** Asks before something is cleared. The note may be 0. */
    void confirm(int title, int note, Runnable run) {
        new AlertDialog.Builder(this)
            .setTitle(title)
            .setMessage(note == 0 ? null : getString(note))
            .setNegativeButton(R.string.cancel, null)
            .setPositiveButton(R.string.clear, (d, w) -> run.run())
            .show();
    }

    // ---- Settings ----

    void showSettings() {
        LinearLayout content = openPage(R.string.settings, null);
        Store store = session.store;
        setting(content, getString(R.string.account), getString(R.string.account_note_short), v -> account.show());
        setting(content, getString(R.string.import_data), getString(R.string.import_note), v -> pickFile(this::importFile));
        choice(content, R.string.theme, "theme", "system", new String[] {"system", "light", "dark"},
            names(R.string.theme_system, R.string.theme_light, R.string.theme_dark), this::recreate);
        toggle(content, R.string.dark_pages, "dark_pages", false, () -> {
            for (Tab tab : session.tabs) if (tab != session.active) tab.sleep();
            if (session.active.view != null) configure(session.active);
        });
        choice(content, R.string.memory, "memory", "balanced", new String[] {"max", "balanced", "off"},
            names(R.string.memory_max, R.string.memory_balanced, R.string.memory_off), this::limitAwake);
        String[] ids = new String[Address.ENGINES.length];
        String[] titles = new String[ids.length];
        for (int i = 0; i < ids.length; i++) {
            ids[i] = Address.ENGINES[i][0];
            titles[i] = Address.ENGINES[i][1];
        }
        choice(content, R.string.engine, "engine", "google", ids, titles, () -> {});
        toggle(content, R.string.ask_where, "ask_where", false, () -> {});
        toggle(content, R.string.block, "block", true, () -> {
            session.applySettings();
            for (Tab tab : session.tabs) block(tab);
        });
        toggle(content, R.string.gambling, "gambling", true, session::applySettings);
        android.widget.Switch keep = new android.widget.Switch(this);
        keep.setChecked(Consent.given(store));
        keep.setClickable(false);
        keep.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        setting(content, getString(R.string.consent_setting), getString(R.string.consent_setting_note), v -> {
            if (Consent.given(store)) Consent.stop(this, this::showSettings);
            else Consent.ask(this, this::showSettings);
        }).addView(keep);
        for (Addons app : Addons.values()) addonSetting(content, app);
        downloaderSetting(content);
        setting(content, getString(R.string.clear_data), getString(R.string.clear_data_note), v -> confirm(R.string.clear_data, R.string.clear_data_note, this::clearData));
        setting(content, getString(R.string.default_browser), null, v -> requestDefault());
        setting(content, getString(R.string.update_check), getString(R.string.update_check_note), v -> {
            toast(R.string.update_checking);
            Updates.get(this).check(this::toast);
        });
        android.content.pm.PackageInfo engine = WebView.getCurrentWebViewPackage();
        setting(content, getString(R.string.app_name),
            getString(R.string.version, version(), engine == null ? "?" : engine.versionName), null);
    }

    /** Turns an installed app on or off. For the others it leads to the website. */
    private void addonSetting(LinearLayout content, Addons app) {
        if (!app.installed(this)) {
            setting(content, app.label, getString(app.note) + " · " + getString(R.string.addon_missing), v -> {
                closePanel();
                openTab(app.site());
            });
            return;
        }
        android.widget.Switch box = new android.widget.Switch(this);
        box.setChecked(session.store.on(app.key(), true));
        box.setClickable(false);
        box.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        setting(content, app.label, getString(app.note), v -> {
            box.toggle();
            session.store.settings.edit().putBoolean(app.key(), box.isChecked()).apply();
            if (app == Addons.ANTIVIRUS) Antivirus.refresh(this, session.crime, true);
        }).addView(box);
    }

    private void downloaderSetting(LinearLayout content) {
        String note = getString(R.string.addon_downloader);
        if (!Handoff.installed(this)) {
            setting(content, "IngUn Downloader", note + " · " + getString(R.string.addon_missing), v -> {
                closePanel();
                openTab("https://ingun-downloader.vercel.app/");
            });
            return;
        }
        int now = switch (session.store.text(Handoff.SETTING, "")) {
            case "always" -> R.string.hand_always;
            case "choose" -> R.string.hand_choose;
            case "no" -> R.string.hand_no;
            default -> R.string.hand_unset;
        };
        setting(content, "IngUn Downloader", note + " · " + getString(now), v -> Handoff.ask(this, answer -> {
            if (!answer.isEmpty() && panelOpen()) showSettings();
        }));
    }

    private String version() {
        try {
            return getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
        } catch (PackageManager.NameNotFoundException e) {
            throw new AssertionError(e);
        }
    }

    private String[] names(int... ids) {
        String[] names = new String[ids.length];
        for (int i = 0; i < ids.length; i++) names[i] = getString(ids[i]);
        return names;
    }

    LinearLayout setting(LinearLayout parent, String title, String note, View.OnClickListener click) {
        LinearLayout row = ui.row();
        row.setPadding(ui.dp(20), ui.dp(13), ui.dp(16), ui.dp(13));
        LinearLayout text = ui.column();
        text.addView(ui.text(title, 16, R.color.ink));
        if (note != null) text.addView(ui.text(note, 13, R.color.dim));
        row.addView(text, Ui.fill());
        if (click != null) {
            row.setBackground(ui.ripple(null));
            row.setOnClickListener(click);
        }
        row.setMinimumHeight(ui.dp(56));
        parent.addView(row, Ui.wide(Ui.WRAP));
        return row;
    }

    private void choice(LinearLayout parent, int title, String key, String fallback, String[] values, String[] names, Runnable changed) {
        int now = java.util.Arrays.asList(values).indexOf(session.store.text(key, fallback));
        setting(parent, getString(title), names[Math.max(now, 0)], v -> new AlertDialog.Builder(this)
            .setTitle(title)
            .setSingleChoiceItems(names, now, (dialog, which) -> {
                dialog.dismiss();
                session.store.settings.edit().putString(key, values[which]).apply();
                showSettings();
                changed.run();
            })
            .show());
    }

    private void toggle(LinearLayout parent, int title, String key, boolean fallback, Runnable changed) {
        android.widget.Switch box = new android.widget.Switch(this);
        box.setChecked(session.store.on(key, fallback));
        box.setClickable(false);
        box.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        LinearLayout row = setting(parent, getString(title), null, v -> {
            box.toggle();
            session.store.settings.edit().putBoolean(key, box.isChecked()).apply();
            changed.run();
        });
        row.addView(box);
    }

    void clearData() {
        session.store.clearHistory();
        for (Tab tab : session.tabs) {
            if (tab.view != null) tab.view.clearCache(true);
            tab.state = null;
            tab.left = null;
        }
        if (session.active.view == null) {
            WebView view = new WebView(this);
            view.clearCache(true);
            view.destroy();
        }
        CookieManager.getInstance().removeAllCookies(null);
        CookieManager.getInstance().flush();
        WebStorage.getInstance().deleteAllData();
        android.webkit.GeolocationPermissions.getInstance().clearAll();
        toast(R.string.cleared);
    }

    private void requestDefault() {
        if (Build.VERSION.SDK_INT >= 29) {
            RoleManager roles = getSystemService(RoleManager.class);
            if (roles.isRoleAvailable(RoleManager.ROLE_BROWSER) && !roles.isRoleHeld(RoleManager.ROLE_BROWSER)) {
                startActivityForResult(roles.createRequestRoleIntent(RoleManager.ROLE_BROWSER), ROLE);
                return;
            }
        }
        launch(new Intent(Settings.ACTION_MANAGE_DEFAULT_APPS_SETTINGS));
    }

    private void launch(Intent intent) {
        try {
            startActivity(intent);
        } catch (ActivityNotFoundException e) {
            toast(R.string.no_app);
        }
    }

    // ---- Built-in pages ----

    private View startPage(Tab tab) {
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        LinearLayout content = ui.column();
        content.setGravity(Gravity.CENTER_HORIZONTAL);
        content.setPadding(ui.dp(20), ui.dp(48), ui.dp(20), ui.dp(24));
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        content.addView(logo, new LinearLayout.LayoutParams(ui.dp(104), ui.dp(104)));
        TextView name = ui.text(getString(tab.isPrivate ? R.string.private_title : R.string.app_name), 24, R.color.ink);
        name.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        name.setPadding(0, ui.dp(12), 0, ui.dp(28));
        content.addView(name, new LinearLayout.LayoutParams(Ui.WRAP, Ui.WRAP));
        if (tab.isPrivate) {
            TextView note = ui.text(getString(R.string.private_note), 14.5f, R.color.dim);
            note.setLineSpacing(ui.dp(4), 1);
            content.addView(note, Ui.wide(Ui.WRAP));
        } else {
            GridLayout grid = new GridLayout(this);
            int columns = Math.max(4, Math.min(8, getResources().getConfiguration().screenWidthDp / 100));
            grid.setColumnCount(columns);
            for (Store.Item site : session.store.topSites()) {
                LinearLayout tile = ui.column();
                tile.setGravity(Gravity.CENTER_HORIZONTAL);
                tile.setPadding(ui.dp(4), ui.dp(10), ui.dp(4), ui.dp(10));
                tile.setBackground(ui.ripple(null));
                String host = Address.host(site.url);
                TextView letter = ui.text(host.isEmpty() ? "?" : host.substring(0, 1).toUpperCase(java.util.Locale.ROOT), 19, R.color.accent);
                letter.setGravity(Gravity.CENTER);
                letter.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
                android.graphics.drawable.GradientDrawable shape = ui.rounded(ui.color(R.color.card), 13);
                shape.setStroke(ui.dp(1), ui.color(R.color.line));
                letter.setBackground(shape);
                tile.addView(letter, new LinearLayout.LayoutParams(ui.dp(50), ui.dp(50)));
                TextView label = ui.line(host, 12, R.color.ink);
                label.setPadding(0, ui.dp(7), 0, 0);
                tile.addView(label, new LinearLayout.LayoutParams(Ui.WRAP, Ui.WRAP));
                tile.setOnClickListener(v -> go(site.url));
                GridLayout.LayoutParams params = new GridLayout.LayoutParams(GridLayout.spec(GridLayout.UNDEFINED), GridLayout.spec(GridLayout.UNDEFINED, 1, 1f));
                params.width = 0;
                grid.addView(tile, params);
            }
            content.addView(grid, Ui.wide(Ui.WRAP));
        }
        scroll.addView(content);
        return scroll;
    }

    /** Turns the script against gambling advertisements on or off. It knows the setting from when the view was made. */
    void block(Tab tab) {
        if (tab.view != null) tab.view.evaluateJavascript("window.__ingunAds&&__ingunAds(" + session.blocker.isOn(Address.host(tab.url)) + ")", null);
    }

    // ---- Sites known for crime ----

    /** Looks at an open page, for gambling and for what IngUn Antivirus gave rules for. */
    void scan(Tab tab) {
        if (tab.view == null || tab.crime != null || !session.crime.scans() || !Address.isWeb(tab.url)) return;
        tab.view.evaluateJavascript(session.pageScript, answer -> {
            // The page may be gone by now, or another one.
            if (tab.view == null || tab.crime != null) return;
            try {
                JSONObject page = new JSONObject(new org.json.JSONArray("[" + answer + "]").getString(0));
                String url = page.optString("url");
                Lookalike.Reason why = url.equals(tab.view.getUrl()) ? session.crime.why(url, page) : null;
                if (why == null) return;
                tab.scanned = why;
                stopped(tab, url);
            } catch (JSONException e) {
                // A page without an answer, such as a picture.
            }
        });
    }

    /** The way to such a site was stopped, or with null, the tab went somewhere else. */
    void stopped(Tab tab, String url) {
        if (url == null) tab.scanned = null;
        if (tab.view == null || java.util.Objects.equals(tab.crime, url)) return;
        tab.crime = url;
        if (tab != session.active) return;
        View old = page.findViewById(R.id.warning);
        if (old != null) page.removeView(old);
        if (url != null) showWarning(tab);
        refresh();
    }

    private void showWarning(Tab tab) {
        LinearLayout content = ui.column();
        content.setGravity(Gravity.CENTER_HORIZONTAL);
        content.setPadding(ui.dp(28), ui.dp(48), ui.dp(28), ui.dp(28));
        ImageView sign = new ImageView(this);
        sign.setImageResource(R.drawable.ic_warn);
        sign.setImageTintList(ColorStateList.valueOf(ui.color(R.color.warn)));
        content.addView(sign, new LinearLayout.LayoutParams(ui.dp(64), ui.dp(64)));
        String host = Address.host(tab.crime);
        Lookalike.Reason why = tab.scanned != null ? tab.scanned : session.crime.isKnown(host) ? null : session.crime.why(host);
        int[] texts = why == null ? new int[] {R.string.crime_title, R.string.crime_note} : why.isFake() ? new int[] {R.string.crime_fake, R.string.crime_fake_note} : switch (why.what) {
            case Lookalike.COMMAND -> new int[] {R.string.crime_command, R.string.crime_command_note};
            case Crime.GAMBLING -> new int[] {R.string.crime_gambling, R.string.crime_gambling_note};
            case Lookalike.OPEN -> new int[] {R.string.crime_open, R.string.crime_open_note};
            case Lookalike.PLAIN -> new int[] {R.string.crime_plain, R.string.crime_plain_note};
            default -> new int[] {R.string.crime_number, R.string.crime_number_note};
        };
        TextView title = ui.text(why == null ? getString(texts[0]) : getString(texts[0], why.name), 21, R.color.ink);
        title.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        TextView site = ui.text(host, 16, R.color.ink);
        TextView note = ui.text(getString(texts[1]), 15, R.color.dim);
        note.setLineSpacing(ui.dp(3), 1);
        // "name.*" stands for the name with any ending.
        TextView real = ui.text(why == null || !why.isFake() ? "" : getString(R.string.crime_real, why.what.replace(".*", ".com")), 16, R.color.ink);
        real.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        real.setTextIsSelectable(true);
        TextView leave = ui.text(getString(R.string.crime_leave), 16, R.color.card);
        leave.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        leave.setBackground(ui.ripple(ui.rounded(ui.color(R.color.accent), 14)));
        leave.setPadding(0, ui.dp(13), 0, ui.dp(13));
        leave.setOnClickListener(v -> leaveCrime(tab));
        TextView pass = ui.text(getString(why == null ? R.string.crime_pass : R.string.crime_pass_odd), 14, R.color.dim);
        pass.setPadding(0, ui.dp(16), 0, ui.dp(16));
        pass.setBackground(ui.ripple(null));
        pass.setOnClickListener(v -> {
            String url = tab.crime;
            boolean open = tab.scanned != null;
            session.crime.allow(Address.host(url));
            stopped(tab, null);
            if (tab.view != null && !open) tab.view.loadUrl(url);
        });
        boolean bets = why != null && why.what.equals(Crime.GAMBLING);
        TextView by = ui.text(getString(session.crime.isFinal(host) ? R.string.crime_final : bets ? R.string.crime_gambling_by : R.string.crime_by), 13, R.color.dim);
        if (session.crime.isFinal(host)) pass.setVisibility(View.GONE);
        else if (why == null) by.setVisibility(View.GONE);
        if (real.length() == 0) real.setVisibility(View.GONE);
        for (TextView line : new TextView[] {title, site, note, real, leave, pass, by}) {
            line.setGravity(Gravity.CENTER);
            LinearLayout.LayoutParams params = Ui.wide(Ui.WRAP);
            params.topMargin = ui.dp(line == leave ? 26 : 12);
            content.addView(line, params);
        }
        ScrollView cover = new ScrollView(this);
        cover.setId(R.id.warning);
        cover.setBackgroundColor(ui.color(R.color.page));
        cover.setClickable(true);
        cover.addView(content);
        page.addView(cover, Ui.cover());
        // The address bar must not take the focus again, because its suggestions would lie over the warning.
        cover.setFocusableInTouchMode(true);
        cover.requestFocus();
        closePanel();
    }

    /** Back to the page before the warning. */
    private void leaveCrime(Tab tab) {
        // The page is still the old one when the way to the site was stopped before it began.
        boolean stayed = tab.scanned == null && !session.crime.stops(Address.host(tab.view.getUrl()));
        if (stayed && Address.isWeb(tab.view.getUrl())) {
            stopped(tab, null);
        } else if (!stayed && tab.view.canGoBack()) {
            tab.view.goBack();
        } else if (tab.opener != null) {
            close(tab);
        } else {
            leaveSite(tab);
        }
    }

    /** Shows what is there without a site. */
    void leaveSite(Tab tab) {
        show(addTab("", tab.isPrivate, null));
        close(tab);
    }

    private void showCrash() {
        TextView reload = action(R.string.reload, v -> show(session.active));
        reload.setGravity(Gravity.CENTER);
        page.addView(reload, Ui.cover());
    }

    // ---- Menu ----

    void showMenu(View anchor) {
        Tab tab = session.active;
        boolean web = tab.view != null;
        PopupMenu popup = new PopupMenu(this, anchor, Gravity.END);
        Menu menu = popup.getMenu();
        if (web) {
            if (tab.view.canGoForward()) add(menu, R.string.forward, () -> tab.view.goForward());
            add(menu, tab.view.getProgress() < 100 ? R.string.stop : R.string.reload, this::reload);
            boolean saved = session.store.isBookmarked(tab.url);
            add(menu, saved ? R.string.remove_bookmark : R.string.add_bookmark, () -> {
                if (saved) session.store.remove(true, tab.url);
                else session.store.bookmark(tab.url, tab.title);
                session.account.backupSoon();
            });
            add(menu, R.string.share, () -> share(tab.url));
            if (!tab.media.isEmpty() && !tab.isProtected && Handoff.offered(this)) menuMedia(menu, tab);
            if (canPlay(tab, tab.url)) add(menu, R.string.addon_play, () -> playInMedia(tab.url));
            // The app would open with the cookies of normal tabs.
            if (!tab.isPrivate && Address.isWeb(tab.url)) add(menu, R.string.pin, () -> WebApp.offer(this, tab));
        }
        add(menu, R.string.new_tab, () -> show(addTab("", false, null)));
        add(menu, R.string.new_private, () -> openPrivate(""));
        add(menu, R.string.bookmarks, () -> showList(true));
        add(menu, R.string.history, () -> showList(false));
        add(menu, R.string.downloads, () -> new DownloadList(this).show());
        if (web) {
            add(menu, R.string.home, this::goHome);
            add(menu, R.string.find, this::openFind);
            check(menu, R.string.desktop_site, tab.desktop, () -> {
                tab.desktop = !tab.desktop;
                tab.view.getSettings().setUserAgentString(agent(tab.desktop));
                tab.view.reload();
            });
            if (session.blocker.enabled) {
                String host = Address.host(tab.url);
                Set<String> allowed = session.store.allowedSites();
                check(menu, R.string.block_here, !allowed.contains(host), () -> {
                    if (!allowed.remove(host)) allowed.add(host);
                    session.store.settings.edit().putStringSet("allowed", allowed).apply();
                    session.applySettings();
                    tab.view.reload();
                });
            }
            add(menu, R.string.capture, () -> askCapture(tab));
            add(menu, R.string.print, () -> {
                String name = tab.title.isEmpty() ? getString(R.string.app_name) : tab.title;
                getSystemService(PrintManager.class).print(name, tab.view.createPrintDocumentAdapter(name), new PrintAttributes.Builder().build());
            });
        }
        add(menu, R.string.account, account::show);
        add(menu, R.string.settings, this::showSettings);
        popup.show();
    }

    private void menuMedia(Menu menu, Tab tab) {
        menu.add(getString(R.string.media_found, tab.media.size())).setOnMenuItemClickListener(item -> {
            showMedia(tab);
            return true;
        });
    }

    void add(Menu menu, int title, Runnable run) {
        menu.add(title).setOnMenuItemClickListener(item -> {
            run.run();
            return true;
        });
    }

    private void check(Menu menu, int title, boolean on, Runnable run) {
        menu.add(title).setCheckable(true).setChecked(on).setOnMenuItemClickListener(item -> {
            run.run();
            return true;
        });
    }

    void share(String url) {
        startActivity(Intent.createChooser(new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, url), null));
    }

    /** A private address stays out of the other app's list of recent files. */
    private boolean canPlay(Tab tab, String url) {
        return !tab.isPrivate && Addons.plays(url) && Addons.MEDIA.ready(this, session.store);
    }

    private void playInMedia(String url) {
        if (!Addons.run(this, Addons.play(Uri.parse(url), null))) toast(R.string.no_app);
    }

    private boolean longPress(Tab tab) {
        WebView.HitTestResult hit = tab.view.getHitTestResult();
        int type = hit.getType();
        boolean image = type == WebView.HitTestResult.IMAGE_TYPE || type == WebView.HitTestResult.SRC_IMAGE_ANCHOR_TYPE;
        if (!image && type != WebView.HitTestResult.SRC_ANCHOR_TYPE) return false;
        tab.view.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS);
        String source = hit.getExtra();
        // For a linked image only this message carries the link itself.
        android.os.Message message = new Handler(Looper.getMainLooper(), m -> {
            String link = m.getData().getString("url");
            linkMenu(tab, link != null ? link : type == WebView.HitTestResult.SRC_ANCHOR_TYPE ? source : null, image ? source : null);
            return true;
        }).obtainMessage();
        tab.view.requestFocusNodeHref(message);
        return true;
    }

    private void linkMenu(Tab tab, String link, String image) {
        List<String> names = new ArrayList<>();
        List<Runnable> runs = new ArrayList<>();
        if (Address.isWeb(link)) {
            names.add(getString(R.string.open_new_tab));
            runs.add(() -> {
                if (!hasTabs()) {
                    openTab(link);
                    return;
                }
                Tab child = addTab(link, tab.isPrivate, tab);
                wake(child);
                refresh();
                limitAwake();
            });
            if (!tab.isPrivate && hasTabs()) {
                names.add(getString(R.string.open_private_tab));
                runs.add(() -> openPrivate(link));
            }
            if (canPlay(tab, link)) {
                names.add(getString(R.string.addon_play));
                runs.add(() -> playInMedia(link));
            }
            if (Handoff.offered(this)) {
                names.add(getString(R.string.hand));
                runs.add(() -> {
                    String page = tab.view == null ? tab.url : tab.view.getUrl();
                    Handoff.give(this, "file", job(tab, link, page), (browser, state) -> {
                        if (state.equals("browser")) Downloads.start(browser, tab.view, page, cookies(tab), link, agent(tab.desktop), null, null);
                    });
                });
            }
            names.add(getString(R.string.copy_link));
            runs.add(() -> {
                getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText(null, link));
                if (Build.VERSION.SDK_INT < 33) toast(R.string.copied);
            });
            names.add(getString(R.string.share));
            runs.add(() -> share(link));
        }
        if (image != null) {
            names.add(getString(R.string.save_image));
            runs.add(() -> Downloads.start(this, tab.view, tab.view.getUrl(), cookies(tab), image, agent(tab.desktop), null, null));
        }
        if (names.isEmpty()) return;
        new AlertDialog.Builder(this)
            .setTitle(link != null ? link : image.startsWith("data:") ? null : image)
            .setItems(names.toArray(new String[0]), (d, which) -> runs.get(which).run())
            .show();
    }

    // ---- Capture ----

    private void askCapture(Tab tab) {
        String[] names = names(R.string.capture_page_png, R.string.capture_page_pdf, R.string.capture_view_png, R.string.capture_view_pdf);
        new AlertDialog.Builder(this)
            .setTitle(R.string.capture)
            .setItems(names, (d, which) -> withStorage(() -> capture(tab, which < 2, which % 2 == 1, null)))
            .show();
    }

    void capture(Tab tab, boolean whole, boolean pdf, Consumer<Uri> done) {
        if (tab != session.active || tab.view == null) return;
        String title = tab.title.isEmpty() ? Address.host(tab.url) : tab.title;
        String name = (title.length() > 80 ? title.substring(0, 80) : title).trim() + (pdf ? ".pdf" : ".png");
        String type = pdf ? "application/pdf" : "image/png";
        Downloads.Target target;
        try {
            target = Downloads.create(this, name, type);
        } catch (IOException | RuntimeException e) {
            toast(R.string.capture_failed);
            return;
        }
        // The dialog also keeps the user from scrolling the page meanwhile.
        AlertDialog wait = new AlertDialog.Builder(this).setMessage(R.string.capturing).setCancelable(false).show();
        Capture.start(tab.view, target, whole, pdf, saved -> {
            if (isDestroyed()) return;
            wait.dismiss();
            if (done != null) done.accept(saved ? target.uri : null);
            if (!saved) {
                toast(R.string.capture_failed);
            } else if (target.uri == null) {
                Toast.makeText(this, getString(R.string.saved, name), Toast.LENGTH_SHORT).show();
            } else {
                Intent share = new Intent(Intent.ACTION_SEND).setType(type).putExtra(Intent.EXTRA_STREAM, target.uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                Intent open = new Intent(Intent.ACTION_VIEW).setDataAndType(target.uri, type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                new AlertDialog.Builder(this)
                    .setMessage(getString(R.string.saved, name))
                    .setPositiveButton(R.string.open, (d, w) -> launch(open))
                    .setNegativeButton(R.string.share, (d, w) -> launch(Intent.createChooser(share, null)))
                    .setNeutralButton(R.string.close, null)
                    .show();
            }
        });
    }

    /** Before Android 10 an app needs permission to write to the Download folder. */
    void withStorage(Runnable run) {
        if (Build.VERSION.SDK_INT >= 29 || checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED) {
            run.run();
        } else if (permission == null) {
            permission = yes -> {
                if (yes) run.run();
                else toast(R.string.download_failed);
            };
            requestPermissions(new String[] {Manifest.permission.WRITE_EXTERNAL_STORAGE}, PERMISSIONS);
        }
    }

    // ---- Import ----

    void pickFile(Consumer<String> then) {
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*");
        chooseFiles(intent, uris -> {
            if (uris == null || uris.length == 0) return;
            new Thread(() -> {
                String text = null;
                try (InputStream in = getContentResolver().openInputStream(uris[0])) {
                    ByteArrayOutputStream out = new ByteArrayOutputStream();
                    byte[] buffer = new byte[1 << 16];
                    for (int n; in != null && (n = in.read(buffer)) > 0 && out.size() < 50 << 20; ) out.write(buffer, 0, n);
                    text = out.toString("UTF-8");
                } catch (IOException | RuntimeException | OutOfMemoryError e) {
                    Log.w("IngUn", "could not read the file", e);
                }
                String found = text;
                runOnUiThread(() -> {
                    if (isDestroyed()) return;
                    if (found == null) toast(R.string.import_failed);
                    else then.accept(found);
                });
            }).start();
        });
    }

    /** Takes a bookmarks page, a password file or a backup, whichever the file turns out to be. */
    void importFile(String text) {
        if (text.trim().startsWith("{") && !session.account.exists()) {
            account.show();
            account.restore(text);
            return;
        }
        JSONArray bookmarks = Bookmarks.read(text);
        if (bookmarks.length() > 0) {
            int added = session.store.addBookmarks(bookmarks);
            session.account.backupSoon();
            Toast.makeText(this, getString(R.string.import_bookmarks, added), Toast.LENGTH_LONG).show();
            return;
        }
        List<JSONObject> logins = Vault.readCsv(text);
        if (logins.isEmpty()) {
            toast(R.string.import_failed);
            return;
        }
        Vault.Open open = session.account.open();
        if (open == null) {
            account.show();
            toast(session.account.exists() ? R.string.import_unlock : R.string.import_account);
            return;
        }
        for (JSONObject login : logins) open.put(login);
        session.account.save(open);
        account.show();
        new AlertDialog.Builder(this).setMessage(getString(R.string.import_passwords, logins.size())).setPositiveButton(R.string.close, null).show();
    }

    // ---- Find in page ----

    void openFind() {
        closeFind();
        WebView view = session.active.view;
        findBar = ui.row();
        findBar.setPadding(ui.dp(12), 0, 0, 0);
        findBar.setBackgroundColor(ui.color(R.color.card));
        EditText text = new EditText(this);
        text.setHint(R.string.find);
        text.setSingleLine();
        text.setTextSize(15);
        text.setBackground(null);
        text.setImeOptions(EditorInfo.IME_ACTION_SEARCH);
        TextView result = ui.text("", 13, R.color.dim);
        view.setFindListener((active, total, done) -> result.setText(total == 0 && text.length() == 0 ? "" : (total == 0 ? 0 : active + 1) + "/" + total));
        text.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {}

            @Override
            public void afterTextChanged(Editable s) {
                view.findAllAsync(s.toString());
            }
        });
        text.setOnEditorActionListener((v, action, event) -> {
            view.findNext(true);
            return true;
        });
        findBar.addView(text, Ui.fill());
        findBar.addView(result);
        findBar.addView(ui.button(R.drawable.ic_up, R.string.previous, v -> view.findNext(false)));
        findBar.addView(ui.button(R.drawable.ic_down, R.string.next, v -> view.findNext(true)));
        findBar.addView(ui.button(R.drawable.ic_close, R.string.close, v -> closeFind()));
        column.addView(findBar, Ui.wide(Ui.WRAP));
        text.requestFocus();
        getSystemService(InputMethodManager.class).showSoftInput(text, 0);
    }

    private void closeFind() {
        if (findBar == null) return;
        column.removeView(findBar);
        findBar = null;
        if (session.active.view != null) session.active.view.clearMatches();
        getSystemService(InputMethodManager.class).hideSoftInputFromWindow(root.getWindowToken(), 0);
    }

    // ---- Full screen video ----

    void enterFullscreen(View view, WebChromeClient.CustomViewCallback done) {
        if (fullscreen != null) {
            done.onCustomViewHidden();
            return;
        }
        fullscreen = view;
        fullscreenDone = done;
        view.setBackgroundColor(0xff000000);
        root.addView(view, Ui.cover());
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_FULL_USER);
        systemBars(false);
    }

    void leaveFullscreen() {
        if (fullscreen == null) return;
        root.removeView(fullscreen);
        fullscreen = null;
        getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED);
        systemBars(true);
        fullscreenDone.onCustomViewHidden();
    }

    @SuppressWarnings("deprecation")
    private void systemBars(boolean show) {
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController bars = getWindow().getInsetsController();
            bars.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            if (show) bars.show(WindowInsets.Type.systemBars());
            else bars.hide(WindowInsets.Type.systemBars());
        } else {
            root.setSystemUiVisibility(show ? 0 : View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        }
        root.requestApplyInsets();
    }

    // ---- Requests from pages ----

    void chooseFiles(Intent intent, ValueCallback<Uri[]> result) {
        if (files != null) files.onReceiveValue(null);
        files = result;
        try {
            startActivityForResult(intent, FILES);
        } catch (ActivityNotFoundException e) {
            files = null;
            result.onReceiveValue(null);
            toast(R.string.no_app);
        }
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        BiConsumer<BrowserActivity, Intent> answer = ANSWERS.remove(request);
        if (answer != null) {
            answer.accept(this, result == RESULT_OK ? data : null);
            return;
        }
        if (request != FILES || files == null) return;
        Uri[] chosen = null;
        if (result == RESULT_OK && data != null) {
            ClipData clip = data.getClipData();
            if (clip != null) {
                chosen = new Uri[clip.getItemCount()];
                for (int i = 0; i < chosen.length; i++) chosen[i] = clip.getItemAt(i).getUri();
            } else if (data.getData() != null) {
                chosen = new Uri[] {data.getData()};
            }
        }
        files.onReceiveValue(chosen);
        files = null;
    }

    /** Starts an activity of another app that answers. The answer comes to the window that is there by then. */
    void startForAnswer(Intent intent, BiConsumer<BrowserActivity, Intent> answer) {
        int number = nextAnswer++;
        ANSWERS.put(number, answer);
        try {
            startActivityForResult(intent, number);
        } catch (RuntimeException e) {
            ANSWERS.remove(number);
            throw e;
        }
    }

    /** Asks the user about the site first, then lets Android ask about the app if it has not yet. */
    void ask(String question, List<String> system, Consumer<Boolean> answer) {
        boolean[] answered = {false};
        new AlertDialog.Builder(this)
            .setMessage(question)
            .setNegativeButton(R.string.deny, null)
            .setPositiveButton(R.string.allow, (d, w) -> {
                answered[0] = true;
                List<String> missing = new ArrayList<>();
                for (String name : system) if (checkSelfPermission(name) != PackageManager.PERMISSION_GRANTED) missing.add(name);
                if (missing.isEmpty()) {
                    answer.accept(true);
                } else if (permission != null) {
                    answer.accept(false);
                } else {
                    permission = answer;
                    requestPermissions(missing.toArray(new String[0]), PERMISSIONS);
                }
            })
            .setOnDismissListener(d -> {
                if (!answered[0]) answer.accept(false);
            })
            .show();
    }

    @Override
    public void onRequestPermissionsResult(int request, String[] names, int[] results) {
        super.onRequestPermissionsResult(request, names, results);
        if (request != PERMISSIONS || permission == null) return;
        // Approximate location is enough, so one granted location permission counts.
        boolean location = names.length > 0 && names[0].contains("LOCATION");
        int granted = 0;
        for (int result : results) if (result == PackageManager.PERMISSION_GRANTED) granted++;
        Consumer<Boolean> answer = permission;
        permission = null;
        answer.accept(names.length > 0 && (location ? granted > 0 : granted == names.length));
    }

    void toast(int text) {
        Toast.makeText(this, text, Toast.LENGTH_SHORT).show();
    }
}
