package com.alexgalhardo.doclip;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

/**
 * Plain JVM test, run from {@code mobile/android}:
 * {@code javac -d <dir> java/com/alexgalhardo/doclip/ZipModes.java tests/ZipModesTest.java
 * && java -cp <dir> com.alexgalhardo.doclip.ZipModesTest}
 */
final class ZipModesTest {
    private static final int EOCD_LEN = 22;

    private ZipModesTest() {}

    public static void main(String[] args) throws IOException {
        readsTheModeOfEveryEntry();
        readsAnArchiveWithAComment();
        rejectsACorruptedDirectorySize();
        rejectsAnEntryNameThatRunsPastTheDirectory();
        returnsNothingForAFileWithoutDirectory();
        System.out.println("ok");
    }

    private static void readsTheModeOfEveryEntry() throws IOException {
        Map<String, Integer> modes = sampleModes();
        expectEquals(modes, read(zip(modes, "")));
    }

    private static void readsAnArchiveWithAComment() throws IOException {
        Map<String, Integer> modes = sampleModes();
        expectEquals(modes, read(zip(modes, "built by the DoClip test")));
    }

    private static void rejectsACorruptedDirectorySize() throws IOException {
        byte[] zip = zip(sampleModes(), "");
        // The size reported in issue #12, which no phone heap can hold.
        little(zip).putInt(zip.length - EOCD_LEN + 12, 2_037_408_576);
        expectIoException(zip, "does not fit");
    }

    private static void rejectsAnEntryNameThatRunsPastTheDirectory() throws IOException {
        byte[] zip = zip(sampleModes(), "");
        int directory = little(zip).getInt(zip.length - EOCD_LEN + 16);
        little(zip).putShort(directory + 28, (short) 0xFFFF);
        expectIoException(zip, "entry name");
    }

    private static void returnsNothingForAFileWithoutDirectory() throws IOException {
        expectEquals(Map.of(), read("not a zip, but longer than one".getBytes(StandardCharsets.UTF_8)));
        expectEquals(Map.of(), read(new byte[0]));
    }

    private static Map<String, Integer> sampleModes() {
        Map<String, Integer> modes = new LinkedHashMap<>();
        modes.put("usr/bin/python3", 0100755);
        modes.put("usr/lib/libssl.so", 0120777);
        modes.put("usr/share/ol\u00e1.txt", 0100644);
        return modes;
    }

    /** Builds an archive and writes the modes by hand, since {@code java.util.zip} leaves them 0. */
    private static byte[] zip(Map<String, Integer> modes, String comment) throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        try (ZipOutputStream out = new ZipOutputStream(bytes)) {
            out.setComment(comment);
            for (String name : modes.keySet()) {
                out.putNextEntry(new ZipEntry(name));
                out.write(name.getBytes(StandardCharsets.UTF_8));
                out.closeEntry();
            }
        }
        byte[] zip = bytes.toByteArray();
        ByteBuffer buf = little(zip);
        int pos = buf.getInt(zip.length - comment.length() - EOCD_LEN + 16);
        for (int mode : modes.values()) {
            buf.putInt(pos + 38, mode << 16);
            pos += 46 + buf.getShort(pos + 28) + buf.getShort(pos + 30) + buf.getShort(pos + 32);
        }
        return zip;
    }

    private static ByteBuffer little(byte[] bytes) {
        return ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN);
    }

    private static Map<String, Integer> read(byte[] content) throws IOException {
        File file = File.createTempFile("doclip-zip-modes", ".zip");
        try {
            Files.write(file.toPath(), content);
            return ZipModes.read(file);
        } finally {
            Files.deleteIfExists(file.toPath());
        }
    }

    private static void expectEquals(Map<String, Integer> expected, Map<String, Integer> actual) {
        if (!expected.equals(actual)) {
            throw new AssertionError("expected " + expected + " but got " + actual);
        }
    }

    private static void expectIoException(byte[] content, String reason) {
        try {
            throw new AssertionError("expected an IOException but got " + read(content));
        } catch (IOException expected) {
            if (!expected.getMessage().contains(reason)) {
                throw new AssertionError("unexpected message: " + expected.getMessage());
            }
        }
    }
}
