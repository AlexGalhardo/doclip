package com.alexgalhardo.memevault;

import android.app.Activity;
import android.app.Dialog;
import android.app.NativeActivity;
import android.content.Intent;
import android.database.Cursor;
import android.graphics.Color;
import android.media.MediaCodec;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.media.MediaMetadataRetriever;
import android.media.MediaMuxer;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.view.Gravity;
import android.view.ViewGroup;
import android.view.Window;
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

public final class MemeVaultActivity extends NativeActivity {
    private static final int PICK_VIDEO_REQ = 41;
    private String pendingPurpose = "vault";
    private String initialSharedText = null;

    private native void onVideoPicked(
            String purpose,
            String path,
            String name,
            double durationSecs,
            int width,
            int height,
            long sizeBytes
    );
    private native void onMediaJobFinished(String kind, String jsonPayload);
    private native void onStatusMessage(String message, boolean isError);
    private native void onSharedLink(String url);
    private native void onBackKey();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        captureShareIntent(getIntent());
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
     * Opens a fullscreen native Android VideoView + MediaController dialog for full-video playback with audio.
     */
    public void playVideo(String pathOrUrl, String title) {
        runOnUiThread(() -> {
            try {
                Dialog dialog = new Dialog(this, android.R.style.Theme_Black_NoTitleBar_Fullscreen);
                dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);

                LinearLayout root = new LinearLayout(this);
                root.setOrientation(LinearLayout.VERTICAL);
                root.setBackgroundColor(Color.BLACK);

                LinearLayout header = new LinearLayout(this);
                header.setOrientation(LinearLayout.HORIZONTAL);
                header.setPadding(24, 20, 24, 20);
                header.setBackgroundColor(Color.parseColor("#111827"));
                header.setGravity(Gravity.CENTER_VERTICAL);

                TextView titleView = new TextView(this);
                titleView.setText(title == null || title.isEmpty() ? "Preview MemeVault" : title);
                titleView.setTextColor(Color.WHITE);
                titleView.setTextSize(16f);
                titleView.setLayoutParams(new LinearLayout.LayoutParams(
                        0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                Button closeBtn = new Button(this);
                closeBtn.setText("Fechar");
                closeBtn.setTextColor(Color.WHITE);
                closeBtn.setBackgroundColor(Color.parseColor("#4F46E5"));
                closeBtn.setOnClickListener(v -> dialog.dismiss());

                header.addView(titleView);
                header.addView(closeBtn);
                root.addView(header);

                FrameLayout videoContainer = new FrameLayout(this);
                videoContainer.setLayoutParams(new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

                VideoView videoView = new VideoView(this);
                FrameLayout.LayoutParams vParams = new FrameLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        Gravity.CENTER);
                videoView.setLayoutParams(vParams);

                MediaController controller = new MediaController(this);
                controller.setAnchorView(videoView);
                videoView.setMediaController(controller);

                if (pathOrUrl.startsWith("http://") || pathOrUrl.startsWith("https://")) {
                    videoView.setVideoURI(Uri.parse(pathOrUrl));
                } else {
                    videoView.setVideoPath(pathOrUrl);
                }

                videoView.setOnPreparedListener(mp -> {
                    mp.setLooping(false);
                    videoView.start();
                    controller.show(3000);
                });
                videoView.setOnErrorListener((mp, what, extra) -> {
                    onStatusMessage("Não foi possível reproduzir este arquivo no player nativo.", true);
                    dialog.dismiss();
                    return true;
                });

                videoContainer.addView(videoView);
                root.addView(videoContainer);

                dialog.setContentView(root);
                dialog.show();
            } catch (RuntimeException ex) {
                onStatusMessage("Erro ao abrir player de vídeo: " + ex.getMessage(), true);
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
                intent.setType("video/*");
                intent.putExtra(Intent.EXTRA_LOCAL_ONLY, true);
                startActivityForResult(intent, PICK_VIDEO_REQ);
            } catch (RuntimeException ex) {
                onStatusMessage("Não foi possível abrir o seletor de vídeos.", true);
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != PICK_VIDEO_REQ) return;
        if (resultCode != Activity.RESULT_OK || data == null || data.getData() == null) return;

        final Uri uri = data.getData();
        final String purpose = pendingPurpose;
        new Thread(() -> copyAndProbeVideo(uri, purpose), "MemeVault-Pick").start();
    }

    private void copyAndProbeVideo(Uri uri, String purpose) {
        try {
            String displayName = queryDisplayName(uri);
            File cacheDir = new File(getCacheDir(), "picked");
            cacheDir.mkdirs();
            File dest = new File(cacheDir, "pick_" + System.currentTimeMillis() + ".mp4");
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
        }, "MemeVault-Trim").start();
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
        }, "MemeVault-Split60").start();
    }

    /**
     * Delegates platform download (YouTube/X/Reddit/Instagram/TikTok) to the PC MemeVault Web server on LAN
     * and downloads the resulting MP4/MP3 file directly into the phone's local Vault folder.
     */
    public void remoteDownload(String serverUrl, String requestJson, String outputDir) {
        new Thread(() -> {
            try {
                String base = serverUrl.trim();
                while (base.endsWith("/")) base = base.substring(0, base.length() - 1);
                URL url = new URL(base + "/api/v1/downloads");
                HttpURLConnection conn = (HttpURLConnection) url.openConnection();
                conn.setRequestMethod("POST");
                conn.setConnectTimeout(15000);
                conn.setReadTimeout(240000);
                conn.setDoOutput(true);
                conn.setRequestProperty("Content-Type", "application/json; charset=utf-8");

                try (OutputStream os = conn.getOutputStream()) {
                    os.write(requestJson.getBytes(StandardCharsets.UTF_8));
                }

                int status = conn.getResponseCode();
                InputStream respStream = status >= 400 ? conn.getErrorStream() : conn.getInputStream();
                String body = readAllUtf8(respStream);
                if (status >= 400) {
                    String err = body;
                    try {
                        err = new JSONObject(body).optString("error", body);
                    } catch (Exception ignored) {
                    }
                    onStatusMessage("Servidor PC: " + err, true);
                    return;
                }

                JSONObject resp = new JSONObject(body);
                JSONObject asset = resp.getJSONObject("asset");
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
                onMediaJobFinished("download", asset.toString());
            } catch (Exception ex) {
                onStatusMessage("Falha ao conectar no servidor PC LAN: " + ex.getMessage(), true);
            }
        }, "MemeVault-Download").start();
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
