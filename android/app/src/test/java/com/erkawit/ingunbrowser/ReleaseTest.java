package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import org.json.JSONException;
import org.junit.Test;

public class ReleaseTest {
    private static final String SUM = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    private static Release release(String name, long size, String sum) throws JSONException {
        return new Release("{'version':'0.10.0','safe':'0.3.2','date':'2026-12-28','notes':{'en':[{'title':'New','items':['one','two']}]},"
            + "'files':{'windows':{'name':'a.exe','size':1},'android':{'name':'" + name + "','size':" + size + ",'sha256':'" + sum + "'}}}");
    }

    private static byte[] copy(Release release, String data) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        release.copy(new ByteArrayInputStream(data.getBytes(StandardCharsets.UTF_8)), out, bytes -> {});
        return out.toByteArray();
    }

    @Test
    public void comparesVersions() throws JSONException {
        assertTrue(Release.older("0.9.0", "0.10.0"));
        assertFalse(Release.older("0.10.0", "0.9.9"));
        assertFalse(Release.older("0.9.0", "0.9.0"));
        assertFalse(Release.older("0.9.0", "1.0"));
        assertFalse(Release.older("0.9.0", "1.0.x"));
        assertFalse(Release.older("0.9.0", "1.0.99999999999"));
        Release release = release("a.apk", 5, SUM);
        assertTrue(release.isNew("0.9.0"));
        assertFalse(release.isNew("0.10.0"));
        assertFalse(release.isUrgent("0.9.0"));
        assertTrue(release.isUrgent("0.3.1"));
    }

    @Test
    public void takesOnlyFilesThatMakeSense() throws JSONException {
        assertTrue(release("IngUn-Browser-Android.apk", 5, SUM).hasFile());
        assertFalse(release("../a.apk", 5, SUM).hasFile());
        assertFalse(release(".apk", 5, SUM).hasFile());
        assertFalse(release("a.apk", 0, SUM).hasFile());
        assertFalse(release("a.apk", 1L << 40, SUM).hasFile());
        assertFalse(release("a.apk", 5, "12").hasFile());
        assertFalse(new Release("{'version':'0.10.0'}").hasFile());
        assertFalse(new Release("{'version':'0.10.0','files':{'windows':{}}}").hasFile());
        assertThrows(JSONException.class, () -> new Release("<html>"));
    }

    @Test
    public void checksTheFile() throws JSONException, IOException {
        assertArrayEquals("hello".getBytes(StandardCharsets.UTF_8), copy(release("a.apk", 5, SUM), "hello"));
        assertThrows(IOException.class, () -> copy(release("a.apk", 5, SUM), "hallo"));
        assertThrows(IOException.class, () -> copy(release("a.apk", 5, SUM), "hell"));
        assertThrows(IOException.class, () -> copy(release("a.apk", 5, SUM), "hello and more"));
    }

    @Test
    public void readsTheNotes() throws JSONException {
        Release release = release("a.apk", 5, SUM);
        assertEquals("New", release.notes("en").get(0).title());
        assertEquals(java.util.List.of("one", "two"), release.notes("en").get(0).items());
        assertTrue(release.notes("th").isEmpty());
    }
}
