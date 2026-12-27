package com.erkawit.ingunbrowser;

import java.net.IDN;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Whether a site only pretends to be a known one, or a page asks for something in a way that honest pages do not.
 * The same file is in IngUn Browser and in IngUn Antivirus. It decides as desktop/src/lookalike.rs does, where the
 * reasons are explained, and lookalike.json has the cases that both are tested with. Nothing here goes online.
 */
final class Lookalike {
    /** What is wrong, besides a site that pretends to be another. */
    static final String COMMAND = "command";
    static final String OPEN = "open";
    static final String PLAIN = "plain";
    static final String NUMBER = "number";

    /** Why a site is stopped: one of the above, or the real address and the name of the one it pretends to be. */
    static final class Reason {
        final String what;
        final String name;

        Reason(String what, String name) {
            this.what = what;
            this.name = name;
        }

        boolean isFake() {
            return !name.isEmpty();
        }
    }

    private static final class Brand {
        String name;
        List<String> words;
        List<String> titles;
        List<String> sites;
    }

    private static final String[] TWINS = {
        "aаàáâãäåāăąɑα", "bьƅЬ", "cсçćčϲ", "dԁďđ", "eеèéêëēĕėęěҽ", "fƒ", "gɡĝğġģ", "hһĥħ", "iіìíîïīĭįıι1", "jјĵ", "kкķκ", "lӏĺļľŀłl", "mмṃ", "nпñńņňո",
        "oоòóôõöøōŏőοσօ0", "pрρþ", "qԛ", "rгŕŗř", "sѕśŝşšș5", "tтţťŧτț", "uυùúûüũūŭůűųս", "vѵν", "wԝŵω", "xхχ", "yуýÿŷγ", "zᴢźżž",
    };
    private static final List<String> SECOND = List.of("co", "com", "net", "org", "ac", "go", "or", "in", "mi", "gov", "edu", "ne", "gob", "gouv");
    private static final Pattern NUMBERS = Pattern.compile("\\d{1,3}(\\.\\d{1,3}){3}");
    private static final Pattern NEAR = Pattern.compile("127\\..*|10\\..*|192\\.168\\..*|169\\.254\\..*|172\\.(1[6-9]|2\\d|3[01])\\..*|0\\.0\\.0\\.0");
    private static final Pattern HOME = Pattern.compile("[^.]*|\\[.*|.*\\.(local|localhost|lan|home|internal|home\\.arpa)");

    final boolean strict;
    private final List<Brand> brands = new ArrayList<>();
    private final List<String> lures;
    private final List<String> hosts;
    private final List<String> endings;
    private final List<String> fine;

    Lookalike(JSONObject rules) throws JSONException {
        strict = rules.optBoolean("strict");
        lures = texts(rules, "lures");
        hosts = texts(rules, "hosts");
        endings = texts(rules, "endings");
        fine = texts(rules, "fine");
        JSONArray all = rules.optJSONArray("brands");
        for (int i = 0; all != null && i < all.length(); i++) {
            JSONObject one = all.getJSONObject(i);
            Brand brand = new Brand();
            brand.name = one.optString("name");
            brand.words = texts(one, "words");
            brand.titles = texts(one, "titles");
            brand.sites = texts(one, "sites");
            brands.add(brand);
        }
    }

    private static List<String> texts(JSONObject from, String key) throws JSONException {
        List<String> texts = new ArrayList<>();
        JSONArray all = from.optJSONArray(key);
        for (int i = 0; all != null && i < all.length(); i++) texts.add(all.getString(i));
        return texts;
    }

    private static boolean within(String host, String site) {
        return host.equals(site) || host.endsWith("." + site);
    }

    /** The part of a name that somebody registered, what comes before it, and "free" where anybody can have one. */
    private String[] split(String host) {
        String ending = null;
        for (String h : hosts) if (ending == null && host.length() > h.length() && within(host, h)) ending = h;
        boolean free = ending != null;
        if (!free) {
            String[] parts = host.split("\\.");
            ending = parts[parts.length - 1];
            if (parts.length > 1 && ending.length() == 2 && SECOND.contains(parts[parts.length - 2])) ending = parts[parts.length - 2] + "." + ending;
        }
        String rest = host.substring(0, host.length() - ending.length());
        while (rest.endsWith(".")) rest = rest.substring(0, rest.length() - 1);
        int start = rest.lastIndexOf('.') + 1;
        return new String[] {rest.substring(start), rest.substring(0, Math.max(0, start - 1)), free ? "free" : ""};
    }

    /** How a name looks at a glance. "l", "i" and "1" are one letter there. */
    private static String glance(String name) {
        StringBuilder plain = new StringBuilder();
        for (char c : name.toCharArray()) {
            if (c == '-') continue;
            char like = c;
            for (String twins : TWINS) if (twins.indexOf(c, 1) > 0) like = twins.charAt(0);
            plain.append(like);
        }
        return plain.toString().replace("rn", "m").replace("vv", "w").replace('l', 'i');
    }

    /** Whether one letter was changed, left out, doubled or swapped with the next. */
    private static boolean isSlip(String name, String word) {
        int same = 0;
        while (same < name.length() && same < word.length() && name.charAt(same) == word.charAt(same)) same++;
        String a = name.substring(same);
        String b = word.substring(same);
        if (a.length() == b.length()) {
            if (a.isEmpty()) return false;
            return a.substring(1).equals(b.substring(1)) || a.length() > 1 && a.charAt(0) == b.charAt(1) && a.charAt(1) == b.charAt(0) && a.substring(2).equals(b.substring(2));
        }
        return a.length() == b.length() + 1 && a.substring(1).equals(b) || a.length() + 1 == b.length() && a.equals(b.substring(1));
    }

    private boolean isOne(List<String> sites, String host) {
        String own = split(host)[0];
        for (String s : sites) if (s.endsWith(".*") ? own.equals(s.substring(0, s.length() - 2)) : within(host, s)) return true;
        return false;
    }

    private boolean isReal(String host) {
        if (isOne(fine, host)) return true;
        for (Brand brand : brands) if (isOne(brand.sites, host)) return true;
        return false;
    }

    /** Without these letters at both ends. */
    private static String trim(String text, String letters) {
        int start = 0;
        int end = text.length();
        while (start < end && letters.indexOf(text.charAt(start)) >= 0) start++;
        while (end > start && letters.indexOf(text.charAt(end - 1)) >= 0) end--;
        return text.substring(start, end);
    }

    /** "login", "24", "login24" */
    private boolean isLure(String part) {
        String word = trim(part, "0123456789");
        return !part.isEmpty() && word.isEmpty() || lures.contains(word);
    }

    private boolean isJoined(String rest, String word, boolean any) {
        return rest.length() > 1 && (any && word.length() > 5 || isLure(trim(rest, "-")));
    }

    /** Whether a name puts a known word to use for deceit. */
    private boolean borrows(String label, String word, boolean any) {
        List<String> parts = List.of(label.split("-", -1));
        if (parts.contains(word) && parts.size() > 1) {
            if (any || word.length() > 7 && parts.get(parts.size() - 1).equals(word)) return true;
            for (String part : parts) if (isLure(part)) return true;
            return false;
        }
        // Without a hyphen only longer words count, because short ones are part of many others.
        return word.length() > 4 && (label.startsWith(word) && isJoined(label.substring(word.length()), word, any)
            || label.endsWith(word) && isJoined(label.substring(0, label.length() - word.length()), word, any));
    }

    private boolean isCheap(String host) {
        return endings.contains(host.substring(host.lastIndexOf('.') + 1));
    }

    private static String clean(String host) {
        String name = host.toLowerCase(Locale.ROOT);
        while (name.endsWith(".")) name = name.substring(0, name.length() - 1);
        return name;
    }

    /** Looks at the name of a site before it is opened. Returns null when nothing is wrong with it. */
    Reason name(String site) {
        String host = clean(site);
        if (NUMBERS.matcher(host).matches()) return strict && !NEAR.matcher(host).matches() ? new Reason(NUMBER, "") : null;
        if (host.indexOf('.') < 0 || host.startsWith("[") || isReal(host)) return null;
        String shown = IDN.toUnicode(host);
        String[] split = split(shown);
        String look = glance(split[0]);
        for (Brand brand : brands) if (isFront(shown, brand) || isTaken(shown, split, look, brand)) return fake(brand);
        return null;
    }

    /** A whole real address at the front, such as "bank.com.example.top" or "bank.com-example.top". */
    private static boolean isFront(String shown, Brand brand) {
        String[] parts = shown.split("\\.");
        if (parts.length > 1 && parts[parts.length - 2].equals("ac")) return false;
        for (String site : brand.sites) {
            if (site.indexOf('.') < 0 || site.endsWith("*")) continue;
            for (int at = shown.indexOf(site); at >= 0; at = shown.indexOf(site, at + 1)) {
                String rest = shown.substring(at + site.length());
                if ((at == 0 || ".-".indexOf(shown.charAt(at - 1)) >= 0) && (rest.startsWith("-") || rest.startsWith(".") && rest.length() > 4)) return true;
            }
        }
        return false;
    }

    private boolean isTaken(String shown, String[] split, String look, Brand brand) {
        String own = split[0];
        boolean free = !split[2].isEmpty();
        boolean cheap = isCheap(shown);
        for (String word : brand.words) {
            boolean clear = word.length() > 4;
            if (clear && !own.equals(word) && look.equals(glance(word))) return true;
            if (clear && own.equals(word) && (strict || cheap || free)) return true;
            if (strict && word.length() > 7 && isSlip(own, word)) return true;
            if (borrows(own, word, strict && (cheap || free || word.length() > 7))) return true;
            if (!strict && !cheap) continue;
            for (String label : split[1].split("\\.")) if (borrows(label, word, false) || cheap && clear && label.equals(word)) return true;
        }
        return false;
    }

    private static Reason fake(Brand brand) {
        return new Reason(brand.sites.get(0), brand.name);
    }

    /** Looks at a page that is open, by what page.js says about it. Returns null when nothing is wrong with it. */
    Reason page(String site, boolean encrypted, JSONObject page) {
        String host = clean(site);
        if (HOME.matcher(host).matches() || NEAR.matcher(host).matches() && NUMBERS.matcher(host).matches()) return null;
        if (page.optBoolean("command")) return new Reason(COMMAND, "");
        boolean asks = page.optBoolean("password") || page.optBoolean("card");
        if (asks && !isReal(host)) {
            String title = page.optString("title").trim().toLowerCase(Locale.ROOT);
            boolean odd = strict || !split(host)[2].isEmpty() || NUMBERS.matcher(host).matches() || isCheap(host);
            for (Brand brand : brands) for (String name : brand.titles) if (isNamed(title, name, odd)) return fake(brand);
        }
        if (encrypted) return null;
        return asks ? new Reason(OPEN, "") : strict ? new Reason(PLAIN, "") : null;
    }

    private static boolean isNamed(String title, String name, boolean odd) {
        if (title.equals(name)) return true;
        if (!odd) return false;
        if (title.startsWith(name) && !Character.isLetterOrDigit(title.charAt(name.length()))) return true;
        String before = title.endsWith(name) ? title.substring(0, title.length() - name.length()).trim() : "";
        return !before.isEmpty() && "-|–·:".indexOf(before.charAt(before.length() - 1)) >= 0;
    }
}
