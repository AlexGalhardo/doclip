package com.alexgalhardo.doclip;

import java.io.File;
import java.io.IOException;
import java.io.RandomAccessFile;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;

/**
 * Reads the UNIX mode of every ZIP entry from the central directory, which {@code java.util.zip}
 * does not expose. Free of Android classes, so {@code tests/ZipModesTest.java} runs on a plain JVM.
 */
final class ZipModes {
    private static final int EOCD_LEN = 22;
    private static final int MAX_COMMENT_LEN = 0xFFFF;
    private static final int ENTRY_HEADER_LEN = 46;
    private static final int ENTRY_SIGNATURE = 0x02014b50;
    private static final long MAX_DIRECTORY_BYTES = 64L * 1024 * 1024;

    private ZipModes() {}

    /** Modes by entry name; entries without one, and files that are not a ZIP, are left out. */
    static Map<String, Integer> read(File file) throws IOException {
        Map<String, Integer> modes = new HashMap<>();
        try (RandomAccessFile raf = new RandomAccessFile(file, "r")) {
            long len = raf.length();
            byte[] tail = new byte[(int) Math.min(len, EOCD_LEN + MAX_COMMENT_LEN)];
            raf.seek(len - tail.length);
            raf.readFully(tail);

            int eocdPos = findEocd(tail);
            if (eocdPos < 0) return modes;

            // Absolute reads ignore the offset given to wrap(); only slice() makes it index zero.
            ByteBuffer eocd = ByteBuffer.wrap(tail, eocdPos, EOCD_LEN)
                    .slice()
                    .order(ByteOrder.LITTLE_ENDIAN);
            int totalEntries = eocd.getShort(10) & 0xFFFF;
            long cdSize = eocd.getInt(12) & 0xFFFFFFFFL;
            long cdOffset = eocd.getInt(16) & 0xFFFFFFFFL;
            if (cdOffset + cdSize > len) {
                throw new IOException("Corrupted ZIP " + file.getName() + ": central directory of "
                        + cdSize + " bytes at " + cdOffset + " does not fit in " + len + " bytes");
            }
            if (cdSize > MAX_DIRECTORY_BYTES) {
                throw new IOException("ZIP " + file.getName() + " has an oversized central directory: "
                        + cdSize + " bytes");
            }

            byte[] cd = new byte[(int) cdSize];
            raf.seek(cdOffset);
            raf.readFully(cd);

            ByteBuffer buf = ByteBuffer.wrap(cd).order(ByteOrder.LITTLE_ENDIAN);
            int pos = 0;
            for (int i = 0; i < totalEntries && pos + ENTRY_HEADER_LEN <= cd.length; i++) {
                if (buf.getInt(pos) != ENTRY_SIGNATURE) break;
                int nameLen = buf.getShort(pos + 28) & 0xFFFF;
                int extraLen = buf.getShort(pos + 30) & 0xFFFF;
                int commentLen = buf.getShort(pos + 32) & 0xFFFF;
                int unixMode = buf.getInt(pos + 38) >>> 16;
                if (pos + ENTRY_HEADER_LEN + nameLen > cd.length) {
                    throw new IOException("Corrupted ZIP " + file.getName()
                            + ": entry name runs past the central directory");
                }
                if (unixMode != 0) {
                    String name = new String(
                            cd, pos + ENTRY_HEADER_LEN, nameLen, StandardCharsets.UTF_8);
                    modes.put(name, unixMode);
                }
                pos += ENTRY_HEADER_LEN + nameLen + extraLen + commentLen;
            }
        }
        return modes;
    }

    private static int findEocd(byte[] tail) {
        for (int i = tail.length - EOCD_LEN; i >= 0; i--) {
            if (tail[i] == 0x50 && tail[i + 1] == 0x4B
                    && tail[i + 2] == 0x05 && tail[i + 3] == 0x06) {
                return i;
            }
        }
        return -1;
    }
}
