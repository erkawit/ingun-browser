package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;
import static org.junit.Assume.assumeTrue;

import android.app.Instrumentation;
import android.graphics.Bitmap;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;
import androidx.test.core.app.ActivityScenario;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import java.io.BufferedReader;
import java.io.File;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.MessageDigest;
import java.util.function.BooleanSupplier;
import org.junit.After;
import org.junit.Before;
import org.junit.Test;
import org.junit.runner.RunWith;

/** Updates the app from a small web server inside the test. */
@RunWith(AndroidJUnit4.class)
public class UpdateTest {
    private static final Instrumentation TEST = InstrumentationRegistry.getInstrumentation();
    private ServerSocket server;
    private ActivityScenario<BrowserActivity> app;
    private volatile String version = "99.0.0";
    private volatile String safe = "0.0.1";
    private volatile byte[] file = "not really an app".getBytes(StandardCharsets.UTF_8);
    private volatile byte[] sent = file;

    @Before
    public void start() throws IOException {
        server = new ServerSocket(0, 50, InetAddress.getByAddress(new byte[] {127, 0, 0, 1}));
        new Thread(() -> {
            while (!server.isClosed()) {
                try (Socket socket = server.accept()) {
                    answer(socket);
                } catch (Exception e) {
                    // The test ended, or the app went away.
                }
            }
        }).start();
        TEST.getTargetContext().getSharedPreferences("settings", 0).edit().clear().putString("consent", "no").commit();
        TEST.runOnMainSync(Updates::restart);
        clear();
        Updates.base = "http://127.0.0.1:" + server.getLocalPort();
    }

    @After
    public void stop() throws IOException {
        Updates.base = null;
        if (app != null) app.close();
        TEST.runOnMainSync(Updates::restart);
        clear();
        server.close();
    }

    private static File folder() {
        return new File(TEST.getTargetContext().getNoBackupFilesDir(), "update");
    }

    private static void clear() {
        File[] files = folder().listFiles();
        if (files != null) for (File file : files) file.delete();
    }

    private void answer(Socket socket) throws Exception {
        BufferedReader in = new BufferedReader(new InputStreamReader(socket.getInputStream()));
        String path = in.readLine().split(" ")[1];
        while (!in.readLine().isEmpty()) {}
        byte[] data = null;
        if (path.equals("/latest/download/update.json")) {
            StringBuilder sum = new StringBuilder();
            for (byte b : MessageDigest.getInstance("SHA-256").digest(file)) sum.append(String.format("%02x", b & 0xff));
            data = ("{\"version\":\"" + version + "\",\"safe\":\"" + safe + "\",\"date\":\"2026-12-28\",\"notes\":{\"en\":[{\"title\":\"Easier to use\",\"items\":[\"Updates inside the app on Android too\"]}]},"
                + "\"files\":{\"android\":{\"name\":\"app.apk\",\"size\":" + file.length + ",\"sha256\":\"" + sum + "\"}}}").getBytes(StandardCharsets.UTF_8);
        } else if (path.equals("/download/v" + version + "/app.apk")) {
            data = sent;
        }
        OutputStream out = socket.getOutputStream();
        out.write(("HTTP/1.1 " + (data == null ? "404 Not Found" : "200 OK") + "\r\nConnection: close\r\nContent-Length: " + (data == null ? 0 : data.length) + "\r\n\r\n").getBytes(StandardCharsets.UTF_8));
        if (data != null) out.write(data);
        out.flush();
    }

    private Updates updates() {
        Updates[] found = new Updates[1];
        TEST.runOnMainSync(() -> found[0] = Updates.get(TEST.getTargetContext()));
        return found[0];
    }

    private void open() {
        app = ActivityScenario.launch(BrowserActivity.class);
    }

    private void check() {
        app.onActivity(a -> Updates.get(a).check(text -> {}));
    }

    private static void waitFor(String what, BooleanSupplier check) {
        long end = SystemClock.uptimeMillis() + 30_000;
        while (!check.getAsBoolean()) {
            if (SystemClock.uptimeMillis() > end) throw new AssertionError("waited too long for " + what);
            SystemClock.sleep(100);
        }
    }

    private static String text(int id, Object... values) {
        return TEST.getTargetContext().getString(id, values);
    }

    /** Something with this text on the screen, in the app or in Android's own windows. */
    private static AccessibilityNodeInfo find(String text, boolean system) {
        AccessibilityNodeInfo window = TEST.getUiAutomation().getRootInActiveWindow();
        if (window == null || system == TEST.getTargetContext().getPackageName().contentEquals(String.valueOf(window.getPackageName()))) return null;
        for (AccessibilityNodeInfo node : window.findAccessibilityNodeInfosByText(text)) {
            if (text.equalsIgnoreCase(String.valueOf(node.getText())) && node.isVisibleToUser()) return node;
        }
        return null;
    }

    private static void see(String text) {
        waitFor(text, () -> find(text, false) != null);
    }

    private static void press(String text, boolean system) {
        waitFor("the button " + text, () -> {
            AccessibilityNodeInfo node = find(text, system);
            return node != null && node.isEnabled() && node.performAction(AccessibilityNodeInfo.ACTION_CLICK);
        });
    }

    private static void screen(String name) throws IOException {
        SystemClock.sleep(1000);
        Bitmap bitmap = TEST.getUiAutomation().takeScreenshot();
        Downloads.Target target = Downloads.create(TEST.getTargetContext(), "test-" + name + ".png", "image/png");
        bitmap.compress(Bitmap.CompressFormat.PNG, 100, target.out);
        target.close(true);
    }

    @Test
    public void saysWhenThereIsNothingNew() {
        version = "0.0.1";
        open();
        int[] answer = {0};
        app.onActivity(a -> Updates.get(a).check(text -> answer[0] = text));
        waitFor("an answer", () -> answer[0] != 0);
        assertEquals(R.string.update_none, answer[0]);
        assertNull(updates().release());
    }

    @Test
    public void loadsAnUpdateAndAsksAgainAtTheNextStart() throws IOException {
        open();
        check();
        see(text(R.string.update_new));
        see("Easier to use");
        screen("update-found");
        press(text(R.string.update_get), false);
        see(text(R.string.update_ready));
        screen("update-ready");
        assertEquals(Updates.Step.READY, updates().step());
        press(text(R.string.close), false);

        app.close();
        TEST.runOnMainSync(Updates::restart);
        open();
        see(text(R.string.update_ready));
    }

    @Test
    public void refusesAFileThatIsNotTheOneInTheList() throws IOException {
        sent = "not really an ape".getBytes(StandardCharsets.UTF_8);
        open();
        check();
        press(text(R.string.update_get), false);
        see(text(R.string.update_retry));
        screen("update-failed");
        assertFalse(new File(folder(), "app.apk").exists());
        assertFalse(new File(folder(), "release.json").exists());
        sent = file;
        press(text(R.string.update_retry), false);
        see(text(R.string.update_ready));
        assertTrue(new File(folder(), "app.apk").exists());
    }

    @Test
    public void anUrgentUpdateStaysUntilItFails() throws IOException {
        safe = "99.0.0";
        sent = new byte[0];
        open();
        // It loads by itself.
        check();
        see(text(R.string.update_without));
        screen("update-urgent");
        assertTrue(updates().isBlocking());
        assertNull(find(text(R.string.close), false));
        press(text(R.string.update_without), false);
        waitFor("the way on", () -> !updates().isBlocking());
        assertNotNull(updates().release());
    }

    /** Replaces this very app, which also ends the test. update.sh runs it and looks at what is installed afterwards. */
    @Test
    public void installsTheNewVersion() throws IOException {
        String path = InstrumentationRegistry.getArguments().getString("update");
        assumeTrue(path != null);
        file = sent = Files.readAllBytes(new File(path).toPath());
        open();
        check();
        press(text(R.string.update_get), false);
        see(text(R.string.update_ready));
        press(text(R.string.update_now), false);
        waitFor("Android's question", () -> find("Update", true) != null);
        screen("update-system");
        press("Update", true);
        SystemClock.sleep(60_000);
        throw new AssertionError("the app is still the old one");
    }
}
