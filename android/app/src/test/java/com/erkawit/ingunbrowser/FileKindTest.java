package com.erkawit.ingunbrowser;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNotEquals;

import org.junit.Test;

public class FileKindTest {
    @Test
    public void readsEndings() {
        assertEquals("pdf", FileKind.ending("Report.final.PDF"));
        assertEquals("", FileKind.ending("no ending"));
        assertEquals("", FileKind.ending("ends with."));
        assertEquals("", FileKind.ending("name.ไทย"));
    }

    @Test
    public void colorsTypes() {
        assertEquals(FileKind.tone("jpg"), FileKind.tone("png"));
        assertNotEquals(FileKind.tone("pdf"), FileKind.tone("zip"));
        assertEquals(FileKind.tone(""), FileKind.tone("xyz"));
        assertEquals(0xff666666, FileKind.lighter(0xff000000));
        assertEquals(0xffffffff, FileKind.lighter(0xffffffff));
    }
}
