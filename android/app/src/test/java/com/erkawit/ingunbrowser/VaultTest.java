package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertThrows;
import static org.junit.Assert.assertTrue;

import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONObject;
import org.junit.Test;

public class VaultTest {
    /** The desktop app's tests open this same file, so both sides keep to one format. */
    @Test
    public void knownFileOpens() throws Exception {
        Vault vault = Vault.parse(new String(Files.readAllBytes(Paths.get("../../shared/vault-sample.json")), StandardCharsets.UTF_8));
        assertEquals("ตัวอย่าง", vault.name());
        assertEquals("ความลับ-1", vault.open(Vault.PASSWORD, "sample รหัสผ่าน").entries().getJSONObject(0).getString("secret"));
        assertEquals(1, vault.open(Vault.RECOVERY, "0123-4567-89ab-cdef-ghjk-mnpq-rstv-wxyz").entries().length());
        assertThrows(Vault.WrongException.class, () -> vault.open(Vault.PASSWORD, "wrong"));
    }

    @Test
    public void accountsOpenOnlyWithTheirSecrets() throws Exception {
        Vault.Open open = new Vault.Open(Vault.random(32), new JSONObject());
        open.put(Vault.entry("login", "https://github.com", "me", "s3cret-value", ""));
        String code = Vault.newCode();
        assertTrue(code, code.matches("([0-9A-Z]{4}-){7}[0-9A-Z]{4}"));
        String text = Vault.create("a", "correct horse", code, open).toString();
        assertFalse(text.contains("s3cret") || text.contains("github"));
        Vault vault = Vault.parse(text);
        assertEquals("s3cret-value", vault.open(Vault.RECOVERY, code.toLowerCase().replace('-', ' ')).entries().getJSONObject(0).getString("secret"));

        vault.setSecret(Vault.DEVICE, "device", open.key);
        Vault backup = vault.backup(open, new JSONArray().put(new JSONObject().put("url", "https://a.example").put("title", "a")), new JSONObject());
        assertFalse("the device's secret stays on the device", backup.hasSecret(Vault.DEVICE));
        assertEquals(1, backup.open(Vault.PASSWORD, "correct horse").contents.getJSONArray("bookmarks").length());

        JSONObject changed = new JSONObject(text);
        changed.getJSONObject("keys").getJSONObject("password").put("m", 1 << 30);
        assertThrows(Vault.FormatException.class, () -> Vault.parse(changed.toString()).open(Vault.PASSWORD, "correct horse"));
        assertThrows(Vault.FormatException.class, () -> Vault.parse("{\"v\":2}"));
    }

    @Test
    public void loginsOnlyFitTheirOwnSite() {
        String page = Vault.origin("https://GitHub.com:443/login?x=1|2");
        assertEquals("https://github.com", page);
        assertTrue(Vault.fits("https://www.github.com", page));
        for (String other : new String[] {"http://github.com", "https://gist.github.com", "https://github.com:8443", "https://github.com.evil.example", "https://evilgithub.com"}) {
            assertFalse(other, Vault.fits(other, page));
        }
        assertNull(Vault.origin("file:///etc/passwd"));
        assertNull(Vault.origin("javascript:alert(1)"));
        Vault.Open open = new Vault.Open(new byte[32], new JSONObject());
        open.put(Vault.entry("login", "https://github.com", "a", "1", ""));
        open.put(Vault.entry("login", "https://github.com", "a", "2", ""));
        open.put(Vault.entry("login", "https://github.com", "b", "3", ""));
        assertEquals(2, open.logins(page).size());
        assertEquals("2", open.logins(page).get(0).optString("secret"));
        open.remove(1);
        assertEquals("b", open.logins(page).get(0).optString("user"));
    }

    @Test
    public void csvFiles() {
        List<JSONObject> found = Vault.readCsv("\ufeffname,url,username,password,note\r\nGitHub,https://github.com/login,me,\"a,\"\"b\"\"\",\"two\nlines\"\r\nempty,https://a.example,me,,\r\n");
        assertEquals(1, found.size());
        assertEquals("a,\"b\"", found.get(0).optString("secret"));
        assertEquals("two\nlines", found.get(0).optString("note"));
        assertTrue(Vault.readCsv("not,a,password file\n1,2,3").isEmpty());
    }
}
