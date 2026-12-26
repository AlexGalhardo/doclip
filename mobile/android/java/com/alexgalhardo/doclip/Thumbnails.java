package com.alexgalhardo.doclip;

import android.graphics.Bitmap;
import android.media.MediaMetadataRetriever;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Video frames for the library pickers, History cards and the trim filmstrip, extracted off the UI
 * thread one video at a time and cached as JPEG files.
 */
final class Thumbnails {
    interface Sink {
        void onFrame(String kind, String videoPath, int index, String imagePath);
    }

    private static final int GRID_WIDTH_PX = 360;
    private static final int STRIP_WIDTH_PX = 160;
    // Mirrors `STRIP_FRAMES` in `src/mobile.rs`.
    private static final int STRIP_FRAMES = 8;
    private static final long POSTER_MIN_US = 1_000_000L;
    private static final long POSTER_MAX_US = 30_000_000L;

    private final File cacheDir;
    private final Sink sink;
    private final ExecutorService worker = Executors.newSingleThreadExecutor(task -> {
        Thread thread = new Thread(task, "DoClip-Thumbnails");
        thread.setDaemon(true);
        thread.setPriority(Thread.MIN_PRIORITY);
        return thread;
    });

    Thumbnails(File cacheRoot, Sink sink) {
        this.cacheDir = new File(cacheRoot, "thumbs");
        this.sink = sink;
    }

    /** {@code kind} is {@code "strip"} for the timeline frames, anything else for one poster. */
    void request(String kind, String videoPath) {
        worker.execute(() -> extract(kind, videoPath));
    }

    private void extract(String kind, String videoPath) {
        File video = new File(videoPath);
        if (!video.isFile()) return;
        boolean strip = "strip".equals(kind);
        int count = strip ? STRIP_FRAMES : 1;
        String key = Integer.toHexString(videoPath.hashCode()) + "_" + video.length() + "_"
                + video.lastModified() + "_" + (strip ? "s" : "p");
        cacheDir.mkdirs();

        MediaMetadataRetriever retriever = null;
        long durationUs = 0;
        try {
            for (int i = 0; i < count; i++) {
                File cached = new File(cacheDir, key + i + ".jpg");
                if (!cached.isFile()) {
                    if (retriever == null) {
                        retriever = new MediaMetadataRetriever();
                        retriever.setDataSource(videoPath);
                        String millis = retriever.extractMetadata(
                                MediaMetadataRetriever.METADATA_KEY_DURATION);
                        durationUs = millis == null ? 0 : Long.parseLong(millis) * 1000L;
                    }
                    long timeUs = strip
                            ? durationUs * (2L * i + 1) / (2L * count)
                            : posterTimeUs(durationUs);
                    int width = strip ? STRIP_WIDTH_PX : GRID_WIDTH_PX;
                    boolean saved = save(retriever, timeUs, width, cached)
                            || (!strip && save(retriever, 0, width, cached));
                    if (!saved) continue;
                }
                sink.onFrame(kind, videoPath, i, cached.getAbsolutePath());
            }
        } catch (IOException | RuntimeException ex) {
            // Unreadable or audio-only media keeps the placeholder tile.
            android.util.Log.w("DoClip", "Thumbnail unavailable for " + videoPath, ex);
        } finally {
            if (retriever != null) {
                try {
                    retriever.release();
                } catch (Exception ex) {
                    android.util.Log.w("DoClip", "Unable to release the frame reader", ex);
                }
            }
        }
    }

    /** Past the opening, which is black in most films, without reading far into a long video. */
    private static long posterTimeUs(long durationUs) {
        return Math.max(POSTER_MIN_US, Math.min(POSTER_MAX_US, durationUs / 10));
    }

    private static boolean save(
            MediaMetadataRetriever retriever, long timeUs, int width, File target)
            throws IOException {
        Bitmap frame = retriever.getFrameAtTime(timeUs, MediaMetadataRetriever.OPTION_CLOSEST_SYNC);
        if (frame == null) return false;
        int height = Math.max(1, frame.getHeight() * width / Math.max(1, frame.getWidth()));
        Bitmap scaled = Bitmap.createScaledBitmap(frame, width, height, true);
        File partial = new File(target.getPath() + ".part");
        try (OutputStream out = new FileOutputStream(partial)) {
            scaled.compress(Bitmap.CompressFormat.JPEG, 80, out);
        } finally {
            scaled.recycle();
            if (scaled != frame) frame.recycle();
        }
        return partial.renameTo(target);
    }
}
