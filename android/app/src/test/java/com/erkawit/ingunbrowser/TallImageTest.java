package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.zip.Inflater;
import org.junit.Test;

public class TallImageTest {
    private static final int[] COLORS = {0xff102030, 0xff405060, 0xff708090};

    private static byte[] page(boolean pdf) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        TallImage image = new TallImage(out, 20, 50, 2, pdf);
        for (int color : COLORS) {
            int[] pixels = new int[20 * 20];
            Arrays.fill(pixels, color);
            image.add(pixels, 0, 20);
        }
        image.finish();
        return out.toByteArray();
    }

    @Test
    public void slicesBecomeOnePicture() throws Exception {
        ByteBuffer png = ByteBuffer.wrap(page(false));
        ByteArrayOutputStream packed = new ByteArrayOutputStream();
        png.position(8);
        while (png.hasRemaining()) {
            byte[] data = new byte[png.getInt()];
            byte[] name = new byte[4];
            png.get(name).get(data).getInt();
            if (new String(name, StandardCharsets.US_ASCII).equals("IDAT")) packed.write(data);
            if (new String(name, StandardCharsets.US_ASCII).equals("IHDR")) {
                assertEquals(20, ByteBuffer.wrap(data).getInt());
                assertEquals("the third slice is cut at the end of the page", 50, ByteBuffer.wrap(data).getInt(4));
            }
        }
        Inflater inflater = new Inflater();
        inflater.setInput(packed.toByteArray());
        byte[] rows = new byte[50 * 61];
        assertEquals(rows.length, inflater.inflate(rows));
        byte red = 0;
        for (int y = 0; y < 50; y++) {
            assertEquals(2, rows[y * 61]);
            red += rows[y * 61 + 1];
            assertEquals("row " + y, (byte) (COLORS[y / 20] >> 16), red);
        }
    }

    @Test
    public void slicesBecomeOnePdfPage() throws IOException {
        String text = new String(page(true), StandardCharsets.ISO_8859_1);
        assertTrue(text.contains("/MediaBox[0 0 7.500 18.750]") && text.contains("/Count 1"));
        int start = Integer.parseInt(text.substring(text.lastIndexOf("startxref\n") + 10).split("\n")[0]);
        String[] table = text.substring(start).split("\n");
        assertEquals("0 8", table[1]);
        for (int id = 1; id < 8; id++) {
            assertTrue("object " + id, text.startsWith(id + " 0 obj", Integer.parseInt(table[id + 2].substring(0, 10))));
        }
    }
}
