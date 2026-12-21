package com.alexgalhardo.doclip;

import android.app.Activity;
import android.app.Dialog;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.graphics.Color;
import android.media.MediaCodec;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.media.MediaMetadataRetriever;
import android.media.MediaMuxer;
import android.media.MediaPlayer;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.view.DisplayCutout;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.graphics.Insets;
import android.graphics.drawable.GradientDrawable;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.MediaController;
import android.widget.TextView;
import android.widget.VideoView;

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
import java.util.HashMap;
import java.util.Map;

public final class DoClipActivity extends NativeActivity {
    private static final int PICK_VIDEO_REQ = 41;
    private static final int PICK_IMAGE_REQ = 42;
    private String pendingPurpose = "vault";
    private long pendingCoverVaultId = 0;
    private String initialSharedText = null;
    private volatile int safeTopDp = 0;
    private volatile int safeBottomDp = 0;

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
    private native void onDownloadProgress(int stage, int percent, String label);
    private native void onStatusMessage(String message, boolean isError);
    private native void onSharedLink(String url);
    private native void onBackKey();
    private native void onSafeInsetsChanged(int topDp, int bottomDp);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        configureNonFullscreenSystemBars(getWindow());
        installSafeAreaInsetListener();
        captureShareIntent(getIntent());
    }

    /**
     * Enforces non-fullscreen system bars (pure black status bar + navigation bar) so the
     * top header and bottom navigation never overlap the punch-hole camera cutout or native
     * 3-button Android navigation bar (e.g. Samsung Galaxy S20 FE).
     */
    private void configureNonFullscreenSystemBars(Window window) {
        if (window == null) return;
        window.clearFlags(WindowManager.LayoutParams.FLAG_FULLSCREEN);
        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        window.setStatusBarColor(Color.BLACK);
        window.setNavigationBarColor(Color.BLACK);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(true);
        }
    }

    private int readSystemDimenPx(String name) {
        int resId = getResources().getIdentifier(name, "dimen", "android");
        return resId > 0 ? getResources().getDimensionPixelSize(resId) : 0;
    }

    private int[] extractSafeInsetsPx(WindowInsets insets) {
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
        try {
            onSafeInsetsChanged(safeTopDp, safeBottomDp);
        } catch (UnsatisfiedLinkError ignored) {
            // Native library not bound yet; querySafeInsets() will sync once Slint boots.
        }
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

    public void querySafeInsets() {
        runOnUiThread(() -> {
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

    private GradientDrawable roundedBox(int fillColor, int strokeColor, int radiusDp) {
        float density = getResources().getDisplayMetrics().density;
        GradientDrawable gd = new GradientDrawable();
        gd.setColor(fillColor);
        gd.setCornerRadius(radiusDp * density);
        if (strokeColor != 0) {
            gd.setStroke(Math.max(1, Math.round(density)), strokeColor);
        }
        return gd;
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    /**
     * Opens a NON-FULLSCREEN native Android VideoView + MediaController dialog respecting
     * top status bar / punch-hole camera cutout and bottom 3-button Android navigation bar,
     * styled in DoClip's pure monochrome theme with 0.5x..2x speed pills and -5s/+5s seek controls.
     */
    public void playVideo(String pathOrUrl, String title) {
        runOnUiThread(() -> {
            try {
                Dialog dialog = new Dialog(this, android.R.style.Theme_Material_NoActionBar);
                dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
                configureNonFullscreenSystemBars(dialog.getWindow());

                LinearLayout root = new LinearLayout(this);
                root.setOrientation(LinearLayout.VERTICAL);
                root.setBackgroundColor(Color.BLACK);
                root.setFitsSystemWindows(true);
                root.setOnApplyWindowInsetsListener((view, insets) -> {
                    int[] safe = extractSafeInsetsPx(insets);
                    view.setPadding(0, safe[0], 0, safe[1]);
                    return insets;
                });

                // Safe Header strictly below punch-hole camera / status bar
                LinearLayout header = new LinearLayout(this);
                header.setOrientation(LinearLayout.HORIZONTAL);
                header.setPadding(dp(16), dp(12), dp(16), dp(12));
                header.setBackgroundColor(Color.BLACK);
                header.setGravity(Gravity.CENTER_VERTICAL);

                TextView titleView = new TextView(this);
                titleView.setText(title == null || title.isEmpty() ? "DoClip Preview" : title);
                titleView.setTextColor(Color.WHITE);
                titleView.setTextSize(15f);
                titleView.setSingleLine(true);
                titleView.setLayoutParams(new LinearLayout.LayoutParams(
                        0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                Button closeBtn = new Button(this);
                closeBtn.setText("Close");
                closeBtn.setAllCaps(false);
                closeBtn.setTextColor(Color.BLACK);
                closeBtn.setTextSize(12f);
                closeBtn.setBackground(roundedBox(Color.WHITE, 0, 8));
                closeBtn.setPadding(dp(16), dp(6), dp(16), dp(6));
                closeBtn.setMinimumHeight(dp(34));
                closeBtn.setMinHeight(dp(34));
                closeBtn.setOnClickListener(v -> dialog.dismiss());

                header.addView(titleView);
                header.addView(closeBtn);
                root.addView(header);

                // Divider
                View topDivider = new View(this);
                topDivider.setBackgroundColor(Color.parseColor("#1F1F1F"));
                topDivider.setLayoutParams(new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, Math.max(1, dp(1))));
                root.addView(topDivider);

                // Monochrome Playback Speed Bar (0.5x, 1x, 1.25x, 1.5x, 2x)
                LinearLayout speedBar = new LinearLayout(this);
                speedBar.setOrientation(LinearLayout.HORIZONTAL);
                speedBar.setPadding(dp(12), dp(10), dp(12), dp(10));
                speedBar.setBackgroundColor(Color.parseColor("#0A0A0A"));
                speedBar.setGravity(Gravity.CENTER);
                LinearLayout.LayoutParams speedWrap = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
                speedWrap.setMargins(dp(16), dp(10), dp(16), dp(10));
                speedBar.setLayoutParams(speedWrap);
                speedBar.setBackground(roundedBox(Color.parseColor("#0A0A0A"), Color.parseColor("#262626"), 10));

                final MediaPlayer[] activePlayer = new MediaPlayer[1];
                final float[] currentSpeed = new float[]{1.0f};
                final float[] speeds = new float[]{0.5f, 1.0f, 1.25f, 1.5f, 2.0f};
                final String[] speedLabels = new String[]{"0.5x", "1x", "1.25x", "1.5x", "2x"};
                final Button[] speedButtons = new Button[speeds.length];

                for (int i = 0; i < speeds.length; i++) {
                    final int idx = i;
                    final float spd = speeds[i];
                    Button btn = new Button(this);
                    btn.setText(speedLabels[i]);
                    btn.setAllCaps(false);
                    btn.setTextSize(11f);
                    btn.setMinimumHeight(dp(32));
                    btn.setMinHeight(dp(32));
                    btn.setPadding(dp(4), dp(4), dp(4), dp(4));
                    btn.setTextColor(spd == 1.0f ? Color.BLACK : Color.WHITE);
                    btn.setBackground(spd == 1.0f
                            ? roundedBox(Color.WHITE, 0, 7)
                            : roundedBox(Color.parseColor("#121212"), Color.parseColor("#333333"), 7));
                    LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                            0, dp(32), 1f);
                    lp.setMargins(dp(3), 0, dp(3), 0);
                    btn.setLayoutParams(lp);
                    btn.setOnClickListener(v -> {
                        currentSpeed[0] = spd;
                        for (int j = 0; j < speedButtons.length; j++) {
                            speedButtons[j].setBackground(j == idx
                                    ? roundedBox(Color.WHITE, 0, 7)
                                    : roundedBox(Color.parseColor("#121212"), Color.parseColor("#333333"), 7));
                            speedButtons[j].setTextColor(j == idx ? Color.BLACK : Color.WHITE);
                        }
                        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M && activePlayer[0] != null) {
                            try {
                                activePlayer[0].setPlaybackParams(
                                        activePlayer[0].getPlaybackParams().setSpeed(spd));
                            } catch (RuntimeException ignored) {
                            }
                        }
                    });
                    speedButtons[i] = btn;
                    speedBar.addView(btn);
                }
                root.addView(speedBar);

                // Safe Video Viewport Stage
                FrameLayout videoContainer = new FrameLayout(this);
                LinearLayout.LayoutParams stageLp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f);
                stageLp.setMargins(dp(16), 0, dp(16), dp(12));
                videoContainer.setLayoutParams(stageLp);
                videoContainer.setBackground(roundedBox(Color.parseColor("#090909"), Color.parseColor("#333333"), 12));
                videoContainer.setClipToPadding(true);

                VideoView videoView = new VideoView(this);
                FrameLayout.LayoutParams vParams = new FrameLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        Gravity.CENTER);
                videoView.setLayoutParams(vParams);

                MediaController controller = new MediaController(this);
                controller.setAnchorView(videoContainer);
                videoView.setMediaController(controller);

                if (pathOrUrl.startsWith("http://") || pathOrUrl.startsWith("https://")) {
                    videoView.setVideoURI(Uri.parse(pathOrUrl));
                } else {
                    videoView.setVideoPath(pathOrUrl);
                }

                // Bottom Monochrome Transport Controls strictly ABOVE the 48dp Android 3-button nav bar
                LinearLayout transportBar = new LinearLayout(this);
                transportBar.setOrientation(LinearLayout.HORIZONTAL);
                transportBar.setGravity(Gravity.CENTER);
                transportBar.setPadding(dp(12), dp(10), dp(12), dp(10));
                LinearLayout.LayoutParams transLp = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
                transLp.setMargins(dp(16), 0, dp(16), dp(16));
                transportBar.setLayoutParams(transLp);
                transportBar.setBackground(roundedBox(Color.parseColor("#0A0A0A"), Color.parseColor("#262626"), 12));

                Button back5Btn = new Button(this);
                back5Btn.setText("\u21BA -5s");
                back5Btn.setAllCaps(false);
                back5Btn.setTextSize(12f);
                back5Btn.setTextColor(Color.WHITE);
                back5Btn.setBackground(roundedBox(Color.parseColor("#121212"), Color.parseColor("#333333"), 9));
                LinearLayout.LayoutParams seekLp = new LinearLayout.LayoutParams(0, dp(42), 1f);
                seekLp.setMargins(dp(4), 0, dp(4), 0);
                back5Btn.setLayoutParams(seekLp);
                back5Btn.setOnClickListener(v -> {
                    int pos = Math.max(0, videoView.getCurrentPosition() - 5000);
                    videoView.seekTo(pos);
                });

                Button playPauseBtn = new Button(this);
                playPauseBtn.setText("\u275A\u275A Pause");
                playPauseBtn.setAllCaps(false);
                playPauseBtn.setTextSize(13f);
                playPauseBtn.setTextColor(Color.BLACK);
                playPauseBtn.setBackground(roundedBox(Color.WHITE, 0, 9));
                LinearLayout.LayoutParams ppLp = new LinearLayout.LayoutParams(0, dp(42), 1.6f);
                ppLp.setMargins(dp(4), 0, dp(4), 0);
                playPauseBtn.setLayoutParams(ppLp);
                playPauseBtn.setOnClickListener(v -> {
                    if (videoView.isPlaying()) {
                        videoView.pause();
                        playPauseBtn.setText("\u25B6 Play");
                    } else {
                        videoView.start();
                        playPauseBtn.setText("\u275A\u275A Pause");
                    }
                });

                Button fwd5Btn = new Button(this);
                fwd5Btn.setText("\u21BB +5s");
                fwd5Btn.setAllCaps(false);
                fwd5Btn.setTextSize(12f);
                fwd5Btn.setTextColor(Color.WHITE);
                fwd5Btn.setBackground(roundedBox(Color.parseColor("#121212"), Color.parseColor("#333333"), 9));
                LinearLayout.LayoutParams fwdLp = new LinearLayout.LayoutParams(0, dp(42), 1f);
                fwdLp.setMargins(dp(4), 0, dp(4), 0);
                fwd5Btn.setLayoutParams(fwdLp);
                fwd5Btn.setOnClickListener(v -> {
                    int dur = videoView.getDuration();
                    int pos = videoView.getCurrentPosition() + 5000;
                    videoView.seekTo(dur > 0 ? Math.min(dur, pos) : pos);
                });

                transportBar.addView(back5Btn);
                transportBar.addView(playPauseBtn);
                transportBar.addView(fwd5Btn);

                videoView.setOnPreparedListener(mp -> {
                    activePlayer[0] = mp;
                    mp.setLooping(false);
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                        try {
                            mp.setPlaybackParams(mp.getPlaybackParams().setSpeed(currentSpeed[0]));
                        } catch (RuntimeException ignored) {
                        }
                    }
                    videoView.start();
                    playPauseBtn.setText("\u275A\u275A Pause");
                    controller.show(2500);
                });
                videoView.setOnCompletionListener(mp -> playPauseBtn.setText("\u25B6 Replay"));
                videoView.setOnErrorListener((mp, what, extra) -> {
                    onStatusMessage("Unable to play this file in native player.", true);
                    dialog.dismiss();
                    return true;
                });

                videoContainer.addView(videoView);
                root.addView(videoContainer);
                root.addView(transportBar);

                dialog.setContentView(root);
                dialog.show();
                root.requestApplyInsets();
            } catch (RuntimeException ex) {
                onStatusMessage("Error opening video player: " + ex.getMessage(), true);
            }
        });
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
                onStatusMessage("Não foi possível abrir o seletor de vídeos.", true);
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
                onStatusMessage("Unable to open image picker.", true);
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
                        onStatusMessage("Cover image exceeds maximum 5 MB limit.", true);
                        return;
                    }
                    out.write(buf, 0, r);
                }
            }
            onImagePicked(vaultId, dest.getAbsolutePath());
        } catch (Exception ex) {
            onStatusMessage("Error importing cover image: " + ex.getMessage(), true);
        }
    }

    private void copyAndProbeVideo(Uri uri, String purpose) {
        try {
            String displayName = queryDisplayName(uri);
            File uploadsDir = new File(getFilesDir(), "uploads");
            uploadsDir.mkdirs();
            File dest = new File(uploadsDir, "pick_" + System.currentTimeMillis() + ".mp4");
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
            MediaMetadataRetriever retriever = new MediaMetadataRetriever();
            try {
                retriever.setDataSource(dest.getAbsolutePath());
                String durMs = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION);
                String wStr = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH);
                String hStr = retriever.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT);
                if (durMs != null) durationSecs = Double.parseDouble(durMs) / 1000.0;
                if (wStr != null) width = Integer.parseInt(wStr);
                if (hStr != null) height = Integer.parseInt(hStr);
            } finally {
                retriever.release();
            }

            if (durationSecs > 600.0) {
                dest.delete();
                onStatusMessage("Vídeo excede o limite máximo de 10 minutos (10:00).", true);
                return;
            }

            onVideoPicked(purpose, dest.getAbsolutePath(), displayName, durationSecs, width, height, dest.length());
        } catch (Exception ex) {
            onStatusMessage("Erro ao importar vídeo do celular: " + ex.getMessage(), true);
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

    /**
     * Native Android MP4 trim using MediaExtractor + MediaMuxer (works offline on Android API 26+).
     */
    public void trimVideoLocal(String inputPath, String outputPath, String startSecsStr, String endSecsStr) {
        new Thread(() -> {
            try {
                double startSecs = Double.parseDouble(startSecsStr);
                double endSecs = Double.parseDouble(endSecsStr);
                muxSegment(inputPath, outputPath, (long) (startSecs * 1_000_000.0), (long) (endSecs * 1_000_000.0));
                File outFile = new File(outputPath);
                JSONObject obj = new JSONObject();
                obj.put("file_path", outFile.getAbsolutePath());
                obj.put("file_name", outFile.getName());
                obj.put("duration_secs", Math.max(0.0, endSecs - startSecs));
                obj.put("size_bytes", outFile.length());
                onMediaJobFinished("edit", obj.toString());
            } catch (Exception ex) {
                onStatusMessage("Erro ao cortar vídeo no Android: " + ex.getMessage(), true);
            }
        }, "DoClip-Trim").start();
    }

    /**
     * Native Android automatic 60-second Reels splitter using MediaExtractor + MediaMuxer.
     */
    public void splitVideo60Local(String inputPath, String outputDir, String baseName, String totalDurStr) {
        new Thread(() -> {
            try {
                double totalDur = Double.parseDouble(totalDurStr);
                if (totalDur <= 60.0 || totalDur > 600.0) {
                    onStatusMessage("O vídeo deve ter entre 1 e 10 minutos para corte de 60 segundos.", true);
                    return;
                }
                File dir = new File(outputDir);
                dir.mkdirs();

                org.json.JSONArray arr = new org.json.JSONArray();
                double cursor = 0.0;
                int part = 1;
                while (cursor < totalDur - 0.05) {
                    double end = Math.min(cursor + 60.0, totalDur);
                    String fileName = String.format("%s_parte%02d.mp4", baseName, part);
                    File outFile = new File(dir, fileName);
                    muxSegment(inputPath, outFile.getAbsolutePath(),
                            (long) (cursor * 1_000_000.0),
                            (long) (end * 1_000_000.0));
                    JSONObject item = new JSONObject();
                    item.put("title", String.format("%s_parte%02d", baseName, part));
                    item.put("file_name", fileName);
                    item.put("file_path", outFile.getAbsolutePath());
                    item.put("duration_secs", end - cursor);
                    item.put("size_bytes", outFile.length());
                    arr.put(item);
                    cursor = end;
                    part++;
                }
                JSONObject payload = new JSONObject();
                payload.put("clips", arr);
                onMediaJobFinished("split60", payload.toString());
            } catch (Exception ex) {
                onStatusMessage("Erro no corte automático 60s: " + ex.getMessage(), true);
            }
        }, "DoClip-Split60").start();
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
                        onDownloadProgress(stage, percent, label);
                    }

                    @Override
                    public void onStatus(String message, boolean isError) {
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
                        onDownloadProgress(stage, percent, label);
                    }

                    @Override
                    public void onStatus(String message, boolean isError) {
                        onStatusMessage(message, isError);
                    }

                    @Override
                    public void onDownloadComplete(String assetJson) {}
                }
        ), "DoClip-UpdateYtDlp").start();
    }

    /**
     * 2-Stage download via PC DoClip LAN server:
     * Stage 1: POST /api/v1/downloads/probe (fetches video preview metadata)
     * Stage 2: POST /api/v1/downloads/start + poll GET /api/v1/downloads/jobs/{id} (0..100%)
     */
    public void remoteDownload(String serverUrl, String requestJson, String outputDir) {
        new Thread(() -> {
            try {
                String base = serverUrl.trim();
                while (base.endsWith("/")) base = base.substring(0, base.length() - 1);

                // Stage 1: Probe URL metadata & preview
                onDownloadProgress(1, 20, "Etapa 1/2: Buscando vídeo e preview...");
                JSONObject reqObj = new JSONObject(requestJson);
                JSONObject probePayload = new JSONObject();
                probePayload.put("platform", reqObj.optString("platform", "youtube"));
                probePayload.put("url", reqObj.optString("url", ""));

                String probeBody = postJson(base + "/api/v1/downloads/probe", probePayload.toString(), 60000);
                JSONObject probeJson = new JSONObject(probeBody);
                String previewTitle = probeJson.optString("title", "Vídeo");
                onDownloadProgress(2, 0, "Etapa 2/2: Preview OK (" + previewTitle + ") — baixando 0%");

                // Stage 2: Start background download job & poll 0..100%
                String startBody = postJson(base + "/api/v1/downloads/start", requestJson, 30000);
                String jobId = new JSONObject(startBody).getString("job_id");

                JSONObject asset = null;
                while (asset == null) {
                    Thread.sleep(300);
                    String statusBody = getJson(base + "/api/v1/downloads/jobs/" + jobId, 15000);
                    JSONObject job = new JSONObject(statusBody);
                    String st = job.optString("stage", "downloading");
                    int pct = (int) Math.round(job.optDouble("percent", 0.0));
                    if ("downloading".equals(st)) {
                        onDownloadProgress(2, pct, "Etapa 2/2: Baixando vídeo... " + pct + "%");
                    } else if ("done".equals(st)) {
                        asset = job.getJSONObject("asset");
                    } else {
                        String err = job.optString("error", "Falha no download.");
                        onDownloadProgress(0, 0, "");
                        onStatusMessage("Servidor PC: " + err, true);
                        return;
                    }
                }

                onDownloadProgress(2, 95, "Etapa 2/2: Salvando arquivo no celular...");
                long remoteId = asset.getLong("id");
                String fileName = asset.optString("file_name", "meme.mp4");

                File dir = new File(outputDir);
                dir.mkdirs();
                File localFile = new File(dir, fileName);

                URL mediaUrl = new URL(base + "/media/" + remoteId);
                HttpURLConnection dl = (HttpURLConnection) mediaUrl.openConnection();
                dl.setConnectTimeout(15000);
                dl.setReadTimeout(120000);
                try (InputStream in = dl.getInputStream();
                     OutputStream out = new FileOutputStream(localFile)) {
                    byte[] buf = new byte[32768];
                    for (int r; (r = in.read(buf)) != -1; ) {
                        out.write(buf, 0, r);
                    }
                }

                asset.put("local_file_path", localFile.getAbsolutePath());
                asset.put("local_size_bytes", localFile.length());
                onDownloadProgress(0, 100, "");
                onMediaJobFinished("download", asset.toString());
            } catch (Exception ex) {
                onDownloadProgress(0, 0, "");
                onStatusMessage("Falha no download via servidor PC LAN: " + ex.getMessage(), true);
            }
        }, "DoClip-Download").start();
    }

    private static String postJson(String endpoint, String jsonBody, int readTimeoutMs) throws IOException {
        URL url = new URL(endpoint);
        HttpURLConnection conn = (HttpURLConnection) url.openConnection();
        conn.setRequestMethod("POST");
        conn.setConnectTimeout(15000);
        conn.setReadTimeout(readTimeoutMs);
        conn.setDoOutput(true);
        conn.setRequestProperty("Content-Type", "application/json; charset=utf-8");
        try (OutputStream os = conn.getOutputStream()) {
            os.write(jsonBody.getBytes(StandardCharsets.UTF_8));
        }
        int status = conn.getResponseCode();
        InputStream stream = status >= 400 ? conn.getErrorStream() : conn.getInputStream();
        String body = readAllUtf8(stream);
        if (status >= 400) {
            String err = body;
            try {
                err = new JSONObject(body).optString("error", body);
            } catch (Exception ignored) {
            }
            throw new IOException(err);
        }
        return body;
    }

    private static String getJson(String endpoint, int readTimeoutMs) throws IOException {
        URL url = new URL(endpoint);
        HttpURLConnection conn = (HttpURLConnection) url.openConnection();
        conn.setRequestMethod("GET");
        conn.setConnectTimeout(10000);
        conn.setReadTimeout(readTimeoutMs);
        int status = conn.getResponseCode();
        InputStream stream = status >= 400 ? conn.getErrorStream() : conn.getInputStream();
        String body = readAllUtf8(stream);
        if (status >= 400) {
            throw new IOException(body);
        }
        return body;
    }

    private static void muxSegment(String srcPath, String dstPath, long startUs, long endUs) throws IOException {
        MediaExtractor extractor = new MediaExtractor();
        extractor.setDataSource(srcPath);
        MediaMuxer muxer = new MediaMuxer(dstPath, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4);

        try {
            int trackCount = extractor.getTrackCount();
            Map<Integer, Integer> trackMap = new HashMap<>();
            int maxBufSize = 256 * 1024;

            for (int i = 0; i < trackCount; i++) {
                MediaFormat format = extractor.getTrackFormat(i);
                String mime = format.getString(MediaFormat.KEY_MIME);
                if (mime != null && (mime.startsWith("video/") || mime.startsWith("audio/"))) {
                    extractor.selectTrack(i);
                    int dstIdx = muxer.addTrack(format);
                    trackMap.put(i, dstIdx);
                    if (format.containsKey(MediaFormat.KEY_MAX_INPUT_SIZE)) {
                        maxBufSize = Math.max(maxBufSize, format.getInteger(MediaFormat.KEY_MAX_INPUT_SIZE));
                    }
                }
            }

            muxer.start();
            if (startUs > 0) {
                extractor.seekTo(startUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC);
            }

            ByteBuffer buffer = ByteBuffer.allocate(maxBufSize);
            MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
            long basePts = -1;

            while (true) {
                info.offset = 0;
                info.size = extractor.readSampleData(buffer, 0);
                if (info.size < 0) break;

                long pts = extractor.getSampleTime();
                if (endUs > 0 && pts > endUs) break;

                if (pts >= startUs) {
                    if (basePts < 0) basePts = pts;
                    info.presentationTimeUs = Math.max(0, pts - basePts);
                    info.flags = extractor.getSampleFlags();
                    Integer mapped = trackMap.get(extractor.getSampleTrackIndex());
                    if (mapped != null) {
                        muxer.writeSampleData(mapped, buffer, info);
                    }
                }
                extractor.advance();
            }
            muxer.stop();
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
                onStatusMessage("Unable to open release link: " + ex.getMessage(), true);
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
