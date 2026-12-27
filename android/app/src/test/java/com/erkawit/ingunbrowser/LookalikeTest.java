package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import org.json.JSONArray;
import org.json.JSONObject;
import org.junit.Test;

public class LookalikeTest {
    private static String word(Lookalike.Reason reason) {
        return reason == null ? "" : reason.what;
    }

    /** The desktop app is tested with the same cases. */
    @Test
    public void decidesAsAgreed() throws Exception {
        JSONObject cases = new JSONObject(new String(Files.readAllBytes(Path.of("../../shared/lookalike.json")), StandardCharsets.UTF_8));
        JSONObject rules = cases.getJSONObject("rules");
        JSONArray names = cases.getJSONArray("names");
        for (int i = 0; i < names.length(); i++) {
            JSONArray c = names.getJSONArray(i);
            Lookalike all = new Lookalike(rules.put("strict", c.getString(0).equals("strict")));
            assertEquals(c.toString(), c.getString(2), word(all.name(c.getString(1))));
        }
        JSONArray pages = cases.getJSONArray("pages");
        for (int i = 0; i < pages.length(); i++) {
            JSONArray c = pages.getJSONArray(i);
            Lookalike all = new Lookalike(rules.put("strict", c.getString(0).equals("strict")));
            String[] address = c.getString(1).split("://");
            JSONObject page = new JSONObject().put("title", c.getString(3)).put(c.getString(2).isEmpty() ? "none" : c.getString(2), true);
            assertEquals(c.toString(), c.getString(4), word(all.page(address[1], address[0].equals("https"), page)));
        }
    }
}
