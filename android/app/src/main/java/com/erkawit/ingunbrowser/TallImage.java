package com.erkawit.ingunbrowser;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.zip.CRC32;
import java.util.zip.Deflater;

/**
 * Writes a picture of a whole page slice by slice, as one PNG or as a PDF with one long page. Only the
 * current slice is in memory, however long the page is.
 */
final class TallImage {
    private final OutputStream out;
    private final int width;
    private final int height;
    private final boolean pdf;
    private final byte[] row;
    private final byte[] above;
    private final Deflater deflater = new Deflater(Deflater.BEST_SPEED);
    private final byte[] packed = new byte[1 << 16];
    private int rows;
    // For the PDF.
    private final double unit;
    private long at;
    private final List<Long> objects = new ArrayList<>();
    private final StringBuilder content = new StringBuilder();

    /** The size is in pixels. A density of 1 has 96 pixels to the inch. */
    TallImage(OutputStream out, int width, int height, float density, boolean pdf) throws IOException {
        this.out = out;
        this.width = width;
        this.height = height;
        this.pdf = pdf;
        row = new byte[width * 3 + 1];
        above = new byte[row.length];
        // Readers take pages of up to 200 inches, so longer ones become narrower.
        unit = Math.min(0.75 / density, 14_400.0 / height);
        if (pdf) {
            for (int i = 0; i < 3; i++) objects.add(0L);
            put("%PDF-1.7\n");
        } else {
            put(new byte[] {(byte) 0x89, 'P', 'N', 'G', '\r', '\n', 0x1a, '\n'});
            chunk("IHDR", ByteBuffer.allocate(13).putInt(width).putInt(height).put(new byte[] {8, 2, 0, 0, 0}).array(), 13);
        }
    }

    /** Adds rows of ARGB pixels. Rows below the end are left out. */
    void add(int[] pixels, int from, int count) throws IOException {
        count = Math.min(count, height - rows);
        if (count <= 0) return;
        ByteArrayOutputStream image = pdf ? new ByteArrayOutputStream() : null;
        if (pdf) {
            deflater.reset();
            java.util.Arrays.fill(above, (byte) 0);
        }
        for (int y = from; y < from + count; y++) {
            // The difference to the row above packs well, because most of a page is flat.
            row[0] = 2;
            for (int x = 0, i = 1; x < width; x++) {
                int color = pixels[y * width + x];
                for (int shift = 16; shift >= 0; shift -= 8, i++) {
                    byte value = (byte) (color >> shift);
                    row[i] = (byte) (value - above[i]);
                    above[i] = value;
                }
            }
            deflater.setInput(row);
            pack(image);
        }
        if (pdf) {
            deflater.finish();
            pack(image);
            picture(image, count);
        }
        rows += count;
    }

    void finish() throws IOException {
        if (pdf) {
            finishPdf();
        } else {
            int[] white = new int[width];
            java.util.Arrays.fill(white, -1);
            while (rows < height) add(white, 0, 1);
            deflater.finish();
            pack(null);
            chunk("IEND", new byte[0], 0);
        }
        deflater.end();
        out.flush();
    }

    private void pack(ByteArrayOutputStream image) throws IOException {
        for (int n; (n = deflater.deflate(packed)) > 0; ) {
            if (image != null) image.write(packed, 0, n);
            else chunk("IDAT", packed, n);
        }
    }

    private void chunk(String name, byte[] data, int length) throws IOException {
        byte[] type = name.getBytes(StandardCharsets.US_ASCII);
        CRC32 crc = new CRC32();
        crc.update(type);
        crc.update(data, 0, length);
        put(ByteBuffer.allocate(8).putInt(length).put(type).array());
        out.write(data, 0, length);
        put(ByteBuffer.allocate(4).putInt((int) crc.getValue()).array());
    }

    private void put(byte[] bytes) throws IOException {
        out.write(bytes);
        at += bytes.length;
    }

    private void put(String text) throws IOException {
        put(text.getBytes(StandardCharsets.US_ASCII));
    }

    private static String number(double value) {
        return String.format(Locale.ROOT, "%.3f", value);
    }

    private void picture(ByteArrayOutputStream image, int count) throws IOException {
        int id = objects.size();
        objects.add(at);
        put((id + 1) + " 0 obj\n<</Type/XObject/Subtype/Image/Width " + width + "/Height " + count
            + "/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/FlateDecode/DecodeParms<</Predictor 15/Colors 3/BitsPerComponent 8/Columns "
            + width + ">>/Length " + image.size() + ">>\nstream\n");
        put(image.toByteArray());
        put("\nendstream\nendobj\n");
        content.append("q ").append(number(width * unit)).append(" 0 0 ").append(number(count * unit)).append(" 0 ")
            .append(number((height - rows - count) * unit)).append(" cm /I").append(id).append(" Do Q\n");
    }

    private void finishPdf() throws IOException {
        StringBuilder images = new StringBuilder();
        for (int i = 3; i < objects.size(); i++) images.append("/I").append(i).append(' ').append(i + 1).append(" 0 R");
        int last = objects.size() + 1;
        objects.add(0L);
        object(1, "<</Type/Catalog/Pages 2 0 R>>");
        object(2, "<</Type/Pages/Kids[3 0 R]/Count 1>>");
        object(3, "<</Type/Page/Parent 2 0 R/MediaBox[0 0 " + number(width * unit) + " " + number(height * unit)
            + "]/Resources<</XObject<<" + images + ">>>>/Contents " + last + " 0 R>>");
        object(last, "<</Length " + content.length() + ">>\nstream\n" + content + "endstream");
        long start = at;
        put("xref\n0 " + (last + 1) + "\n0000000000 65535 f \n");
        for (long object : objects) put(String.format(Locale.ROOT, "%010d 00000 n \n", object));
        put("trailer\n<</Size " + (last + 1) + "/Root 1 0 R>>\nstartxref\n" + start + "\n%%EOF\n");
    }

    private void object(int id, String body) throws IOException {
        objects.set(id - 1, at);
        put(id + " 0 obj\n" + body + "\nendobj\n");
    }
}
