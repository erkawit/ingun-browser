package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Intent;
import android.content.pm.ShortcutManager;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.drawable.ColorDrawable;
import android.graphics.pdf.PdfDocument;
import android.graphics.pdf.PdfRenderer;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.os.SystemClock;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.accessibility.AccessibilityNodeInfo;
import android.webkit.CookieManager;
import android.webkit.WebBackForwardList;
import androidx.test.core.app.ActivityScenario;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.BufferedReader;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.Function;
import org.json.JSONException;
import org.json.JSONObject;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Drives the real app and WebView against a small web server inside the test. */
@RunWith(AndroidJUnit4.class)
public class BrowserTest {
    private final AtomicInteger ads = new AtomicInteger();
    private ServerSocket server;
    private String site;
    private ActivityScenario<BrowserActivity> app;

    @Before
    public void start() throws IOException {
        server = new ServerSocket(0, 50, InetAddress.getByAddress(new byte[] {127, 0, 0, 1}));
        site = "http://127.0.0.1:" + server.getLocalPort();
        new Thread(() -> {
            while (!server.isClosed()) {
                try {
                    Socket socket = server.accept();
                    new Thread(() -> answer(socket)).start();
                } catch (IOException e) {
                    return;
                }
            }
        }).start();
        Updates.base = null;
        // The question at the first start would cover the pages.
        TEST.getTargetContext().getSharedPreferences("settings", 0).edit().putString("consent", "no").commit();
        app = ActivityScenario.launch(BrowserActivity.class);
        app.onActivity(a -> {
            a.session.store.settings.edit().clear().putString("consent", "no").commit();
            a.session.applySettings();
            a.session.store.clearHistory();
            while (a.session.tabs.size() > 1) a.close(a.session.tabs.get(0));
            Tab old = a.session.active;
            a.show(a.addTab("", false, null));
            a.close(old);
        });
    }

    @After
    public void stop() throws IOException {
        Handoff.pretend = false;
        app.close();
        server.close();
    }

    private void answer(Socket socket) {
        try (socket) {
            BufferedReader in = new BufferedReader(new InputStreamReader(socket.getInputStream()));
            String request = in.readLine();
            if (request == null) return;
            while (!in.readLine().isEmpty()) {}
            String path = request.split(" ")[1];
            String body = "<!doctype html><title>" + path.substring(1) + "</title><a href=/two>two</a>";
            if (path.equals("/ad.js")) {
                ads.incrementAndGet();
                body = "1";
            } else if (path.equals("/ads")) {
                body += "<script>window.result='waiting'</script><script src='http://localhost:" + server.getLocalPort()
                    + "/ad.js' onload=\"result='loaded'\" onerror=\"result='failed'\"></script>";
            } else if (path.equals("/popup")) {
                body += "<script>open('/child')</script>";
            } else if (path.equals("/news")) {
                body += "<p id=text>news</p><a id=plain href=https://ufa168.example/>source</a><div id=box><a href=https://ufa168.example/><img src=/icon.png width=90 height=30></a><button>x</button></div>"
                    + "<iframe id=frame src=https://casino.example/ width=90 height=30></iframe><a id=scam href=https://crime.ingun.example/a>scam</a>"
                    + "<script>window.shown=()=>['text','plain','box','frame'].filter(i=>document.getElementById(i).getClientRects().length>0).join()</script>";
            } else if (path.equals("/video")) {
                body += "<video src='http://localhost:" + server.getLocalPort() + "/film.mp4?key=1' preload=auto></video>";
            } else if (path.equals("/login")) {
                body += "<form action=/welcome><input name=user><input type=password name=secret><button>go</button></form>";
            } else if (path.equals("/tall")) {
                body = "<!doctype html><meta name=viewport content='width=device-width'><title>tall</title><style>body{margin:0}"
                    + "header{position:fixed;top:0;width:100%;height:20px;background:#0f0}div{height:500px}</style><header></header>"
                    + "<div style='background:#f00'></div><div style='background:#00f'></div>".repeat(3);
            } else if (path.equals("/app")) {
                body += "<link rel=manifest href=/app.json><meta name=theme-color content='rgb(200, 30, 60)'><a href='http://localhost:" + server.getLocalPort() + "/other' style='position:fixed;inset:40px 0 0 0;background:#fce'>other</a>";
            } else if (path.equals("/app.json")) {
                body = "{\"name\":\"Red App\",\"start_url\":\"/app?home\",\"icons\":[{\"src\":\"/icon.png\",\"sizes\":\"192x192\"}]}";
            }
            if (path.equals("/icon.png")) {
                Bitmap icon = Bitmap.createBitmap(192, 192, Bitmap.Config.ARGB_8888);
                icon.eraseColor(0xffc81e3c);
                ByteArrayOutputStream png = new ByteArrayOutputStream();
                icon.compress(Bitmap.CompressFormat.PNG, 100, png);
                socket.getOutputStream().write(("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nConnection: close\r\nContent-Length: " + png.size() + "\r\n\r\n").getBytes(StandardCharsets.UTF_8));
                png.writeTo(socket.getOutputStream());
                return;
            }
            boolean pdf = path.endsWith(".pdf");
            byte[] data = pdf ? pdf() : body.getBytes(StandardCharsets.UTF_8);
            socket.getOutputStream().write(("HTTP/1.1 200 OK\r\nContent-Type: " + (pdf ? "application/pdf" : path.endsWith(".js") ? "text/javascript; charset=utf-8" : "text/html; charset=utf-8")
                + "\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: " + data.length + "\r\n\r\n").getBytes(StandardCharsets.UTF_8));
            socket.getOutputStream().write(data);
        } catch (IOException e) {
            // The browser went away before it read the answer.
        }
    }

    /** Twelve pages with a number on each. */
    private static byte[] pdf() throws IOException {
        PdfDocument document = new PdfDocument();
        Paint paint = new Paint();
        paint.setTextSize(200);
        for (int i = 1; i <= 12; i++) {
            PdfDocument.Page page = document.startPage(new PdfDocument.PageInfo.Builder(595, 842, i).create());
            page.getCanvas().drawText(String.valueOf(i), 180, 450, paint);
            document.finishPage(page);
        }
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        document.writeTo(out);
        document.close();
        return out.toByteArray();
    }

    private static final Instrumentation TEST = InstrumentationRegistry.getInstrumentation();

    /** Presses a button of a dialog the way a person does. */
    private void press(int text) {
        press(TEST.getTargetContext().getString(text));
    }

    private void press(String label) {
        long end = SystemClock.uptimeMillis() + 20_000;
        while (SystemClock.uptimeMillis() < end) {
            AccessibilityNodeInfo window = TEST.getUiAutomation().getRootInActiveWindow();
            if (window != null) {
                dismissSystemDialog(window);
                for (AccessibilityNodeInfo node : window.findAccessibilityNodeInfosByText(label)) {
                    if (label.equalsIgnoreCase(String.valueOf(node.getText())) && node.isEnabled() && node.performAction(AccessibilityNodeInfo.ACTION_CLICK)) return;
                }
            }
            SystemClock.sleep(200);
        }
        AccessibilityNodeInfo window = TEST.getUiAutomation().getRootInActiveWindow();
        throw new AssertionError("no button " + label + " in the window of " + (window == null ? "nobody" : window.getPackageName() + ": " + words(window)));
    }

    private static String words(AccessibilityNodeInfo node) {
        StringBuilder text = new StringBuilder(node.getText() == null ? "" : node.getText() + " | ");
        for (int i = 0; i < node.getChildCount(); i++) if (node.getChild(i) != null) text.append(words(node.getChild(i)));
        return text.toString();
    }

    /** A slow emulator sometimes says that its own home screen does not respond, in front of the app. */
    private static void dismissSystemDialog(AccessibilityNodeInfo window) {
        if (!"android".contentEquals(String.valueOf(window.getPackageName()))) return;
        // The same message about the app itself is a failure and stays.
        String app = TEST.getTargetContext().getString(R.string.app_name);
        if (window.findAccessibilityNodeInfosByText("responding").isEmpty() || !window.findAccessibilityNodeInfosByText(app).isEmpty()) return;
        for (AccessibilityNodeInfo node : window.findAccessibilityNodeInfosByText("Wait")) node.performAction(AccessibilityNodeInfo.ACTION_CLICK);
    }

    /** Draws a window into the Download folder. A screenshot would not show the account. */
    private static void shot(Activity activity, String name) {
        View view = activity.getWindow().getDecorView();
        Bitmap bitmap = Bitmap.createBitmap(view.getWidth(), view.getHeight(), Bitmap.Config.ARGB_8888);
        view.draw(new Canvas(bitmap));
        try {
            Downloads.Target target = Downloads.create(activity, "test-" + name + ".png", "image/png");
            bitmap.compress(Bitmap.CompressFormat.PNG, 100, target.out);
            target.close(true);
        } catch (IOException e) {
            throw new AssertionError(e);
        }
    }

    /** The whole screen, as the user sees it. */
    private static void screen(String name) throws IOException {
        SystemClock.sleep(1000);
        Bitmap bitmap = TEST.getUiAutomation().takeScreenshot();
        Downloads.Target target = Downloads.create(TEST.getTargetContext(), "test-" + name + ".png", "image/png");
        bitmap.compress(Bitmap.CompressFormat.PNG, 100, target.out);
        target.close(true);
    }

    /** A finger on a page, which the engine tells from a click that a script makes. */
    private static void tap(View page) {
        int[] corner = new int[2];
        TEST.runOnMainSync(() -> page.getLocationOnScreen(corner));
        long now = SystemClock.uptimeMillis();
        for (int action : new int[] {MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP}) {
            MotionEvent touch = MotionEvent.obtain(now, SystemClock.uptimeMillis(), action, corner[0] + 200, corner[1] + 600, 0);
            TEST.sendPointerSync(touch);
            touch.recycle();
        }
    }

    private <T> T get(Function<BrowserActivity, T> read) {
        AtomicReference<T> value = new AtomicReference<>();
        app.onActivity(a -> value.set(read.apply(a)));
        return value.get();
    }

    private void waitFor(String what, Function<BrowserActivity, Boolean> check) {
        long end = SystemClock.uptimeMillis() + 30_000;
        while (!get(check)) {
            if (SystemClock.uptimeMillis() > end) {
                throw new AssertionError("timed out: " + what + ", at " + get(a -> a.session.active.url + " '" + a.session.active.title + "'"));
            }
            SystemClock.sleep(100);
        }
    }

    private String eval(String script) {
        AtomicReference<String> result = new AtomicReference<>();
        app.onActivity(a -> a.session.active.view.evaluateJavascript(script, result::set));
        long end = SystemClock.uptimeMillis() + 10_000;
        while (result.get() == null && SystemClock.uptimeMillis() < end) SystemClock.sleep(50);
        return result.get();
    }

    private void waitForEval(String script, String want) {
        long end = SystemClock.uptimeMillis() + 15_000;
        String got;
        while (!want.equals(got = eval(script))) {
            if (SystemClock.uptimeMillis() > end) assertEquals(want, got);
            SystemClock.sleep(100);
        }
    }

    private void open(String path) {
        app.onActivity(a -> a.go(site + "/" + path));
        waitForPage(path);
    }

    private void waitForPage(String path) {
        waitFor(path, a -> {
            Tab tab = a.session.active;
            return tab.view != null && path.equals(tab.title) && tab.url.endsWith("/" + path) && tab.view.getProgress() == 100;
        });
    }

    private long awake(BrowserActivity a) {
        return a.session.tabs.stream().filter(t -> t.view != null).count();
    }

    @Test
    public void navigationAndHistory() {
        assertNull("the start page needs no web view", get(a -> a.session.active.view));
        open("one");
        open("two");
        app.onActivity(BrowserActivity::back);
        waitForPage("one");
        waitFor("history", a -> a.session.store.history("").size() == 2);
        assertEquals("one", get(a -> a.session.store.suggest("one").get(0).title));
        app.onActivity(a -> a.session.store.bookmark(site + "/one", "one"));
        assertTrue(get(a -> a.session.store.suggest("one").get(0).bookmark));
        app.onActivity(a -> a.session.store.remove(true, site + "/one"));
        assertFalse(eval("navigator.userAgent").contains("wv"));
    }

    @Test
    public void homeAndReloadAreInTheToolbar() throws IOException {
        assertFalse("nothing to reload on the start page", get(a -> a.reload.isEnabled() || a.home.isEnabled()));
        open("one");
        open("two");
        waitFor("both buttons", a -> a.home.isShown() && a.home.isEnabled() && a.reload.isShown() && a.reload.isEnabled());
        screen("toolbar");
        eval("window.old=1");
        app.onActivity(a -> a.reload.performClick());
        waitForEval("typeof window.old", "\"undefined\"");
        waitForPage("two");
        app.onActivity(a -> a.address.requestFocus());
        waitFor("room for typing", a -> !a.home.isShown() && !a.reload.isShown());
        app.onActivity(BrowserActivity::closePanel);
        app.onActivity(a -> a.home.performClick());
        assertTrue("the start page in the same tab", get(a -> a.session.active.url.isEmpty() && a.session.active.view == null && a.session.tabs.size() == 1));
        app.onActivity(BrowserActivity::back);
        waitForPage("two");
        assertTrue("the history is still there", get(a -> a.session.active.view.canGoBack()));
    }

    @Test
    public void unusedTabsSleepAndKeepTheirHistory() {
        open("one");
        open("two");
        Tab first = get(a -> a.session.active);
        for (String page : new String[] {"a", "b", "c", "d"}) {
            app.onActivity(a -> a.show(a.addTab(site + "/" + page, false, null)));
            waitForPage(page);
        }
        waitFor("two tabs asleep", a -> awake(a) == 3);
        assertNull(get(a -> first.view));
        app.onActivity(a -> a.show(first));
        waitForPage("two");
        assertTrue("back still works after sleeping", get(a -> first.view.canGoBack()));
    }

    @Test
    public void typedTextKeepsATabAwake() {
        open("one");
        Tab first = get(a -> a.session.active);
        eval("document.body.innerHTML='<input id=i>';document.getElementById('i').value='typed'");
        app.onActivity(a -> a.session.store.settings.edit().putString("memory", "max").commit());
        app.onActivity(a -> a.show(a.addTab(site + "/b", false, null)));
        waitForPage("b");
        SystemClock.sleep(1000);
        assertTrue(get(a -> first.view != null));
    }

    @Test
    public void trackersAreBlockedPerSite() {
        app.onActivity(a -> a.session.blocker.add("localhost"));
        open("ads");
        waitForEval("window.result", "\"failed\"");
        assertEquals(0, ads.get());
        app.onActivity(a -> {
            a.session.blocker.allowed = java.util.Set.of("127.0.0.1");
            a.session.active.view.reload();
        });
        waitForEval("window.result", "\"loaded\"");
        assertEquals(1, ads.get());
    }

    @Test
    public void popupsNeedATap() {
        open("popup");
        SystemClock.sleep(1000);
        assertEquals(1, (int) get(a -> a.session.tabs.size()));
    }

    @Test
    public void privateTabsAreSeparate() {
        if (!Session.hasPrivate()) return;
        open("one");
        eval("document.cookie='normal=1; max-age=9999'");
        int before = get(a -> a.session.store.history("").size());
        app.onActivity(a -> a.show(a.addTab(site + "/secret", true, null)));
        waitForPage("secret");
        assertEquals("\"\"", eval("document.cookie"));
        eval("document.cookie='hidden=1; max-age=9999'");
        assertEquals(before, (int) get(a -> a.session.store.history("").size()));
        app.onActivity(a -> a.close(a.session.active));
        waitForPage("one");
        assertTrue(CookieManager.getInstance().getCookie(site).contains("normal=1"));
        app.onActivity(a -> a.show(a.addTab(site + "/again", true, null)));
        waitForPage("again");
        waitForEval("document.cookie", "\"\"");
    }

    @Test
    public void themeChangeKeepsTheTabs() {
        open("one");
        open("two");
        app.onActivity(a -> a.session.store.settings.edit().putString("theme", "dark").commit());
        app.recreate();
        waitForPage("two");
        waitForEval("matchMedia('(prefers-color-scheme: dark)').matches", "true");
        assertTrue(get(a -> a.session.active.view.canGoBack()));
        app.onActivity(a -> a.session.store.settings.edit().putString("theme", "light").commit());
        app.recreate();
        waitForPage("two");
        waitForEval("matchMedia('(prefers-color-scheme: dark)').matches", "false");
    }

    @Test
    public void gamblingAdvertisementsAreHidden() {
        open("news");
        waitForEval("shown()", "\"text,plain\"");
        waitForEval("window.open('https://ufa168.example/')===null", "true");
        app.onActivity(a -> {
            a.session.store.settings.edit().putBoolean("block", false).commit();
            a.session.applySettings();
            a.block(a.session.active);
        });
        waitForEval("shown()", "\"text,plain,box,frame\"");
    }

    @Test
    public void asksBeforeGamblingSites() throws IOException {
        open("news");
        // Over the whole page, so that the finger hits it. Clicks that a script makes do not open such sites at all.
        eval("document.getElementById('plain').style='position:fixed;inset:0;background:#fce'");
        SystemClock.sleep(500);
        tap(get(a -> a.session.active.view));
        waitFor("warning after a link", a -> a.session.active.crime != null && a.findViewById(R.id.warning) != null);
        screen("gambling-warning");
        press(R.string.crime_leave);
        waitForPage("news");
        waitFor("no warning", a -> a.session.active.crime == null && a.findViewById(R.id.warning) == null);
        String site = "https://word888.example/";
        String body = "<title>WORD888</title><p>สล็อต บาคาร่า สมัครสมาชิก</p>";
        app.onActivity(a -> a.session.active.view.loadDataWithBaseURL(site, body, "text/html", "utf-8", site));
        waitFor("warning about the page", a -> a.session.active.scanned != null && a.findViewById(R.id.warning) != null);
        press(R.string.crime_pass_odd);
        waitFor("let through", a -> a.session.active.crime == null && a.findViewById(R.id.warning) == null);
        app.onActivity(a -> {
            a.session.store.settings.edit().putBoolean("gambling", false).commit();
            a.session.applySettings();
        });
        assertFalse(get(a -> a.session.crime.stops("ufa168.example")));
        app.onActivity(a -> {
            a.session.store.settings.edit().putBoolean("gambling", true).commit();
            a.session.applySettings();
        });
        assertTrue(get(a -> a.session.crime.stops("ufa168.example")));
    }

    @Test
    public void stopsAtFraudSites() throws IOException {
        open("news");
        app.onActivity(a -> a.go("https://crime.ingun.example/login"));
        waitFor("warning", a -> a.session.active.crime != null && a.findViewById(R.id.warning) != null);
        screen("crime");
        press(R.string.crime_leave);
        waitForPage("news");
        waitFor("no warning", a -> a.session.active.crime == null && a.findViewById(R.id.warning) == null);
        eval("document.getElementById('scam').click()");
        waitFor("warning after a link", a -> a.session.active.crime != null && a.findViewById(R.id.warning) != null);
        press(R.string.crime_pass);
        waitFor("let through", a -> a.session.active.crime == null && a.session.active.url.contains("crime.ingun.example"));
        assertTrue(get(a -> a.session.store.history("crime.ingun").size()) <= 1);
    }

    /** As with IngUn Antivirus, which gives the browser such rules. */
    @Test
    public void scansSitesThatNoListKnows() throws Exception {
        open("news");
        Lookalike rules = new Lookalike(new org.json.JSONObject("{\"lures\":[\"login\"],\"brands\":[{\"name\":\"ธนาคารกสิกรไทย (KBank)\",\"words\":[\"kasikornbank\"],\"titles\":[\"kasikornbank\"],\"sites\":[\"kasikornbank.com\"]}]}"));
        app.onActivity(a -> {
            a.session.crime.scanFor(rules);
            a.go("https://kasikornbank-login.example/");
        });
        waitFor("warning about the name", a -> a.session.active.crime != null && a.findViewById(R.id.warning) != null);
        screen("scan-name");
        press(R.string.crime_leave);
        waitForPage("news");
        waitFor("no warning", a -> a.session.active.crime == null && a.findViewById(R.id.warning) == null);
        String site = "https://shop.example/";
        app.onActivity(a -> a.session.active.view.loadDataWithBaseURL(site, "<title>KasikornBank</title><input type=password>", "text/html", "utf-8", site));
        waitFor("warning about the page", a -> a.session.active.scanned != null && a.findViewById(R.id.warning) != null);
        press(R.string.crime_pass_odd);
        waitFor("let through", a -> a.session.active.crime == null && a.findViewById(R.id.warning) == null);
        app.onActivity(a -> a.scan(a.session.active));
        android.os.SystemClock.sleep(1000);
        assertTrue(get(a -> a.session.active.crime == null));
        app.onActivity(a -> a.session.crime.scanFor(null));
    }

    @Test
    public void asksBeforeItKeepsPasswords() throws IOException {
        app.onActivity(a -> a.session.store.settings.edit().remove("consent").commit());
        app.recreate();
        screen("consent");
        press(R.string.consent_no);
        waitFor("answer", a -> Consent.asked(a.session.store));
        assertFalse(get(a -> Consent.given(a.session.store)));

        app.onActivity(a -> a.session.store.settings.edit().putString("consent", "yes").commit());
        app.onActivity(a -> a.session.account.create("แมว", "a long password", error -> assertEquals(0, (int) error)));
        waitFor("account", a -> a.session.account.open() != null);
        app.onActivity(a -> Consent.stop(a, a::showSettings));
        screen("stop-keeping");
        press(R.string.stop_cancel);
        assertTrue(get(a -> a.session.account.exists() && Consent.given(a.session.store)));
        app.onActivity(a -> Consent.stop(a, a::showSettings));
        press(R.string.stop_agree);
        press(R.string.stop_yes);
        waitFor("deleted", a -> !a.session.account.exists() && !Consent.given(a.session.store));
        assertFalse(get(a -> new java.io.File(a.getFilesDir(), "account.ingun").exists()));
        app.onActivity(BrowserActivity::closePanel);
    }

    @Test
    public void accountSavesAndFillsLogins() {
        app.onActivity(a -> {
            a.session.account.delete();
            a.session.store.settings.edit().putString("consent", "yes").commit();
            a.showAccount();
        });
        TEST.waitForIdleSync();
        app.onActivity(a -> shot(a, "account-start"));
        app.onActivity(a -> a.session.account.create("แมว", "a long password", error -> assertEquals(0, (int) error)));
        waitFor("account", a -> a.session.account.open() != null);
        app.onActivity(a -> a.showAccount());
        TEST.waitForIdleSync();
        app.onActivity(a -> shot(a, "account-code"));
        String code = get(a -> a.session.account.code);
        app.onActivity(a -> {
            a.session.account.code = null;
            a.closePanel();
            a.watchLogins();
        });

        open("login");
        app.onActivity(a -> a.session.active.view.requestFocus());
        eval("document.querySelector('[name=user]').focus()");
        TEST.sendStringSync("me");
        waitForEval("document.querySelector('[name=user]').value", "\"me\"");
        eval("document.querySelector('[name=secret]').focus()");
        TEST.sendStringSync("s3cret");
        waitForEval("document.querySelector('[name=secret]').value", "\"s3cret\"");
        TEST.sendKeyDownUpSync(KeyEvent.KEYCODE_ENTER);
        press(R.string.save);
        waitFor("saved", a -> a.session.account.open().entries().length() == 1);
        assertEquals("s3cret", get(a -> a.session.account.open().entries().optJSONObject(0).optString("secret")));

        open("login");
        waitFor("password field", a -> a.session.active.hasLogin);
        app.onActivity(a -> a.accounts().fillIn(a.session.active));
        waitForEval("document.querySelector('[name=user]').value+document.querySelector('[name=secret]').value", "\"mes3cret\"");
        app.onActivity(a -> a.showAccount());
        TEST.waitForIdleSync();
        app.onActivity(a -> shot(a, "account"));

        app.onActivity(a -> {
            a.closePanel();
            a.session.account.lock();
        });
        AtomicInteger answer = new AtomicInteger(-1);
        app.onActivity(a -> a.session.account.unlock(Vault.PASSWORD, "wrong", answer::set));
        waitFor("answer", a -> answer.get() >= 0);
        assertEquals(R.string.account_wrong, answer.getAndSet(-1));
        assertNull(get(a -> a.session.account.open()));
        app.onActivity(a -> a.session.account.unlock(Vault.RECOVERY, code, answer::set));
        waitFor("answer", a -> answer.get() >= 0);
        assertEquals(0, answer.get());
        app.onActivity(a -> a.session.account.delete());
    }

    @Test
    public void capturesTheWholePage() throws IOException {
        open("tall");
        AtomicReference<Uri> saved = new AtomicReference<>();
        app.onActivity(a -> a.capture(a.session.active, true, false, saved::set));
        waitFor("picture", a -> saved.get() != null);
        press(R.string.close);
        Bitmap picture;
        try (InputStream in = TEST.getTargetContext().getContentResolver().openInputStream(saved.get())) {
            picture = BitmapFactory.decodeStream(in);
        }
        float scale = picture.getHeight() / 3000f;
        assertEquals(picture.getWidth(), get(a -> a.session.active.view.getWidth()), 0);
        for (int band = 0; band < 6; band++) {
            for (int y : new int[] {30, 250, 470}) {
                int color = picture.getPixel(picture.getWidth() / 2, Math.round((band * 500 + y) * scale));
                assertEquals("at " + band + ", " + y, band % 2 == 0 ? 0xffff0000 : 0xff0000ff, color);
            }
        }
        assertEquals("the fixed bar is there once", 0xff00ff00, picture.getPixel(50, Math.round(10 * scale)));
        waitForEval("getComputedStyle(document.querySelector('header')).visibility", "\"visible\"");

        AtomicReference<Uri> pdf = new AtomicReference<>();
        app.onActivity(a -> a.capture(a.session.active, true, true, pdf::set));
        waitFor("pdf", a -> pdf.get() != null);
        press(R.string.close);
        try (ParcelFileDescriptor file = TEST.getTargetContext().getContentResolver().openFileDescriptor(pdf.get(), "r"); PdfRenderer reader = new PdfRenderer(file)) {
            assertEquals(1, reader.getPageCount());
        }
    }

    @Test
    public void pdfFilesOpenInTheApp() throws IOException {
        Instrumentation.ActivityMonitor monitor = TEST.addMonitor(PdfActivity.class.getName(), null, false);
        open("one");
        eval("location.href='/book.pdf'");
        PdfActivity viewer = (PdfActivity) monitor.waitForActivityWithTimeout(20_000);
        assertNotNull("the viewer opened", viewer);
        waitForPdf(viewer, 0);
        TEST.runOnMainSync(() -> {
            assertEquals(12, viewer.pages.count());
            shot(viewer, "pdf");
            viewer.pages.goTo(7);
        });
        waitForPdf(viewer, 7);
        TEST.runOnMainSync(() -> {
            viewer.pages.zoomTo(3, 300, 300);
            assertFalse("pages far away are forgotten", viewer.pages.shows(0) && viewer.pages.shows(7) && viewer.pages.shows(3));
        });
        SystemClock.sleep(1500);
        TEST.runOnMainSync(() -> shot(viewer, "pdf-zoom"));
        TEST.runOnMainSync(viewer::finish);
        TEST.removeMonitor(monitor);
        monitor = TEST.addMonitor(PdfActivity.class.getName(), null, false);

        // Another app hands over a file.
        Uri[] uri = {null};
        app.onActivity(a -> {
            try {
                Downloads.Target target = Downloads.create(a, "other.pdf", "application/pdf");
                target.out.write(pdf());
                target.close(true);
                uri[0] = target.uri;
            } catch (IOException e) {
                throw new AssertionError(e);
            }
        });
        TEST.getTargetContext().startActivity(new Intent(Intent.ACTION_VIEW).setDataAndType(uri[0], "application/pdf")
            .setPackage(TEST.getTargetContext().getPackageName()).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_GRANT_READ_URI_PERMISSION));
        PdfActivity second = (PdfActivity) monitor.waitForActivityWithTimeout(20_000);
        assertNotNull(second);
        waitForPdf(second, 0);
        TEST.runOnMainSync(second::finish);
        TEST.removeMonitor(monitor);
    }

    private void waitForPdf(PdfActivity viewer, int page) {
        long end = SystemClock.uptimeMillis() + 20_000;
        while (!viewer.pages.shows(page)) {
            assertTrue("page " + page, SystemClock.uptimeMillis() < end);
            SystemClock.sleep(100);
        }
    }

    @Test
    public void websitesGoOnTheHomeScreen() throws IOException {
        open("app");
        String start = site + "/app?home";
        ShortcutManager shortcuts = TEST.getTargetContext().getSystemService(ShortcutManager.class);
        app.onActivity(a -> WebApp.offer(a, a.session.active));
        SystemClock.sleep(3000);
        screen("app-offer");
        press(R.string.pin_add);
        SystemClock.sleep(3000);
        screen("app-launcher");
        press("Add to home screen");
        long end = SystemClock.uptimeMillis() + 20_000;
        while (shortcuts.getPinnedShortcuts().stream().noneMatch(s -> s.getId().equals(WebApp.id(start)) && "Red App".contentEquals(s.getShortLabel()))) {
            assertTrue("the icon is on the home screen", SystemClock.uptimeMillis() < end);
            SystemClock.sleep(200);
        }
        Bitmap icon = BitmapFactory.decodeFile(WebApp.picture(TEST.getTargetContext(), start).getPath());
        assertEquals("the site's own icon", 0xffc81e3c, icon.getPixel(216, 216));
    }

    private AppActivity startApp(String start) {
        Instrumentation.ActivityMonitor monitor = TEST.addMonitor(AppActivity.class.getName(), null, false);
        TEST.getTargetContext().startActivity(WebApp.intent(TEST.getTargetContext(), start, "Red App").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        AppActivity window = (AppActivity) monitor.waitForActivityWithTimeout(20_000);
        TEST.removeMonitor(monitor);
        assertNotNull(window);
        return window;
    }

    private static void waitUntil(String what, java.util.function.BooleanSupplier check) {
        waitUntil(what, null, check);
    }

    private static void waitUntil(String what, AppActivity window, java.util.function.BooleanSupplier check) {
        long end = SystemClock.uptimeMillis() + 20_000;
        boolean[] done = {false};
        while (!done[0]) {
            TEST.runOnMainSync(() -> done[0] = check.getAsBoolean());
            if (!done[0] && SystemClock.uptimeMillis() > end) {
                String[] state = {""};
                if (window != null) TEST.runOnMainSync(() -> state[0] = describe(window));
                throw new AssertionError("timed out: " + what + state[0]);
            }
            SystemClock.sleep(100);
        }
    }

    private static String describe(AppActivity window) {
        Tab tab = window.session.active;
        WebBackForwardList list = tab.view.copyBackForwardList();
        StringBuilder text = new StringBuilder(", at " + tab.url + " " + tab.view.getProgress() + "%, bar " + window.bar.getVisibility() + ", history " + list.getCurrentIndex() + " of");
        for (int i = 0; i < list.getSize(); i++) text.append(' ').append(list.getItemAtIndex(i).getUrl());
        return text.toString();
    }

    private static boolean at(AppActivity window, String path) {
        Tab tab = window.session.active;
        return tab != null && tab.view != null && tab.url.endsWith(path) && tab.view.getProgress() == 100;
    }

    @Test
    public void webAppsHaveAWindowOfTheirOwn() throws IOException {
        open("one");
        eval("document.cookie='shared=1; max-age=9999'");
        int tabs = get(a -> a.session.tabs.size());
        AppActivity window = startApp(site + "/app");
        waitUntil("the app", () -> at(window, "/app") && window.bar.getVisibility() == View.GONE);
        waitUntil("the color of the app", () -> window.column.getBackground() instanceof ColorDrawable back && back.getColor() == 0xffc81e3c);
        assertEquals("the browser's tabs stay", tabs, Session.get(window).tabs.size());
        screen("app-window");

        // A tap, because the engine treats pages that a script left on its own differently.
        tap(window.session.active.view);
        waitUntil("the address of another site", () -> at(window, "/other") && window.bar.getVisibility() == View.VISIBLE);
        TEST.runOnMainSync(() -> assertEquals("localhost", window.address.getText().toString()));
        screen("app-outside");
        TEST.runOnMainSync(window::comeBack);
        waitUntil("back in the app", window, () -> at(window, "/app") && window.bar.getVisibility() == View.GONE);
        // The same after a script left the app.
        TEST.runOnMainSync(() -> window.session.active.view.evaluateJavascript("document.links[1].click()", null));
        waitUntil("another site again", window, () -> at(window, "/other") && window.bar.getVisibility() == View.VISIBLE);
        TEST.runOnMainSync(window::comeBack);
        waitUntil("back in the app again", window, () -> at(window, "/app") && window.bar.getVisibility() == View.GONE);
        AtomicReference<String> cookie = new AtomicReference<>("");
        TEST.runOnMainSync(() -> window.session.active.view.evaluateJavascript("document.cookie", cookie::set));
        waitUntil("the login of the browser", () -> cookie.get().contains("shared=1"));

        // The icon again: the same window, still on the same page.
        int task = window.getTaskId();
        TEST.getTargetContext().startActivity(WebApp.intent(TEST.getTargetContext(), site + "/app", "Red App").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
        SystemClock.sleep(1500);
        assertFalse(window.isDestroyed());
        assertEquals(task, window.getTaskId());

        AppActivity other = startApp(site + "/two");
        waitUntil("a second app", () -> at(other, "/two"));
        assertTrue("each app is on its own in the recent apps", other.getTaskId() != task);
        TEST.runOnMainSync(() -> {
            other.finishAndRemoveTask();
            window.finishAndRemoveTask();
        });
    }

    @Test
    public void webAppsSayWhenTheyAreOffline() throws IOException {
        AppActivity window = startApp("http://127.0.0.1:1/");
        String note = TEST.getTargetContext().getString(R.string.app_offline, "127.0.0.1");
        long end = SystemClock.uptimeMillis() + 20_000;
        while (true) {
            AccessibilityNodeInfo root = TEST.getUiAutomation().getRootInActiveWindow();
            if (root != null && !root.findAccessibilityNodeInfosByText(note).isEmpty()) break;
            assertTrue(note, SystemClock.uptimeMillis() < end);
            SystemClock.sleep(200);
        }
        screen("app-offline");
        TEST.runOnMainSync(window::finishAndRemoveTask);
    }

    @Test
    public void asksWhereFilesGo() throws IOException {
        app.onActivity(a -> a.session.store.settings.edit().putBoolean("ask_where", true).commit());
        open("one");
        eval("const a=document.createElement('a');a.href='/icon.png';a.download='chosen.png';a.click()");
        SystemClock.sleep(3000);
        screen("app-where");
        press("Save");
        waitFor("a place", a -> !a.session.store.text("last_place", "").isEmpty());
        Uri place = Uri.parse(get(a -> a.session.store.text("last_place", "")));
        waitFor("the file", a -> {
            try (InputStream in = a.getContentResolver().openInputStream(place)) {
                return BitmapFactory.decodeStream(in) != null;
            } catch (IOException | SecurityException e) {
                return false;
            }
        });
    }

    private static java.util.List<View> described(Activity activity, int text) {
        java.util.ArrayList<View> found = new java.util.ArrayList<>();
        activity.getWindow().getDecorView().findViewsWithText(found, activity.getString(text), View.FIND_VIEWS_WITH_CONTENT_DESCRIPTION);
        return found;
    }

    @Test
    public void downloadsGoToOtherApps() throws IOException {
        open("one");
        eval("const a=document.createElement('a');a.href='/icon.png';a.download='picture.png';a.click()");
        android.app.DownloadManager downloads = TEST.getTargetContext().getSystemService(android.app.DownloadManager.class);
        AtomicReference<Uri> file = new AtomicReference<>();
        waitFor("the file", a -> {
            try (android.database.Cursor row = downloads.query(new android.app.DownloadManager.Query().setFilterByStatus(android.app.DownloadManager.STATUS_SUCCESSFUL))) {
                if (!row.moveToFirst()) return false;
                file.set(downloads.getUriForDownloadedFile(row.getLong(row.getColumnIndexOrThrow(android.app.DownloadManager.COLUMN_ID))));
                return file.get() != null;
            }
        });
        app.onActivity(a -> new DownloadList(a).show());
        SystemClock.sleep(1000);
        screen("app-downloads");
        waitFor("the row", a -> !described(a, R.string.more).isEmpty());
        app.onActivity(a -> described(a, R.string.more).get(0).performClick());
        SystemClock.sleep(1000);
        screen("app-download-tasks");
        TEST.getUiAutomation().performGlobalAction(android.accessibilityservice.AccessibilityService.GLOBAL_ACTION_BACK);

        // Clearing the list keeps the file.
        app.onActivity(a -> {
            java.util.ArrayList<View> clear = new java.util.ArrayList<>();
            a.getWindow().getDecorView().findViewsWithText(clear, a.getString(R.string.downloads_clear), View.FIND_VIEWS_WITH_TEXT);
            clear.get(0).performClick();
        });
        press(R.string.clear);
        waitFor("an empty list", a -> described(a, R.string.more).isEmpty());
        try (InputStream in = TEST.getTargetContext().getContentResolver().openInputStream(file.get())) {
            assertTrue(BitmapFactory.decodeStream(in) != null);
        }
        screen("app-downloads-empty");

        java.util.Set<Addons> all = new java.util.HashSet<>(java.util.Arrays.asList(Addons.values()));
        java.util.List<Addons.Task> song = Addons.tasks(all, "song.mp3", file.get(), "audio/mpeg");
        assertEquals(java.util.Arrays.asList(R.string.addon_scan, R.string.addon_play, R.string.addon_pack, R.string.addon_show),
            song.stream().map(t -> t.name).collect(java.util.stream.Collectors.toList()));
        for (Addons.Task task : song.subList(0, 3)) {
            assertEquals(file.get(), task.intent.getClipData().getItemAt(0).getUri());
            assertTrue((task.intent.getFlags() & android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION) != 0);
        }
        assertEquals("com.ingun.media", song.get(1).intent.getComponent().getPackageName());
        assertTrue(song.get(3).intent.getStringExtra("ingun.path").endsWith("/Download"));
        assertEquals(R.string.addon_extract, Addons.tasks(all, "a.zip", file.get(), null).get(1).name);
        assertTrue(Addons.tasks(java.util.Collections.emptySet(), "a.zip", file.get(), null).isEmpty());
    }

    /** Stands in for IngUn Downloader. */
    private static final class Downloader extends Instrumentation.ActivityMonitor {
        final java.util.List<JSONObject> jobs = new java.util.concurrent.CopyOnWriteArrayList<>();
        /** Without one, the app closes without an answer. */
        volatile String answer;

        @Override
        public Instrumentation.ActivityResult onStartActivity(Intent intent) {
            if (!Handoff.ADD.equals(intent.getAction())) return null;
            assertEquals("com.ingun.downloader", intent.getComponent().getPackageName());
            try {
                jobs.add(new JSONObject(intent.getStringExtra("ingun.job")));
            } catch (JSONException e) {
                throw new AssertionError(e);
            }
            return answer == null ? new Instrumentation.ActivityResult(Activity.RESULT_CANCELED, null)
                : new Instrumentation.ActivityResult(Activity.RESULT_OK, new Intent().putExtra("ingun.answer", answer));
        }

        JSONObject next(String kind) {
            long end = SystemClock.uptimeMillis() + 20_000;
            while (jobs.isEmpty() && SystemClock.uptimeMillis() < end) SystemClock.sleep(50);
            assertFalse("no job for IngUn Downloader", jobs.isEmpty());
            JSONObject job = jobs.remove(0);
            assertEquals(kind, job.optString("kind"));
            return job;
        }
    }

    /** How many downloads the browser itself has started. */
    private static int ownDownloads() {
        android.app.DownloadManager downloads = TEST.getTargetContext().getSystemService(android.app.DownloadManager.class);
        try (android.database.Cursor rows = downloads.query(new android.app.DownloadManager.Query())) {
            return rows.getCount();
        }
    }

    private void download() {
        eval("{const a=document.createElement('a');a.href='/icon.png';a.download='handed.png';a.click()}");
    }

    @Test
    public void downloadsGoToIngUnDownloaderWhenTheUserWantsIt() throws Exception {
        Handoff.pretend = true;
        Downloader downloader = new Downloader();
        TEST.addMonitor(downloader);
        try {
            open("one");
            eval("document.cookie='visit=1'");
            int before = ownDownloads();
            download();
            SystemClock.sleep(1000);
            screen("app-downloader");
            assertTrue("nothing is sent before the user agrees", downloader.jobs.isEmpty());
            downloader.answer = "{\"v\":1,\"state\":\"accepted\",\"token\":\"abc\"}";
            press(R.string.hand_always);
            assertTrue(downloader.next("state").getBoolean("default"));
            JSONObject job = downloader.next("file");
            assertEquals(site + "/icon.png", job.getString("url"));
            assertEquals(site + "/one", job.getString("referrer"));
            assertTrue(job.getString("name"), job.getString("name").endsWith(".png"));
            assertTrue(job.getString("cookie"), job.getString("cookie").contains("visit=1"));
            assertFalse(job.getBoolean("private"));

            downloader.answer = "{\"v\":1,\"state\":\"cancelled\"}";
            download();
            assertEquals("abc", downloader.next("file").getString("token"));
            SystemClock.sleep(1000);
            assertEquals("the browser stays out of it", before, ownDownloads());

            downloader.answer = null;
            download();
            downloader.next("file");
            waitFor("the browser's own download", a -> ownDownloads() == before + 1);

            app.onActivity(a -> Handoff.set(a, "no"));
            assertFalse(downloader.next("state").getBoolean("default"));
            download();
            waitFor("the browser's own download", a -> ownDownloads() == before + 2);
            assertTrue(downloader.jobs.isEmpty());

            app.onActivity(a -> {
                a.session.store.settings.edit().putString(Handoff.SETTING, "always").commit();
                a.show(a.addTab(site + "/two", true, null));
            });
            waitForPage("two");
            download();
            waitFor("a private download", a -> ownDownloads() == before + 3);
            assertTrue(downloader.jobs.isEmpty());
        } finally {
            TEST.removeMonitor(downloader);
        }
    }

    @Test
    public void videosInPagesGoToIngUnDownloader() throws Exception {
        Handoff.pretend = true;
        Downloader downloader = new Downloader();
        downloader.answer = "{\"v\":1,\"state\":\"accepted\"}";
        TEST.addMonitor(downloader);
        try {
            open("video");
            waitFor("the video", a -> a.session.active.media.size() == 1);
            assertTrue("only the user hands one over", downloader.jobs.isEmpty());
            app.onActivity(a -> a.showMedia(a.session.active));
            press("film.mp4 · localhost");
            JSONObject job = downloader.next("media");
            assertTrue(job.getString("url").endsWith("/film.mp4?key=1"));
            assertEquals("another site gets only the origin", site + "/", job.getString("referrer"));
            assertEquals(site + "/video", job.getString("page"));
            open("one");
            assertEquals(0, (int) get(a -> a.session.active.media.size()));
        } finally {
            TEST.removeMonitor(downloader);
        }
    }

    @Test
    public void importsFiles() {
        int before = get(a -> a.session.store.bookmarks("").size());
        app.onActivity(a -> a.importFile("<!DOCTYPE NETSCAPE-Bookmark-file-1><DL><DT><A HREF=\"https://import.example/?a=1&amp;b=2\" ADD_DATE=\"1\">A &amp; B</A></DL>"));
        assertEquals(before + 1, (int) get(a -> a.session.store.bookmarks("").size()));
        assertEquals("A & B", get(a -> a.session.store.bookmarks("import.example").get(0).title));
        app.onActivity(a -> a.session.store.remove(true, "https://import.example/?a=1&b=2"));
    }

    @Test
    public void panelsOpenAndClose() {
        open("one");
        app.onActivity(BrowserActivity::showTabs);
        app.onActivity(BrowserActivity::back);
        app.onActivity(a -> a.showList(false));
        app.onActivity(a -> a.showList(true));
        app.onActivity(a -> new DownloadList(a).show());
        app.onActivity(BrowserActivity::showSettings);
        app.onActivity(BrowserActivity::back);
        app.onActivity(BrowserActivity::openFind);
        app.onActivity(BrowserActivity::back);
        assertEquals("one", get(a -> a.session.active.title));
        app.onActivity(BrowserActivity::clearData);
        assertEquals(0, (int) get(a -> a.session.store.history("").size()));
    }
}
