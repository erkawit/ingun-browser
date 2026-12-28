package com.erkawit.ingunbrowser;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.ArrayList;
import java.util.List;
import java.util.function.LongConsumer;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** The latest version, as desktop/package/update.py describes it in update.json. */
final class Release {
    /** No update is larger than this, whatever the list says. */
    private static final long LARGEST = 200L << 20;

    /** What changed in one part of the app. */
    record Part(String title, List<String> items) {}

    /** The description itself, to keep it next to the file. */
    final String text;
    final String version;
    /** The oldest version without a known security problem. Older ones have to update. */
    final String safe;
    final String date;
    final String name;
    final long size;
    private final String sha256;
    private final JSONObject notes;

    Release(String text) throws JSONException {
        this.text = text;
        JSONObject all = new JSONObject(text);
        version = all.getString("version");
        safe = all.optString("safe");
        date = all.optString("date");
        notes = all.optJSONObject("notes");
        JSONObject files = all.optJSONObject("files");
        JSONObject file = files == null ? null : files.optJSONObject("android");
        name = file == null ? "" : file.optString("name");
        size = file == null ? 0 : file.optLong("size");
        sha256 = file == null ? "" : file.optString("sha256");
    }

    /** Whether there is a file for Android, and its description makes sense. A release without a signing key has none. */
    boolean hasFile() {
        return name.matches("[A-Za-z0-9_-][A-Za-z0-9_.-]*") && size > 0 && size <= LARGEST && sha256.length() == 64;
    }

    boolean isNew(String current) {
        return older(current, version);
    }

    /** The current version has a security problem that this one fixes. */
    boolean isUrgent(String current) {
        return isNew(current) && older(current, safe);
    }

    List<Part> notes(String language) {
        List<Part> parts = new ArrayList<>();
        JSONArray found = notes == null ? null : notes.optJSONArray(language);
        for (int i = 0; found != null && i < found.length(); i++) {
            JSONObject part = found.optJSONObject(i);
            if (part == null) continue;
            List<String> items = new ArrayList<>();
            JSONArray lines = part.optJSONArray("items");
            for (int j = 0; lines != null && j < lines.length(); j++) items.add(lines.optString(j));
            parts.add(new Part(part.optString("title"), items));
        }
        return parts;
    }

    /** Copies the file of this release and says how many bytes there are. Fails if it is not the one in the list. */
    void copy(InputStream in, OutputStream out, LongConsumer say) throws IOException {
        MessageDigest hash;
        try {
            hash = MessageDigest.getInstance("SHA-256");
        } catch (NoSuchAlgorithmException e) {
            throw new AssertionError(e);
        }
        byte[] block = new byte[1 << 16];
        long done = 0;
        for (int n; (n = in.read(block)) > 0; ) {
            done += n;
            if (done > size) break;
            hash.update(block, 0, n);
            out.write(block, 0, n);
            say.accept(done);
        }
        StringBuilder sum = new StringBuilder();
        for (byte b : hash.digest()) sum.append(String.format("%02x", b & 0xff));
        if (done != size || !sum.toString().equalsIgnoreCase(sha256)) throw new IOException("the file is not the one in the list");
    }

    /** Compares versions such as 0.9.0. Anything else is not older. */
    static boolean older(String a, String b) {
        int[] one = number(a), two = number(b);
        if (one == null || two == null) return false;
        for (int i = 0; i < 3; i++) if (one[i] != two[i]) return one[i] < two[i];
        return false;
    }

    private static int[] number(String version) {
        if (!version.matches("\\d{1,6}\\.\\d{1,6}\\.\\d{1,6}")) return null;
        String[] parts = version.split("\\.");
        return new int[] {Integer.parseInt(parts[0]), Integer.parseInt(parts[1]), Integer.parseInt(parts[2])};
    }
}
