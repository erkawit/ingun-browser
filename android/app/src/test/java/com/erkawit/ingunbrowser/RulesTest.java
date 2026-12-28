package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import java.util.Arrays;
import java.util.Collections;
import org.junit.Test;

/** The same cases as the desktop app's tests, so that both behave alike. */
public class RulesTest {
    private static String go(String text) {
        return Address.resolve(text, "google");
    }

    @Test
    public void addresses() {
        assertEquals("https://example.com", go("example.com"));
        assertEquals("https://example.com/a?b=1", go("  example.com/a?b=1 "));
        assertEquals("http://localhost:3000/x", go("localhost:3000/x"));
        assertEquals("http://192.168.1.1", go("192.168.1.1"));
        assertEquals("https://8.8.8.8", go("8.8.8.8"));
        assertEquals("http://example.com", go("http://example.com"));
        assertEquals("https://ไทย.ไทย", go("ไทย.ไทย"));
        assertEquals("", go("  "));
    }

    @Test
    public void filesForOtherApps() {
        assertTrue(Addons.isArchive("photos.ZIP"));
        assertTrue(Addons.isArchive("backup.tar.gz"));
        assertFalse(Addons.isArchive("report.docx"));
        assertTrue(Addons.isMedia("song.mp3"));
        assertFalse(Addons.isMedia("app.ts"));
        assertFalse(Addons.isMedia(".mp3"));
        assertTrue(Addons.plays("https://example.com/live/index.m3u8?token=1"));
        assertTrue(Addons.plays("http://example.com/a%20b.MP4"));
        assertFalse(Addons.plays("https://example.com/watch?v=a.mp4"));
        assertFalse(Addons.plays("https://example.mp4"));
        assertFalse(Addons.plays("content://x/a.mp4"));
    }

    @Test
    public void otherSitesGetOnlyTheOrigin() {
        assertEquals("https://a.example/watch?v=1", Handoff.referrer("https://me:pw@a.example/watch?v=1#t", "https://a.example/f.mp4"));
        assertEquals("https://a.example/?q", Handoff.referrer("https://a.example?q", "https://a.example/f.mp4"));
        assertEquals("https://a.example/", Handoff.referrer("https://a.example/watch?v=1", "https://cdn.example/f.mp4"));
        assertEquals("", Handoff.referrer("https://a.example/", "http://a.example/f.mp4"));
        assertEquals("", Handoff.referrer("about:blank", "https://a.example/f.mp4"));
        assertEquals("", Handoff.referrer("", "https://a.example/f.mp4"));
    }

    @Test
    public void playlistsLeadToOthers() {
        assertTrue(Tab.isBelow("https://a.example/v/master.m3u8?t=1", "https://a.example/v/720/index.m3u8"));
        assertFalse(Tab.isBelow("https://a.example/v/one.m3u8", "https://a.example/v/two.m3u8"));
        assertFalse(Tab.isBelow("https://a.example/v/one.mp4", "https://a.example/v/b/two.mp4"));
    }

    @Test
    public void searches() {
        for (String text : new String[] {"แมว น่ารัก", "1.5", "10.5", "what is rust.", "a:b", "me@example.com", "javascript:alert(1)", "example.com:99999"}) {
            assertTrue(text, go(text).startsWith("https://www.google.com/search?q="));
        }
        assertEquals("https://duckduckgo.com/?q=a+b%26c", Address.resolve("a b&c", "duckduckgo"));
    }

    @Test
    public void hosts() {
        assertEquals("example.com", Address.host("https://www.Example.com:8080/a?b#c"));
        assertEquals("example.com", Address.host("https://user:pw@example.com/"));
        assertEquals("", Address.host("about:blank"));
        assertEquals("", Address.host(null));
    }

    @Test
    public void blocking() {
        Blocker blocker = new Blocker(Arrays.asList("# comment", "doubleclick.net", "taboola.com"));
        assertTrue(blocker.blocks("stats.g.doubleclick.net", "news.example"));
        assertTrue(blocker.blocks("doubleclick.net", "news.example"));
        assertFalse(blocker.blocks("notdoubleclick.net", "news.example"));
        assertFalse(blocker.blocks("www.taboola.com", "taboola.com"));
        blocker.allowed = Collections.singleton("news.example");
        assertFalse(blocker.blocks("doubleclick.net", "www.news.example"));
    }

    @Test
    public void crimeSites() throws Exception {
        Crime crime = new Crime(java.nio.ByteBuffer.wrap(java.nio.file.Files.readAllBytes(java.nio.file.Paths.get("../../shared/crime.bin"))));
        assertTrue(crime.stops("crime.ingun.example"));
        assertTrue(crime.stops("www.crime.ingun.example"));
        for (String fine : new String[] {"ingun.example", "notcrime.ingun.example", "google.com", "github.com", "kasikornbank.com", "10.0.0.1", ""}) {
            assertFalse(fine, crime.stops(fine));
        }
        crime.allow("crime.ingun.example");
        assertFalse(crime.stops("crime.ingun.example"));
        assertTrue(crime.stops("www.crime.ingun.example"));
        // The list of IngUn Antivirus counts as long as it is there. This one has only this host.
        assertFalse(crime.stops("www.threat.ingun.example"));
        crime.also(java.nio.ByteBuffer.wrap(THREAT));
        assertTrue(crime.stops("www.threat.ingun.example") && crime.stops("www.crime.ingun.example"));
        assertFalse(crime.stops("ingun.example"));
        // Without rules only the lists count. With strict ones there is no way past the lists.
        assertFalse(crime.stops("kasikornbank-login.com"));
        String rules = "{\"strict\":true,\"lures\":[\"login\"],\"brands\":[{\"name\":\"K\",\"words\":[\"kasikornbank\"],\"sites\":[\"kasikornbank.com\"]}]}";
        crime.scanFor(new Lookalike(new org.json.JSONObject(rules)));
        assertTrue(crime.stops("kasikornbank-login.com") && !crime.isKnown("kasikornbank-login.com") && !crime.stops("kasikornbank.com"));
        crime.allow("kasikornbank-login.com");
        crime.allow("threat.ingun.example");
        assertFalse(crime.stops("kasikornbank-login.com"));
        assertTrue(crime.stops("threat.ingun.example"));
        crime.scanFor(null);
        crime.also(null);
        assertFalse(crime.stops("threat.ingun.example"));
    }

    @Test
    public void gamblingSites() throws Exception {
        Crime crime = new Crime(java.nio.ByteBuffer.allocate(0));
        assertFalse(crime.stops("ufa168.example") || crime.scans());
        String text = new String(java.nio.file.Files.readAllBytes(java.nio.file.Paths.get("../../shared/gambling.txt")), java.nio.charset.StandardCharsets.UTF_8);
        crime.avoid(text.replaceAll("(?m)^//.*$", "").trim().replaceAll("\\s+", " "));
        for (String bad : new String[] {"ufa168.example", "www.pgslot99.example", "casino.example", "1xbet.example", "my-huay.example", "slot88.example", "poker.example"}) {
            assertTrue(bad, crime.stops(bad) && !crime.isKnown(bad));
        }
        for (String fine : new String[] {"google.com", "alphabet.example", "pokerogue.net", "wetten.overheid.nl", "timeslot.example", "office365.com", "word888.example", ""}) {
            assertFalse(fine, crime.stops(fine));
        }
        org.json.JSONObject page = new org.json.JSONObject("{\"gambling\":true}");
        assertEquals(Crime.GAMBLING, crime.why("https://word888.example/", page).what);
        crime.allow("word888.example");
        assertEquals(null, crime.why("https://word888.example/", page));
        crime.avoid(null);
        assertFalse(crime.stops("ufa168.example"));
    }

    private static final byte[] THREAT = {-108, -81, -119, 64, 125};
}
