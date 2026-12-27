package com.alexgalhardo.doclip;

import android.app.Activity;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.res.Configuration;
import android.database.Cursor;
import android.graphics.Color;
import android.media.MediaCodec;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.media.MediaMetadataRetriever;
import android.media.MediaMuxer;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.util.Log;
import android.view.DisplayCutout;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.graphics.Insets;

import org.json.JSONException;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

public final class DoClipActivity extends NativeActivity {
    private static final int PICK_VIDEO_REQ = 41;
    private static final int PICK_IMAGE_REQ = 42;
    private String pendingPurpose = "vault";
    private long pendingCoverVaultId = 0;
    private volatile String initialSharedText = null;
    private volatile int safeTopDp = 0;
    private volatile int safeBottomDp = 0;
    // Colors of the screen under the system bars, sent by the app. Dark until it says otherwise.
    private int statusBarColor = 0xFF0B0D10;
    private int navigationBarColor = 0xFF0B0D10;
    private boolean lightSystemBars = false;
    private PlayerSession playerSession;
    private Thumbnails thumbnails;

    static {
        // NativeActivity dlopens libapp.so without registering it with this ClassLoader,
        // so without this every `native` method below throws UnsatisfiedLinkError.
        System.loadLibrary("app");
    }

    private native void onVideoPicked(
            String purpose,
            String path,
            String name,
            double durationSecs,
            int width,
            int height,
            long sizeBytes
    );
    private native void onImagePicked(long vaultId, String path);
    private native void onGithubReleaseChecked(String jsonBody);
    private volatile boolean updateMonitorStarted = false;
    private native void onMediaJobFinished(String kind, String jsonPayload);
    private native void onDownloadProgress(int stage, int percent);
    private native void onStatusMessage(String message, boolean isError);
    private native void onFailure(String area, String message);
    private native void onSharedLink(String url);
    private native void onBackKey();
    private native void onSafeInsetsChanged(int topDp, int bottomDp);
    private native void onFontScaleChanged(int percent);
    private native void onPlayerVolumeChanged(int volumePct);
    private native void onPlayerRepeatChanged(boolean repeat);
    private native void onPlayerState(
            int mode, String title, boolean playing, int positionMs, int durationMs);
    private native void onThumbnail(String kind, String videoPath, int index, String imagePath);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // Before super.onCreate: it starts the Rust thread, which asks for the pending share.
        captureShareIntent(getIntent());
        CrashReport.install(getApplicationContext());
        super.onCreate(savedInstanceState);
        applyAppSystemBars();
        installSafeAreaInsetListener();
    }

    @Override
    protected void onStop() {
        // There is no foreground service, so playback waits for the app to be visible again.
        if (playerSession != null) playerSession.pause();
        super.onStop();
    }

    @Override
    protected void onDestroy() {
        // Player windows must be gone before the activity window they are attached to.
        if (playerSession != null) playerSession.release();
        super.onDestroy();
        // Slint's event loop can only be initialised once per process, so a relaunch that
        // reused this process would panic inside android_main.
        android.os.Process.killProcess(android.os.Process.myPid());
    }

    /**
     * Enforces non-fullscreen system bars in the given colors, so the top header and bottom
     * navigation never overlap the punch-hole camera cutout or native 3-button Android navigation
     * bar (e.g. Samsung Galaxy S20 FE). {@code light} asks for dark icons on the bars.
     */
    void configureNonFullscreenSystemBars(Window window, int status, int navigation, boolean light) {
        if (window == null) return;
        window.clearFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN);
        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        window.setStatusBarColor(status);
        window.setNavigationBarColor(navigation);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(true);
            // Android 11 crashes when the controller is asked for before the window has a decor,
            // which is the case of the player dialog.
            window.getDecorView();
            WindowInsetsController bars = window.getInsetsController();
            if (bars == null) return;
            int icons = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            bars.setSystemBarsAppearance(light ? icons : 0, icons);
        } else {
            window.getDecorView().setSystemUiVisibility(light
                    ? View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                    : View.SYSTEM_UI_FLAG_VISIBLE);
        }
    }

    /** The system bars follow the theme of the app. Colors are "#rrggbb". */
    public void setSystemBars(String status, String navigation, String light) {
        runOnUiThread(() -> {
            statusBarColor = Color.parseColor(status);
            navigationBarColor = Color.parseColor(navigation);
            lightSystemBars = Boolean.parseBoolean(light);
            applyAppSystemBars();
        });
    }

    private void applyAppSystemBars() {
        configureNonFullscreenSystemBars(
                getWindow(), statusBarColor, navigationBarColor, lightSystemBars);
    }

    private int readSystemDimenPx(String name) {
        int resId = getResources().getIdentifier(name, "dimen", "android");
        return resId > 0 ? getResources().getDimensionPixelSize(resId) : 0;
    }

    int[] extractSafeInsetsPx(WindowInsets insets) {
        int topPx = readSystemDimenPx("status_bar_height");
        int bottomPx = readSystemDimenPx("navigation_bar_height");
        if (insets != null) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                Insets bars = insets.getInsetsIgnoringVisibility(
                        WindowInsets.Type.statusBars()
                                | WindowInsets.Type.displayCutout()
                                | WindowInsets.Type.navigationBars()
                );
                topPx = Math.max(topPx, bars.top);
                bottomPx = Math.max(bottomPx, bars.bottom);
            } else {
                topPx = Math.max(topPx, insets.getSystemWindowInsetTop());
                bottomPx = Math.max(bottomPx, insets.getSystemWindowInsetBottom());
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                    DisplayCutout cutout = insets.getDisplayCutout();
                    if (cutout != null) {
                        topPx = Math.max(topPx, cutout.getSafeInsetTop());
                        bottomPx = Math.max(bottomPx, cutout.getSafeInsetBottom());
                    }
                }
            }
        }
        return new int[]{topPx, bottomPx};
    }

    private void dispatchSafeInsets(WindowInsets insets) {
        int[] px = extractSafeInsetsPx(insets);
        float density = Math.max(1.0f, getResources().getDisplayMetrics().density);
        // Add 4dp breathing margin so headers and bottom nav never kiss system icons
        int measuredTop = Math.round(px[0] / density);
        int measuredBottom = Math.round(px[1] / density);
        safeTopDp = Math.max(38, measuredTop > 0 ? measuredTop + 4 : 42);
        safeBottomDp = Math.max(48, measuredBottom > 0 ? measuredBottom + 4 : 52);
        onSafeInsetsChanged(safeTopDp, safeBottomDp);
    }

    private void installSafeAreaInsetListener() {
        View decor = getWindow() != null ? getWindow().getDecorView() : null;
        if (decor == null) return;
        decor.setOnApplyWindowInsetsListener((view, insets) -> {
            dispatchSafeInsets(insets);
            return view.onApplyWindowInsets(insets);
        });
        decor.post(() -> {
            dispatchSafeInsets(decor.getRootWindowInsets());
            decor.requestApplyInsets();
        });
    }

    @Override
    protected void onResume() {
        super.onResume();
        querySafeInsets();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            querySafeInsets();
        }
    }

    @Override
    public void onConfigurationChanged(Configuration config) {
        super.onConfigurationChanged(config);
        // The font size and the insets may both have changed; the activity is not recreated.
        querySafeInsets();
    }

    public void querySafeInsets() {
        runOnUiThread(() -> {
            onFontScaleChanged(Math.round(getResources().getConfiguration().fontScale * 100));
            View decor = getWindow() != null ? getWindow().getDecorView() : null;
            WindowInsets rootInsets = decor != null ? decor.getRootWindowInsets() : null;
            dispatchSafeInsets(rootInsets);
            if (decor != null) {
                decor.requestApplyInsets();
            }
        });
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        captureShareIntent(intent);
        if (initialSharedText != null) {
            String url = initialSharedText;
            initialSharedText = null;
            onSharedLink(url);
        }
    }

    private void captureShareIntent(Intent intent) {
        if (intent != null && Intent.ACTION_SEND.equals(intent.getAction())) {
            String shared = intent.getStringExtra(Intent.EXTRA_TEXT);
            if (shared != null && !shared.trim().isEmpty()) {
                initialSharedText = shared.trim();
            }
        }
    }

    public void checkPendingSharedLink() {
        if (initialSharedText != null) {
            String url = initialSharedText;
            initialSharedText = null;
            onSharedLink(url);
        }
    }

    @Override
    public void onBackPressed() {
        onBackKey();
    }

    /**
     * Plays a file or URL in the {@link PlayerSession}; {@code optionsJson} carries the saved volume
     * and the localized control labels.
     */
    public void playVideo(String pathOrUrl, String title, String optionsJson) {
        runOnUiThread(() -> {
            try {
                session().play(pathOrUrl, title, new JSONObject(optionsJson));
            } catch (JSONException | RuntimeException ex) {
                fail("playback", "Error opening video player: " + ex.getMessage(),
                        "@mobile.err_playback", ex);
            }
        });
    }

    /**
     * Commands from the Slint audio bar and shell: toggle, toggle-repeat, seek, expand, stop,
     * suppress, hide, restore.
     */
    public void playerCommand(String command, String value) {
        runOnUiThread(() -> {
            if (playerSession == null) return;
            try {
                switch (command) {
                    case "toggle":
                        playerSession.toggle();
                        break;
                    case "toggle-repeat":
                        playerSession.toggleRepeat();
                        break;
                    case "seek":
                        playerSession.seekToFraction(Float.parseFloat(value));
                        break;
                    case "expand":
                        playerSession.openFull(false);
                        break;
                    case "stop":
                        playerSession.stop();
                        break;
                    case "suppress":
                        playerSession.setSuppressed(true, false);
                        break;
                    case "hide":
                        playerSession.setSuppressed(true, true);
                        break;
                    case "restore":
                        playerSession.setSuppressed(false, false);
                        break;
                    default:
                        break;
                }
            } catch (RuntimeException ex) {
                fail("playback", "Player error: " + ex.getMessage(), "@mobile.err_playback", ex);
            }
        });
    }

    /** Queues poster or filmstrip extraction; frames come back through {@code onThumbnail}. */
    public void requestThumbnail(String kind, String videoPath) {
        runOnUiThread(() -> {
            if (thumbnails == null) {
                thumbnails = new Thumbnails(getCacheDir(), this::onThumbnail);
            }
            thumbnails.request(kind, videoPath);
        });
    }

    private PlayerSession session() {
        if (playerSession == null) playerSession = new PlayerSession(this);
        return playerSession;
    }

    int safeBottomDp() {
        return Math.max(48, safeBottomDp);
    }

    void reportPlayerState(int mode, String title, boolean playing, int positionMs, int durationMs) {
        onPlayerState(mode, title, playing, positionMs, durationMs);
    }

    void reportPlayerVolume(int volumePct) {
        onPlayerVolumeChanged(volumePct);
    }

    void reportPlayerRepeat(boolean repeat) {
        onPlayerRepeatChanged(repeat);
    }

    void reportPlayerError(String message, String text, String detail) {
        onFailure("playback", message + " " + detail);
        onStatusMessage(text, true);
    }

    /** The detail of an "@key|detail" status message, for the error reports. */
    private static String detailOf(String message) {
        return message.substring(message.indexOf('|') + 1);
    }

    /**
     * Files an error report with the stack trace and shows the failure. {@code text} names a text of
     * the app, as "@key".
     */
    private void fail(String area, String message, String text, Throwable error) {
        onFailure(area, message + "\n" + Log.getStackTraceString(error));
        onStatusMessage(text, true);
    }

    /**
     * GitHub REST call for the Rust error reporter, which has no curl on Android. Blocking, and
     * never called from the UI thread. The token must not appear in any exception message.
     */
    public String githubRequest(String method, String path, String token, String body)
            throws IOException {
        URL url = new URL("https://api.github.com/" + path);
        HttpURLConnection conn = (HttpURLConnection) url.openConnection();
        try {
            conn.setRequestMethod(method);
            conn.setConnectTimeout(15000);
            conn.setReadTimeout(30000);
            conn.setInstanceFollowRedirects(false);
            conn.setRequestProperty("Authorization", "Bearer " + token);
            conn.setRequestProperty("Accept", "application/vnd.github+json");
            conn.setRequestProperty("User-Agent", "DoClip-Telemetry");
            if (!body.isEmpty()) {
                conn.setDoOutput(true);
                conn.setRequestProperty("Content-Type", "application/json; charset=utf-8");
                try (OutputStream os = conn.getOutputStream()) {
                    os.write(body.getBytes(StandardCharsets.UTF_8));
                }
            }
            int status = conn.getResponseCode();
            if (status < 200 || status >= 300) {
                throw new IOException("GitHub HTTP " + status);
            }
            try (InputStream in = conn.getInputStream()) {
                return readAllUtf8(in);
            }
        } finally {
            conn.disconnect();
        }
    }

    /**
     * Opens the Android system picker for selecting a local video from the phone's gallery.
     */
    public void pickVideo(String purpose) {
        runOnUiThread(() -> {
            pendingPurpose = purpose == null ? "vault" : purpose;
            try {
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                if ("vault".equals(pendingPurpose)) {
                    intent.setType("*/*");
                    intent.putExtra(
                            Intent.EXTRA_MIME_TYPES,
                            new String[]{"video/*", "audio/*"}
                    );
                } else {
                    intent.setType("video/*");
                }
                intent.putExtra(Intent.EXTRA_LOCAL_ONLY, true);
                startActivityForResult(intent, PICK_VIDEO_REQ);
            } catch (RuntimeException ex) {
                onStatusMessage("@mobile.err_picker", true);
            }
        });
    }

    /**
     * Opens the Android system image picker for selecting a playlist cover (PNG/JPG/WebP).
     */
    public void pickImage(String vaultIdStr) {
        runOnUiThread(() -> {
            try {
                pendingCoverVaultId = Long.parseLong(vaultIdStr);
            } catch (NumberFormatException ex) {
                pendingCoverVaultId = 0;
            }
            try {
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("image/*");
                intent.putExtra(
                        Intent.EXTRA_MIME_TYPES,
                        new String[]{"image/png", "image/jpeg", "image/webp"}
                );
                intent.putExtra(Intent.EXTRA_LOCAL_ONLY, true);
                startActivityForResult(intent, PICK_IMAGE_REQ);
            } catch (RuntimeException ex) {
                onStatusMessage("@mobile.err_image_picker", true);
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (resultCode != Activity.RESULT_OK || data == null || data.getData() == null) return;

        final Uri uri = data.getData();
        if (requestCode == PICK_VIDEO_REQ) {
            final String purpose = pendingPurpose;
            new Thread(() -> copyAndProbeVideo(uri, purpose), "DoClip-Pick").start();
        } else if (requestCode == PICK_IMAGE_REQ) {
            final long vaultId = pendingCoverVaultId;
            new Thread(() -> copyPickedCoverImage(uri, vaultId), "DoClip-PickCover").start();
        }
    }

    private void copyPickedCoverImage(Uri uri, long vaultId) {
        try {
            File uploadsDir = new File(getFilesDir(), "uploads");
            uploadsDir.mkdirs();
            File dest = new File(uploadsDir, "cover_" + System.currentTimeMillis() + ".img");
            long total = 0;
            final long maxAllowed = 5L * 1024L * 1024L + 1024L;
            try (InputStream in = getContentResolver().openInputStream(uri);
                 OutputStream out = new FileOutputStream(dest)) {
                if (in == null) throw new IOException("Image unavailable");
                byte[] buf = new byte[16384];
                for (int r; (r = in.read(buf)) != -1; ) {
                    total += r;
                    if (total > maxAllowed) {
                        out.close();
                        dest.delete();
                        onStatusMessage("@mobile.err_cover_too_large", true);
                        return;
                    }
                    out.write(buf, 0, r);
                }
            }
            onImagePicked(vaultId, dest.getAbsolutePath());
        } catch (Exception ex) {
            fail("upload", "Error importing cover image: " + ex.getMessage(),
                    "@mobile.err_cover_import", ex);
        }
    }

    private void copyAndProbeVideo(Uri uri, String purpose) {
        // `discard_picked_copies` in src/mobile.rs sweeps these names when the app starts.
        File uploadsDir = new File(getFilesDir(), "uploads");
        File dest = new File(uploadsDir, "pick_" + System.currentTimeMillis() + ".mp4");
        try {
            String displayName = queryDisplayName(uri);
            uploadsDir.mkdirs();
            try (InputStream in = getContentResolver().openInputStream(uri);
                 OutputStream out = new FileOutputStream(dest)) {
                if (in == null) throw new IOException("Arquivo indisponível");
                byte[] buf = new byte[32768];
                for (int r; (r = in.read(buf)) != -1; ) {
                    out.write(buf, 0, r);
                }
            }

            double durationSecs = 0.0;
            int width = 0;
            int height = 0;
            boolean hasVideo;
            String mime;
            MediaMetadataRetriever retriever = new MediaMetadataRetriever();
            try {
                retriever.setDataSource(dest.getAbsolutePath());
                String durMs = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION);
                String wStr = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH);
                String hStr = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT);
                if (durMs != null) durationSecs = Double.parseDouble(durMs) / 1000.0;
                if (wStr != null) width = Integer.parseInt(wStr);
                if (hStr != null) height = Integer.parseInt(hStr);
                hasVideo = "yes".equals(retriever.extractMetadata(
                        MediaMetadataRetriever.METADATA_KEY_HAS_VIDEO));
                mime = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_MIMETYPE);
            } finally {
                retriever.release();
            }

            if (durationSecs > LocalYtDlpEngine.MAX_DURATION_SECS) {
                dest.delete();
                onStatusMessage("@mobile.err_too_long", true);
                return;
            }

            boolean toLibrary = "vault".equals(purpose);
            if (!hasVideo && !(toLibrary && "audio/mpeg".equals(mime))) {
                dest.delete();
                onStatusMessage(toLibrary
                        ? "@mobile.err_not_video"
                        : "@mobile.err_needs_video", true);
                return;
            }
            // Rust tells audio from video by the extension, which the picked name may lack.
            boolean namedMp3 = displayName.toLowerCase(Locale.ROOT).endsWith(".mp3");
            if (hasVideo == namedMp3) displayName += hasVideo ? ".mp4" : ".mp3";

            onVideoPicked(purpose, dest.getAbsolutePath(), displayName, durationSecs, width, height, dest.length());
        } catch (Exception ex) {
            dest.delete();
            fail("upload", "Error importing video: " + ex.getMessage(), "@mobile.err_import", ex);
        }
    }

    private String queryDisplayName(Uri uri) {
        try (Cursor c = getContentResolver().query(uri, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) {
                    String name = c.getString(idx);
                    if (name != null && !name.trim().isEmpty()) return name;
                }
            }
        } catch (Exception ignored) {
        }
        return "video_" + System.currentTimeMillis() + ".mp4";
    }

    private static boolean isMuxerSupportedInput(String path) {
        if (path == null) return false;
        String lower = path.toLowerCase(Locale.ROOT);
        return lower.endsWith(".mp4") || lower.endsWith(".webm");
    }

    /**
     * Native Android MP4 trim using MediaExtractor + MediaMuxer (works offline on Android API 26+).
     */
    public void trimVideoLocal(String inputPath, String outputPath, String startSecsStr, String endSecsStr) {
        new Thread(() -> {
            try {
                if (!isMuxerSupportedInput(inputPath)) {
                    throw new IOException("Android trim supports MP4 and WebM videos only.");
                }
                double startSecs = Double.parseDouble(startSecsStr);
                double endSecs = Double.parseDouble(endSecsStr);
                double durationSecs = muxSegment(inputPath, outputPath, (long) (startSecs * 1_000_000.0), (long) (endSecs * 1_000_000.0));
                File outFile = new File(outputPath);
                JSONObject obj = new JSONObject();
                obj.put("file_path", outFile.getAbsolutePath());
                obj.put("file_name", outFile.getName());
                obj.put("duration_secs", durationSecs);
                obj.put("size_bytes", outFile.length());
                onMediaJobFinished("edit", obj.toString());
            } catch (Exception ex) {
                new File(outputPath).delete();
                onMediaJobFinished("edit_failed", "{}");
                fail("edit", "Error trimming video: " + ex.getMessage(), "@mobile.err_cut", ex);
            }
        }, "DoClip-Trim").start();
    }

    /**
     * Native Android automatic 60-second Reels splitter using MediaExtractor + MediaMuxer.
     * {@code selectedCsv} lists the 1-based part numbers to generate.
     */
    public void splitVideo60Local(
            String inputPath, String outputDir, String baseName, String totalDurStr, String selectedCsv) {
        new Thread(() -> {
            List<File> written = new ArrayList<>();
            try {
                if (!isMuxerSupportedInput(inputPath)) {
                    throw new IOException("Android 60s split supports MP4 and WebM videos only.");
                }
                double totalDur = Double.parseDouble(totalDurStr);
                Set<Integer> selected = new HashSet<>();
                for (String index : selectedCsv.split(",")) {
                    selected.add(Integer.parseInt(index.trim()));
                }
                if (totalDur <= 60.0 || totalDur > LocalYtDlpEngine.MAX_DURATION_SECS) {
                    onMediaJobFinished("split60_failed", "{}");
                    onStatusMessage("@mobile.err_split_length", true);
                    return;
                }
                File dir = new File(outputDir);
                dir.mkdirs();

                org.json.JSONArray arr = new org.json.JSONArray();
                double cursor = 0.0;
                int part = 1;
                // Same padding as domain::split_part_stem so 100+ parts still sort by name.
                int totalParts = (int) Math.ceil((totalDur - 0.05) / 60.0);
                String partFormat = "%s_parte%0" + Math.max(2, String.valueOf(totalParts).length()) + "d";
                while (cursor < totalDur - 0.05) {
                    double end = Math.min(cursor + 60.0, totalDur);
                    if (!selected.contains(part)) {
                        cursor = end;
                        part++;
                        continue;
                    }
                    String stem = String.format(partFormat, baseName, part);
                    String fileName = stem + ".mp4";
                    File outFile = new File(dir, fileName);
                    written.add(outFile);
                    double durationSecs = muxSegment(inputPath, outFile.getAbsolutePath(),
                            (long) (cursor * 1_000_000.0),
                            (long) (end * 1_000_000.0));
                    JSONObject item = new JSONObject();
                    item.put("title", stem);
                    item.put("file_name", fileName);
                    item.put("file_path", outFile.getAbsolutePath());
                    item.put("duration_secs", durationSecs);
                    item.put("size_bytes", outFile.length());
                    arr.put(item);
                    cursor = end;
                    part++;
                }
                JSONObject payload = new JSONObject();
                payload.put("clips", arr);
                onMediaJobFinished("split60", payload.toString());
            } catch (Exception ex) {
                // The library records nothing on failure, and leftovers would block a new attempt.
                for (File part : written) part.delete();
                onMediaJobFinished("split60_failed", "{}");
                fail("split", "Error splitting video: " + ex.getMessage(), "@mobile.err_split", ex);
            }
        }, "DoClip-Split60").start();
    }

    /**
     * Cancels the currently running on-device yt-dlp download and removes partial files.
     */
    public void cancelActiveDownload() {
        LocalYtDlpEngine.cancelActiveDownload();
    }

    /**
     * Probes remote URL metadata (available video qualities and subtitle tracks) on device.
     */
    public void probeUrl(String url, String cookiesFile) {
        new Thread(() -> {
            try {
                String probeJson = LocalYtDlpEngine.probeUrl(this, url, cookiesFile);
                onMediaJobFinished("probe", probeJson);
            } catch (Exception | OutOfMemoryError | LinkageError ex) {
                try {
                    JSONObject err = new JSONObject();
                    err.put("url", url == null ? "" : url);
                    err.put("error", ex.getMessage() == null ? "Probe failed" : ex.getMessage());
                    onMediaJobFinished("probe_failed", err.toString());
                } catch (JSONException ignored) {
                    onMediaJobFinished("probe_failed", "{}");
                }
            }
        }, "DoClip-Probe").start();
    }

    /**
     * Standalone on-device 2-stage download using embedded CPython ARM64 + QuickJS + FFmpeg + yt-dlp.
     */
    public void localDownload(String requestJson, String outputDir) {
        new Thread(() -> LocalYtDlpEngine.downloadLocal(
                this,
                requestJson,
                outputDir,
                new LocalYtDlpEngine.ProgressSink() {
                    @Override
                    public void onProgress(int stage, int percent, String label) {
                        onDownloadProgress(stage, percent);
                    }

                    @Override
                    public void onStatus(String message, boolean isError) {
                        if (isError) onFailure("download", "On-device yt-dlp error: " + detailOf(message));
                        onStatusMessage(message, isError);
                    }

                    @Override
                    public void onDownloadComplete(String assetJson) {
                        onMediaJobFinished("download", assetJson);
                    }
                }
        ), "DoClip-LocalYtDlp").start();
    }

    /**
     * Updates the on-device yt-dlp zipapp directly from official GitHub Releases without rebuilding the APK.
     */
    public void updateLocalYtDlp() {
        new Thread(() -> LocalYtDlpEngine.updateYtDlp(
                this,
                new LocalYtDlpEngine.ProgressSink() {
                    @Override
                    public void onProgress(int stage, int percent, String label) {
                        onDownloadProgress(stage, percent);
                    }

                    @Override
                    public void onStatus(String message, boolean isError) {
                        if (isError) onFailure("update", "Failed to update built-in yt-dlp: " + detailOf(message));
                        onStatusMessage(message, isError);
                    }

                    @Override
                    public void onDownloadComplete(String assetJson) {}
                }
        ), "DoClip-UpdateYtDlp").start();
    }

    /**
     * Time that becomes zero in the output: the keyframe at or before {@code startUs}, since the
     * frames after it cannot be decoded without it. Leaves the extractor positioned to read it.
     */
    private static long seekToSegmentStart(MediaExtractor extractor, int videoTrack, long startUs)
            throws IOException {
        if (startUs <= 0) return extractor.getSampleTime();
        extractor.seekTo(startUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC);
        while (videoTrack >= 0 && extractor.getSampleTrackIndex() != videoTrack) {
            if (!extractor.advance()) throw new IOException("No video frame at the start of the cut");
        }
        long baseUs = extractor.getSampleTime();
        // Each track seeks on its own and every audio sample is a sync sample, so seeking to startUs
        // left the audio there, seconds after the keyframe. The extra microsecond covers a keyframe
        // time cut to whole microseconds, which would send the video to the keyframe before it.
        extractor.seekTo(baseUs + 1, MediaExtractor.SEEK_TO_PREVIOUS_SYNC);
        return baseUs;
    }

    private static int rotationDegrees(MediaFormat video, String srcPath) throws IOException {
        if (video.containsKey(MediaFormat.KEY_ROTATION)) {
            return video.getInteger(MediaFormat.KEY_ROTATION);
        }
        MediaMetadataRetriever retriever = new MediaMetadataRetriever();
        try {
            retriever.setDataSource(srcPath);
            String degrees = retriever.extractMetadata(
                    MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION);
            return degrees == null ? 0 : Integer.parseInt(degrees);
        } finally {
            retriever.release();
        }
    }

    /** Copies a time range without re-encoding and returns the duration written, in seconds. */
    private static double muxSegment(String srcPath, String dstPath, long startUs, long endUs) throws IOException {
        MediaExtractor extractor = new MediaExtractor();
        extractor.setDataSource(srcPath);
        MediaMuxer muxer = new MediaMuxer(dstPath, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4);

        try {
            int trackCount = extractor.getTrackCount();
            Map<Integer, Integer> trackMap = new HashMap<>();
            int maxBufSize = 256 * 1024;
            int videoTrack = -1;

            for (int i = 0; i < trackCount; i++) {
                MediaFormat format = extractor.getTrackFormat(i);
                String mime = format.getString(MediaFormat.KEY_MIME);
                if (mime != null && (mime.startsWith("video/") || mime.startsWith("audio/"))) {
                    extractor.selectTrack(i);
                    int dstIdx = muxer.addTrack(format);
                    trackMap.put(i, dstIdx);
                    if (videoTrack < 0 && mime.startsWith("video/")) {
                        videoTrack = i;
                        muxer.setOrientationHint(rotationDegrees(format, srcPath));
                    }
                    if (format.containsKey(MediaFormat.KEY_MAX_INPUT_SIZE)) {
                        maxBufSize = Math.max(maxBufSize, format.getInteger(MediaFormat.KEY_MAX_INPUT_SIZE));
                    }
                }
            }

            if (videoTrack < 0 || trackMap.isEmpty()) {
                throw new IOException("No compatible video track found for MediaMuxer.");
            }
            muxer.start();
            long baseUs = seekToSegmentStart(extractor, videoTrack, startUs);

            ByteBuffer buffer = ByteBuffer.allocate(maxBufSize);
            MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();

            while (true) {
                info.offset = 0;
                info.size = extractor.readSampleData(buffer, 0);
                if (info.size < 0) break;

                long pts = extractor.getSampleTime();
                if (endUs > 0 && pts > endUs) break;

                // Earlier samples are audio from before the keyframe, or frames of the previous group.
                if (pts >= baseUs) {
                    info.presentationTimeUs = pts - baseUs;
                    info.flags = extractor.getSampleFlags();
                    Integer mapped = trackMap.get(extractor.getSampleTrackIndex());
                    if (mapped != null) {
                        muxer.writeSampleData(mapped, buffer, info);
                    }
                }
                extractor.advance();
            }
            muxer.stop();
            return (endUs - baseUs) / 1_000_000.0;
        } finally {
            muxer.release();
            extractor.release();
        }
    }

    public void copyToClipboard(String text) {
        final String safeText = text == null ? "" : text;
        runOnUiThread(() -> {
            ClipboardManager cm = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
            if (cm != null) {
                cm.setPrimaryClip(ClipData.newPlainText("DoClip Link", safeText));
            }
        });
    }

    /**
     * Checks public GitHub Releases (`latest`) immediately at session start and every 1 hour.
     */
    public void startAutoUpgradeMonitor() {
        new Thread(this::fetchLatestGithubReleaseOnce, "DoClip-UpdateOnce").start();
        if (updateMonitorStarted) return;
        updateMonitorStarted = true;
        Thread hourly = new Thread(() -> {
            while (true) {
                try {
                    Thread.sleep(3600_000L);
                } catch (InterruptedException ignored) {
                    return;
                }
                fetchLatestGithubReleaseOnce();
            }
        }, "DoClip-UpdateHourly");
        hourly.setDaemon(true);
        hourly.start();
    }

    private void fetchLatestGithubReleaseOnce() {
        try {
            URL url = new URL("https://api.github.com/repos/AlexGalhardo/doclip/releases/latest");
            HttpURLConnection conn = (HttpURLConnection) url.openConnection();
            conn.setRequestMethod("GET");
            conn.setConnectTimeout(10000);
            conn.setReadTimeout(10000);
            conn.setRequestProperty("Accept", "application/vnd.github+json");
            conn.setRequestProperty("User-Agent", "DoClip-Android-Updater");
            if (conn.getResponseCode() == 200) {
                String body = readAllUtf8(conn.getInputStream());
                if (body != null && !body.trim().isEmpty()) {
                    onGithubReleaseChecked(body);
                }
            }
        } catch (Exception ignored) {
            // Silent when offline
        }
    }

    public void openExternalUrl(String targetUrl) {
        runOnUiThread(() -> {
            try {
                Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(targetUrl));
                startActivity(intent);
            } catch (RuntimeException ex) {
                onStatusMessage("@mobile.err_open_link", true);
            }
        });
    }

    private static String readAllUtf8(InputStream in) throws IOException {
        if (in == null) return "";
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buf = new byte[8192];
        for (int r; (r = in.read(buf)) != -1; ) {
            out.write(buf, 0, r);
        }
        return out.toString(StandardCharsets.UTF_8.name());
    }
}
