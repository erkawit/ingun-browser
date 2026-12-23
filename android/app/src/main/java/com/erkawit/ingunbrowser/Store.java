package com.erkawit.ingunbrowser;

import android.content.ContentValues;
import android.content.Context;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.database.DatabaseUtils;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteOpenHelper;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Settings, history and bookmarks. */
final class Store extends SQLiteOpenHelper {
    static final class Item {
        final String url;
        final String title;
        final boolean bookmark;

        Item(String url, String title, boolean bookmark) {
            this.url = url;
            this.title = title == null || title.isEmpty() ? url : title;
            this.bookmark = bookmark;
        }
    }

    final SharedPreferences settings;

    Store(Context context) {
        super(context, "browser.db", null, 1);
        settings = context.getSharedPreferences("settings", Context.MODE_PRIVATE);
    }

    @Override
    public void onCreate(SQLiteDatabase db) {
        db.execSQL("CREATE TABLE history(url TEXT PRIMARY KEY, title TEXT, visits INTEGER NOT NULL, last INTEGER NOT NULL)");
        db.execSQL("CREATE INDEX history_last ON history(last)");
        db.execSQL("CREATE TABLE bookmarks(url TEXT PRIMARY KEY, title TEXT, added INTEGER NOT NULL)");
    }

    @Override
    public void onUpgrade(SQLiteDatabase db, int from, int to) {}

    String text(String key, String fallback) {
        return settings.getString(key, fallback);
    }

    boolean on(String key, boolean fallback) {
        return settings.getBoolean(key, fallback);
    }

    String engine() {
        return text("engine", "google");
    }

    Set<String> allowedSites() {
        return new HashSet<>(settings.getStringSet("allowed", new HashSet<>()));
    }

    void visit(String url, String title) {
        SQLiteDatabase db = getWritableDatabase();
        long now = System.currentTimeMillis();
        db.execSQL("INSERT OR IGNORE INTO history VALUES(?,?,0,?)", new Object[] {url, title, now});
        db.execSQL("UPDATE history SET visits=visits+1, last=?, title=? WHERE url=?", new Object[] {now, title, url});
        db.execSQL("DELETE FROM history WHERE last < (SELECT last FROM history ORDER BY last DESC LIMIT 1 OFFSET 5000)");
    }

    void retitle(String url, String title) {
        ContentValues values = new ContentValues();
        values.put("title", title);
        getWritableDatabase().update("history", values, "url=?", new String[] {url});
    }

    void bookmark(String url, String title) {
        ContentValues values = new ContentValues();
        values.put("url", url);
        values.put("title", title);
        values.put("added", System.currentTimeMillis());
        getWritableDatabase().replace("bookmarks", null, values);
    }

    void remove(boolean bookmark, String url) {
        getWritableDatabase().delete(bookmark ? "bookmarks" : "history", "url=?", new String[] {url});
    }

    void clearHistory() {
        getWritableDatabase().delete("history", null, null);
    }

    boolean isBookmarked(String url) {
        return url != null && DatabaseUtils.queryNumEntries(getReadableDatabase(), "bookmarks", "url=?", new String[] {url}) > 0;
    }

    List<Item> bookmarks(String query) {
        return list("SELECT url, title, 1 FROM bookmarks WHERE " + LIKE + " ORDER BY added DESC", query, null);
    }

    List<Item> history(String query) {
        return list("SELECT url, title, 0 FROM history WHERE " + LIKE + " ORDER BY last DESC LIMIT 300", query, null);
    }

    List<Item> suggest(String query) {
        return list(
            "SELECT url, title, 1, 1000 AS score FROM bookmarks WHERE " + LIKE
                + " UNION ALL SELECT url, title, 0, visits FROM history WHERE url NOT IN (SELECT url FROM bookmarks) AND " + LIKE
                + " ORDER BY score DESC LIMIT 6", query, query);
    }

    /** The most visited address of each site. */
    List<Item> topSites() {
        List<Item> sites = new ArrayList<>();
        Set<String> seen = new HashSet<>();
        for (Item item : list("SELECT url, title, 0 FROM history WHERE " + LIKE + " ORDER BY visits DESC, last DESC LIMIT 200", "", null)) {
            if (sites.size() < 8 && seen.add(Address.host(item.url))) sites.add(item);
        }
        return sites;
    }

    private static final String LIKE = "(url LIKE ? ESCAPE '\\' OR title LIKE ? ESCAPE '\\')";

    private List<Item> list(String sql, String query, String second) {
        String like = "%" + query.trim().replace("\\", "\\\\").replace("%", "\\%").replace("_", "\\_") + "%";
        String[] args = second == null ? new String[] {like, like} : new String[] {like, like, like, like};
        List<Item> items = new ArrayList<>();
        try (Cursor c = getReadableDatabase().rawQuery(sql, args)) {
            while (c.moveToNext()) items.add(new Item(c.getString(0), c.getString(1), c.getInt(2) == 1));
        }
        return items;
    }
}
