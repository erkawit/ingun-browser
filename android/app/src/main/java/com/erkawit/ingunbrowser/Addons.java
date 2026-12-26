package com.erkawit.ingunbrowser;

import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Environment;
import android.util.Log;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/** The other IngUn apps on this phone, and the files each of them can take over from the browser. */
enum Addons {
    ANTIVIRUS("IngUn Antivirus", R.string.addon_antivirus),
    EXPLORER("IngUn Explorer", R.string.addon_explorer),
    COMPRESS("IngUn Compress", R.string.addon_compress),
    MEDIA("IngUn Media", R.string.addon_media);

    /** What IngUn Compress unpacks. */
    private static final Set<String> ARCHIVES = set("ingun zip 7z rar tar gz tgz bz2 tbz2 xz txz zst");
    /** What IngUn Media plays, without endings that are more often something else, such as .ts and .ps. */
    private static final Set<String> PLAYED = set("3g2 3gp asf avi divx f4v flv m2ts m4v mkv mov mp4 mpeg mpg mts mxf ogm ogv rm rmvb vob webm wmv"
        + " aac ac3 aif aiff alac amr ape caf dsf dts flac m4a m4b mka mp2 mp3 oga ogg opus wav weba wma wv m3u m3u8 pls");

    final String label;
    final int note;

    Addons(String label, int note) {
        this.label = label;
        this.note = note;
    }

    /** One thing that can be done with a file, for a menu. */
    static final class Task {
        final int name;
        final Intent intent;

        Task(int name, Intent intent) {
            this.name = name;
            this.intent = intent;
        }
    }

    private static Set<String> set(String endings) {
        return new HashSet<>(Arrays.asList(endings.split(" ")));
    }

    private String id() {
        return name().toLowerCase(Locale.ROOT);
    }

    /** The setting that turns it on or off. */
    String key() {
        return "addon_" + id();
    }

    String site() {
        return "https://ingun-" + id() + ".vercel.app/";
    }

    private String packageName() {
        return "com.ingun." + id();
    }

    boolean installed(Context context) {
        return context.getPackageManager().getLaunchIntentForPackage(packageName()) != null;
    }

    boolean ready(Context context, Store store) {
        return store.on(key(), true) && installed(context);
    }

    private Intent start(String action) {
        return new Intent(action).setClassName(packageName(), packageName() + ".MainActivity").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
    }

    private static String ending(String name) {
        int dot = name.lastIndexOf('.');
        return dot < 1 ? "" : name.substring(dot + 1).toLowerCase(Locale.ROOT);
    }

    static boolean isArchive(String name) {
        return ARCHIVES.contains(ending(name));
    }

    static boolean isMedia(String name) {
        return PLAYED.contains(ending(name));
    }

    /** Whether an address leads straight to music or a video. */
    static boolean plays(String url) {
        if (!Address.isWeb(url)) return false;
        String path = url.split("[?#]", 2)[0];
        int slash = path.lastIndexOf('/');
        // The part after "https://" is a host, not a file.
        return slash > path.indexOf("://") + 2 && isMedia(path.substring(slash + 1));
    }

    static Intent play(Uri uri, String type) {
        Intent intent = MEDIA.start(Intent.ACTION_VIEW);
        return "content".equals(uri.getScheme()) ? give(intent.setDataAndType(uri, type), uri) : intent.setData(uri);
    }

    /** The permission to read the file travels with the clip. */
    private static Intent give(Intent intent, Uri uri) {
        intent.setClipData(ClipData.newRawUri(null, uri));
        return intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
    }

    private Intent send(Uri uri, String type) {
        return give(start(Intent.ACTION_SEND).setType(type).putExtra(Intent.EXTRA_STREAM, uri), uri);
    }

    /** IngUn Explorer opens the folder that this extra names. */
    private static Intent showDownloads() {
        String folder = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS).getPath();
        return EXPLORER.start(Intent.ACTION_MAIN).putExtra("ingun.path", folder).addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP | Intent.FLAG_ACTIVITY_SINGLE_TOP);
    }

    /** What the apps in the list can do with a downloaded file. */
    static List<Task> tasks(Set<Addons> ready, String name, Uri uri, String type) {
        String known = type == null || type.isEmpty() ? "application/octet-stream" : type;
        List<Task> tasks = new ArrayList<>();
        if (ready.contains(ANTIVIRUS)) tasks.add(new Task(R.string.addon_scan, ANTIVIRUS.send(uri, known)));
        if (ready.contains(MEDIA) && isMedia(name)) tasks.add(new Task(R.string.addon_play, play(uri, known)));
        if (ready.contains(COMPRESS)) {
            tasks.add(isArchive(name)
                ? new Task(R.string.addon_extract, give(COMPRESS.start(Intent.ACTION_VIEW).setDataAndType(uri, known), uri))
                : new Task(R.string.addon_pack, COMPRESS.send(uri, known)));
        }
        if (ready.contains(EXPLORER)) tasks.add(new Task(R.string.addon_show, showDownloads()));
        return tasks;
    }

    static Set<Addons> allReady(Context context, Store store) {
        Set<Addons> ready = new HashSet<>();
        for (Addons app : values()) if (app.ready(context, store)) ready.add(app);
        return ready;
    }

    static boolean run(Context context, Intent intent) {
        try {
            context.startActivity(intent);
            return true;
        } catch (ActivityNotFoundException | SecurityException e) {
            Log.w("IngUn", "the app did not take it", e);
            return false;
        }
    }
}
