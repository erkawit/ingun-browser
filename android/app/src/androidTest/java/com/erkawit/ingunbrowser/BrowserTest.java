package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import android.os.SystemClock;
import android.webkit.CookieManager;
import androidx.test.core.app.ActivityScenario;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.Function;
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
        app = ActivityScenario.launch(BrowserActivity.class);
        app.onActivity(a -> {
            a.session.store.settings.edit().clear().commit();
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
            }
            byte[] data = body.getBytes(StandardCharsets.UTF_8);
            socket.getOutputStream().write(("HTTP/1.1 200 OK\r\nContent-Type: " + (path.endsWith(".js") ? "text/javascript" : "text/html")
                + "; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: " + data.length + "\r\n\r\n").getBytes(StandardCharsets.UTF_8));
            socket.getOutputStream().write(data);
        } catch (IOException e) {
            // The browser went away before it read the answer.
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
    public void panelsOpenAndClose() {
        open("one");
        app.onActivity(BrowserActivity::showTabs);
        app.onActivity(BrowserActivity::back);
        app.onActivity(a -> a.showList(false));
        app.onActivity(a -> a.showList(true));
        app.onActivity(BrowserActivity::showSettings);
        app.onActivity(BrowserActivity::back);
        app.onActivity(BrowserActivity::openFind);
        app.onActivity(BrowserActivity::back);
        assertEquals("one", get(a -> a.session.active.title));
        app.onActivity(BrowserActivity::clearData);
        assertEquals(0, (int) get(a -> a.session.store.history("").size()));
    }
}
