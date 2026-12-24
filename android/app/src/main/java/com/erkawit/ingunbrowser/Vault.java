package com.erkawit.ingunbrowser;

import java.net.URI;
import java.net.URISyntaxException;
import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.SecureRandom;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Base64;
import java.util.List;
import java.util.Locale;
import javax.crypto.AEADBadTagException;
import javax.crypto.Cipher;
import javax.crypto.spec.GCMParameterSpec;
import javax.crypto.spec.SecretKeySpec;
import org.bouncycastle.crypto.generators.Argon2BytesGenerator;
import org.bouncycastle.crypto.params.Argon2Parameters;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * An account file: passwords and keys, encrypted. The format is described in the desktop app's vault.rs,
 * and a file from either app opens in the other.
 */
final class Vault {
    static final String PASSWORD = "password";
    static final String RECOVERY = "recovery";
    static final String DEVICE = "device";
    private static final String DATA = "ingun-data:1";
    private static final String ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    private static final int MEMORY_KIB = 64 * 1024;
    private static final int ROUNDS = 3;

    /** The password or code is wrong, or someone changed the file. */
    static final class WrongException extends Exception {}

    /** Not an account file, or one from a newer version. */
    static final class FormatException extends Exception {
        FormatException(Throwable cause) {
            super(cause);
        }
    }

    /** The decrypted account. */
    static final class Open {
        final byte[] key;
        final JSONObject contents;

        Open(byte[] key, JSONObject contents) {
            this.key = key;
            this.contents = contents;
        }

        JSONArray entries() {
            return list("entries");
        }

        /** Sites whose passwords the user does not want to save. */
        JSONArray never() {
            return list("never");
        }

        private JSONArray list(String name) {
            JSONArray found = contents.optJSONArray(name);
            if (found == null) {
                found = new JSONArray();
                set(contents, name, found);
            }
            return found;
        }

        List<JSONObject> logins(String page) {
            List<JSONObject> found = new ArrayList<>();
            for (int i = 0; i < entries().length(); i++) {
                JSONObject entry = entries().optJSONObject(i);
                if (entry != null && entry.optString("kind").equals("login") && fits(entry.optString("site"), page)) found.add(entry);
            }
            return found;
        }

        /** Adds an entry, or changes the one with the same id or, for a login, the same site and user. */
        void put(JSONObject entry) {
            set(entry, "changed", System.currentTimeMillis() / 1000);
            long id = entry.optLong("id");
            long last = 0;
            for (int i = 0; i < entries().length(); i++) {
                JSONObject old = entries().optJSONObject(i);
                if (old == null) continue;
                last = Math.max(last, old.optLong("id"));
                boolean same = id != 0 ? old.optLong("id") == id
                    : entry.optString("kind").equals("login") && old.optString("kind").equals("login")
                        && old.optString("user").equals(entry.optString("user")) && fits(old.optString("site"), entry.optString("site"));
                if (same) {
                    set(entry, "id", old.optLong("id"));
                    set(entries(), i, entry);
                    return;
                }
            }
            set(entry, "id", last + 1);
            entries().put(entry);
        }

        void remove(long id) {
            for (int i = entries().length() - 1; i >= 0; i--) if (entries().optJSONObject(i).optLong("id") == id) entries().remove(i);
        }
    }

    private final JSONObject file;

    private Vault(JSONObject file) {
        this.file = file;
    }

    static Vault parse(String text) throws FormatException {
        try {
            JSONObject file = new JSONObject(text);
            if (file.getInt("v") != 1) throw new JSONException("version");
            file.getJSONObject("keys");
            file.getString("data");
            return new Vault(file);
        } catch (JSONException e) {
            throw new FormatException(e);
        }
    }

    static Vault create(String name, String password, String code, Open open) throws GeneralSecurityException {
        JSONObject file = new JSONObject();
        set(file, "v", 1);
        set(file, "name", name);
        set(file, "keys", new JSONObject());
        Vault vault = new Vault(file);
        vault.setSecret(PASSWORD, password, open.key);
        vault.setSecret(RECOVERY, code, open.key);
        vault.seal(open);
        return vault;
    }

    String name() {
        return file.optString("name");
    }

    @Override
    public String toString() {
        return file.toString();
    }

    boolean hasSecret(String slot) {
        return file.optJSONObject("keys").has(slot);
    }

    void removeSecret(String slot) {
        file.optJSONObject("keys").remove(slot);
    }

    /** Replaces the password, the recovery code or the device's secret. Slow on purpose. */
    void setSecret(String slot, String secret, byte[] key) throws GeneralSecurityException {
        JSONObject made = new JSONObject();
        set(made, "salt", Base64.getEncoder().encodeToString(random(16)));
        set(made, "m", MEMORY_KIB);
        set(made, "t", ROUNDS);
        set(made, "p", 1);
        set(made, "key", encrypt(stretch(made, slot, secret), "ingun-key:" + slot, key));
        set(file.optJSONObject("keys"), slot, made);
    }

    /** Slow on purpose. */
    Open open(String slot, String secret) throws GeneralSecurityException, WrongException, FormatException {
        JSONObject found = file.optJSONObject("keys").optJSONObject(slot);
        if (found == null) throw new WrongException();
        try {
            // A changed file must not be able to use up the memory or hang the app.
            if (found.getInt("m") > 256 * 1024 || found.getInt("t") > 20 || found.getInt("p") > 8) throw new JSONException("cost");
            byte[] key = decrypt(stretch(found, slot, secret), "ingun-key:" + slot, found.getString("key"));
            return new Open(key, new JSONObject(new String(decrypt(key, DATA, file.getString("data")), StandardCharsets.UTF_8)));
        } catch (JSONException | IllegalArgumentException e) {
            throw new FormatException(e);
        }
    }

    void seal(Open open) throws GeneralSecurityException {
        set(file, "data", encrypt(open.key, DATA, open.contents.toString().getBytes(StandardCharsets.UTF_8)));
    }

    /** The same account with bookmarks and settings added. The device's secret stays here. */
    Vault backup(Open open, JSONArray bookmarks, JSONObject settings) throws GeneralSecurityException, JSONException {
        Vault copy = new Vault(new JSONObject(file.toString()));
        copy.removeSecret(DEVICE);
        JSONObject contents = new JSONObject(open.contents.toString()).put("bookmarks", bookmarks).put("settings", settings);
        copy.seal(new Open(open.key, contents));
        return copy;
    }

    // ---- Cryptography ----

    static byte[] random(int length) {
        byte[] bytes = new byte[length];
        new SecureRandom().nextBytes(bytes);
        return bytes;
    }

    private static byte[] stretch(JSONObject slot, String name, String secret) {
        Argon2Parameters cost = new Argon2Parameters.Builder(Argon2Parameters.ARGON2_id)
            .withVersion(Argon2Parameters.ARGON2_VERSION_13)
            .withSalt(Base64.getDecoder().decode(slot.optString("salt")))
            .withMemoryAsKB(slot.optInt("m"))
            .withIterations(slot.optInt("t"))
            .withParallelism(slot.optInt("p"))
            .build();
        Argon2BytesGenerator generator = new Argon2BytesGenerator();
        generator.init(cost);
        byte[] key = new byte[32];
        generator.generateBytes((name.equals(RECOVERY) ? plainCode(secret) : secret).getBytes(StandardCharsets.UTF_8), key);
        return key;
    }

    /** The result is the nonce followed by the encrypted text. The purpose keeps parts from being swapped. */
    private static String encrypt(byte[] key, String purpose, byte[] text) throws GeneralSecurityException {
        byte[] nonce = random(12);
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.ENCRYPT_MODE, new SecretKeySpec(key, "AES"), new GCMParameterSpec(128, nonce));
        cipher.updateAAD(purpose.getBytes(StandardCharsets.UTF_8));
        byte[] sealed = cipher.doFinal(text);
        byte[] all = Arrays.copyOf(nonce, nonce.length + sealed.length);
        System.arraycopy(sealed, 0, all, nonce.length, sealed.length);
        return Base64.getEncoder().encodeToString(all);
    }

    private static byte[] decrypt(byte[] key, String purpose, String text) throws GeneralSecurityException, WrongException {
        byte[] all = Base64.getDecoder().decode(text);
        if (all.length < 28) throw new IllegalArgumentException("too short");
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE, new SecretKeySpec(key, "AES"), new GCMParameterSpec(128, all, 0, 12));
        cipher.updateAAD(purpose.getBytes(StandardCharsets.UTF_8));
        try {
            return cipher.doFinal(all, 12, all.length - 12);
        } catch (AEADBadTagException e) {
            throw new WrongException();
        }
    }

    /** 160 random bits, which nobody can guess, in groups that are easy to copy by hand. */
    static String newCode() {
        StringBuilder code = new StringBuilder();
        for (byte b : random(32)) {
            if (code.length() % 5 == 4) code.append('-');
            code.append(ALPHABET.charAt(b & 31));
        }
        return code.toString();
    }

    static String plainCode(String code) {
        return code.toUpperCase(Locale.ROOT).replaceAll("[^0-9A-Z]", "").replace('O', '0').replace('I', '1').replace('L', '1');
    }

    // ---- Rules ----

    /** The part of an address that decides which logins fit: scheme, host and port. */
    static String origin(String url) {
        try {
            URI uri = new URI(url.split("[?#]", 2)[0].replace(" ", "%20"));
            String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(Locale.ROOT);
            if (uri.getHost() == null || !scheme.matches("https?")) return null;
            boolean usual = uri.getPort() < 0 || uri.getPort() == (scheme.equals("https") ? 443 : 80);
            return scheme + "://" + uri.getHost().toLowerCase(Locale.ROOT) + (usual ? "" : ":" + uri.getPort());
        } catch (URISyntaxException e) {
            return null;
        }
    }

    /** Whether a saved login may be offered on a page. Only "www." may differ. */
    static boolean fits(String saved, String page) {
        return page != null && saved.replaceFirst("://www\\.", "://").equals(page.replaceFirst("://www\\.", "://"));
    }

    static JSONObject entry(String kind, String site, String user, String secret, String note) {
        JSONObject entry = new JSONObject();
        set(entry, "id", 0);
        set(entry, "kind", kind);
        set(entry, "site", site);
        set(entry, "user", user);
        set(entry, "secret", secret);
        set(entry, "note", note);
        return entry;
    }

    /** Reads the password files that other browsers and most password managers export. */
    static List<JSONObject> readCsv(String text) {
        List<JSONObject> found = new ArrayList<>();
        List<List<String>> rows = csvRows(text.startsWith("\ufeff") ? text.substring(1) : text);
        if (rows.isEmpty()) return found;
        List<String> head = new ArrayList<>();
        for (String name : rows.get(0)) head.add(name.trim().toLowerCase(Locale.ROOT));
        int url = column(head, "url", "login_uri", "website", "origin", "login url");
        int user = column(head, "username", "login_username", "user", "email", "login name");
        int secret = column(head, "password", "login_password");
        int note = column(head, "note", "notes");
        if (url < 0 || secret < 0) return found;
        for (List<String> row : rows.subList(1, rows.size())) {
            String site = origin(cell(row, url));
            if (site != null && !cell(row, secret).isEmpty()) found.add(entry("login", site, cell(row, user), cell(row, secret), cell(row, note)));
        }
        return found;
    }

    private static int column(List<String> head, String... names) {
        for (String name : names) if (head.contains(name)) return head.indexOf(name);
        return -1;
    }

    private static String cell(List<String> row, int column) {
        return column < 0 || column >= row.size() ? "" : row.get(column);
    }

    private static List<List<String>> csvRows(String text) {
        List<List<String>> rows = new ArrayList<>();
        List<String> row = new ArrayList<>();
        StringBuilder field = new StringBuilder();
        boolean quoted = false;
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '"' && quoted && i + 1 < text.length() && text.charAt(i + 1) == '"') {
                field.append('"');
                i++;
            } else if (c == '"') {
                quoted = !quoted;
            } else if (quoted || (c != ',' && c != '\n' && c != '\r')) {
                field.append(c);
            } else if (c != '\r') {
                row.add(field.toString());
                field.setLength(0);
                if (c == '\n') {
                    rows.add(row);
                    row = new ArrayList<>();
                }
            }
        }
        if (field.length() > 0 || !row.isEmpty()) {
            row.add(field.toString());
            rows.add(row);
        }
        return rows;
    }

    /** JSON only refuses numbers that are not finite, which never occur here. */
    static void set(JSONObject target, String name, Object value) {
        try {
            target.put(name, value);
        } catch (JSONException e) {
            throw new AssertionError(e);
        }
    }

    private static void set(JSONArray target, int index, Object value) {
        try {
            target.put(index, value);
        } catch (JSONException e) {
            throw new AssertionError(e);
        }
    }
}
