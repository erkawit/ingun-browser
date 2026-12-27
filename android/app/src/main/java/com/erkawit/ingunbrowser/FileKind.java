package com.erkawit.ingunbrowser;

import java.util.Arrays;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** The colors for types of files. They are the same as in desktop/ui/downloads.js. */
final class FileKind {
    private static final Pattern ENDING = Pattern.compile("\\.([a-z0-9]{1,8})$");
    private static final int OTHER = 0xff6a5d84;
    private static final Object[][] TONES = {
        {0xffd92d20, "pdf"},
        {0xffd6249f, "png jpg jpeg gif webp svg heic avif bmp"},
        {0xff7a14ff, "mp4 mov mkv webm avi m4v"},
        {0xffe06a00, "mp3 wav flac m4a ogg aac"},
        {0xffa87400, "zip rar 7z gz tar xz"},
        {0xff1f6feb, "doc docx txt rtf odt md"},
        {0xff1a8f4c, "xls xlsx csv ods"},
        {0xffc2410c, "ppt pptx odp"},
        {0xff0e8a8a, "exe msi dmg pkg apk iso"},
    };

    private FileKind() {}

    /** The ending of a name in small letters, or nothing. */
    static String ending(String name) {
        Matcher match = ENDING.matcher(name.toLowerCase(Locale.ROOT));
        return match.find() ? match.group(1) : "";
    }

    static int tone(String ending) {
        for (Object[] tone : TONES) if (Arrays.asList(((String) tone[1]).split(" ")).contains(ending)) return (int) tone[0];
        return OTHER;
    }

    /** The color on a dark page: three parts of it and two parts of white. */
    static int lighter(int color) {
        int mixed = 0xff000000;
        for (int shift = 0; shift <= 16; shift += 8) mixed |= Math.round((color >> shift & 255) * .6f + 255 * .4f) << shift;
        return mixed;
    }
}
