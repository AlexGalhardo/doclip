package com.alexgalhardo.doclip;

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
import android.media.MediaPlayer;
import android.net.Uri;
import android.os.Build;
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

public final class DoClipActivity extends NativeActivity {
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
    private native void onDownloadProgress(int stage, int percent, String label);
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
     * Opens a fullscreen native Android VideoView + MediaController dialog with YouTube-style
     * playback speed buttons (0.5x, 1x, 1.25x, 1.5x, 2x).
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
                header.setBackgroundColor(Color.BLACK);
                header.setGravity(Gravity.CENTER_VERTICAL);

                TextView titleView = new TextView(this);
                titleView.setText(title == null || title.isEmpty() ? "Preview DoClip" : title);
                titleView.setTextColor(Color.WHITE);
                titleView.setTextSize(16f);
                titleView.setLayoutParams(new LinearLayout.LayoutParams(
                        0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

                Button closeBtn = new Button(this);
                closeBtn.setText("Fechar");
                closeBtn.setTextColor(Color.BLACK);
                closeBtn.setBackgroundColor(Color.WHITE);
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

                final MediaPlayer[] activePlayer = new MediaPlayer[1];
                final float[] currentSpeed = new float[]{1.0f};

                // YouTube-style Playback Speed Bar overlaid on top of video player (pure Black & White)
                LinearLayout speedBar = new LinearLayout(this);
                speedBar.setOrientation(LinearLayout.HORIZONTAL);
                speedBar.setPadding(16, 10, 16, 10);
                speedBar.setBackgroundColor(Color.parseColor("#CC000000"));
                speedBar.setGravity(Gravity.CENTER);
                FrameLayout.LayoutParams speedParams = new FrameLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT,
                        Gravity.TOP);
                speedBar.setLayoutParams(speedParams);

                final float[] speeds = new float[]{0.5f, 1.0f, 1.25f, 1.5f, 2.0f};
                final String[] speedLabels = new String[]{"0.5x", "1x", "1.25x", "1.5x", "2x"};
                final Button[] speedButtons = new Button[speeds.length];

                for (int i = 0; i < speeds.length; i++) {
                    final int idx = i;
                    final float spd = speeds[i];
                    Button btn = new Button(this);
                    btn.setText(speedLabels[i]);
                    btn.setTextSize(12f);
                    btn.setTextColor(spd == 1.0f ? Color.BLACK : Color.WHITE);
                    btn.setBackgroundColor(spd == 1.0f
                            ? Color.WHITE
                            : Color.parseColor("#1A1A1A"));
                    LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                            0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
                    lp.setMargins(6, 0, 6, 0);
                    btn.setLayoutParams(lp);
                    btn.setOnClickListener(v -> {
                        currentSpeed[0] = spd;
                        for (int j = 0; j < speedButtons.length; j++) {
                            speedButtons[j].setBackgroundColor(j == idx
                                    ? Color.WHITE
                                    : Color.parseColor("#1A1A1A"));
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
                    controller.show(3000);
                });
                videoView.setOnErrorListener((mp, what, extra) -> {
                    onStatusMessage("Não foi possível reproduzir este arquivo no player nativo.", true);
                    dialog.dismiss();
                    return true;
                });

                videoContainer.addView(videoView);
                videoContainer.addView(speedBar);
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
        new Thread(() -> copyAndProbeVideo(uri, purpose), "DoClip-Pick").start();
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
