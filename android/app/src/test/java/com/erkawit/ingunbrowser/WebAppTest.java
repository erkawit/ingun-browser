package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.json.JSONException;
import org.json.JSONObject;
import org.junit.Test;

public class WebAppTest {
    private static final String PAGE = "https://news.example/today?x=1";

    private static WebApp app(String found, String manifest) throws JSONException {
        return new WebApp(PAGE, " The\n news ", new JSONObject(found), new JSONObject(manifest), "https://news.example/files/app.json");
    }

    @Test
    public void usesTheManifest() throws JSONException {
        WebApp app = app("{'name':'Page name','icons':[{'src':'https://news.example/touch.png','sizes':'180x180'}]}",
            "{'name':'Example News','short_name':'News','start_url':'../?from=home','icons':["
                + "{'src':'i.svg','sizes':'any','type':'image/svg+xml'},{'src':'one.png','sizes':'96x96','purpose':'monochrome'},"
                + "{'src':'512.png','sizes':'512x512'},{'src':'mask.png','sizes':'512x512','purpose':'maskable'}]}");
        assertEquals("https://news.example/?from=home", app.start);
        assertEquals("News", app.name);
        assertEquals("https://news.example/files/mask.png", app.pictures.get(0).url());
        assertTrue(app.pictures.get(0).maskable());
        assertEquals("https://news.example/touch.png", app.pictures.get(1).url());
        assertEquals("https://news.example/files/512.png", app.pictures.get(2).url());
        assertEquals("https://news.example/apple-touch-icon.png", app.pictures.get(3).url());
        assertEquals(4, app.pictures.size());
    }

    @Test
    public void worksWithoutAManifest() throws JSONException {
        WebApp app = app("{}", "{}");
        assertEquals(PAGE, app.start);
        assertEquals("The news", app.name);
        assertEquals("news.example", new WebApp(PAGE, "", new JSONObject(), new JSONObject(), PAGE).name);
    }

    @Test
    public void startsOnlyOnItsOwnSite() throws JSONException {
        for (String start : new String[] {"https://evil.example/", "http://news.example/", "//evil.example/", "javascript:alert(1)", "https://news.example:444/", "file:///etc/hosts"}) {
            assertEquals(start, PAGE, app("{}", new JSONObject().put("start_url", start).toString()).start);
        }
    }

    @Test
    public void knowsWhichPagesBelongToTheApp() {
        String start = "https://www.example.com/app";
        for (String url : new String[] {"https://www.example.com/", "https://example.com/other", "https://m.example.com/", "https://www.example.com:443/"}) {
            assertTrue(url, WebApp.inside(start, url));
        }
        for (String url : new String[] {"http://www.example.com/", "https://example.org/", "https://login.example.com/", "https://www.example.com.evil.net/",
            "https://www.example.com@evil.net/", "https://example.com:8443/", "about:blank", "data:text/html,hi", ""}) {
            assertFalse(url, WebApp.inside(start, url));
        }
        assertFalse(WebApp.inside("https://m.com/", "https://www.com/"));
    }
}
