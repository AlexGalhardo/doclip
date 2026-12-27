package com.alexgalhardo.doclip;

import android.content.Context;
import android.content.pm.PackageManager;
import android.media.MediaMetadataRetriever;
import android.system.Os;

import org.json.JSONObject;

import java.io.BufferedInputStream;
import java.io.BufferedReader;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/**
 * Standalone on-device yt-dlp + CPython ARM64 + QuickJS + FFmpeg runtime for DoClip Android.
 *
 * Complies with Android 10-15 (API 29-35) SELinux W^X policy by executing immutable ARM64 ELF
 * binaries packaged as lib*.so in nativeLibraryDir (with android:extractNativeLibs="true"), while
 * extracting Python/FFmpeg stdlib archives and the pure-Python yt-dlp zipapp into noBackupFilesDir.
 */
final class LocalYtDlpEngine {
    interface ProgressSink {
        void onProgress(int stage, int percent, String label);
        void onStatus(String message, boolean isError);
        void onDownloadComplete(String assetJson);
    }

    private static final String BASE_DIR_NAME = "doclip-ytdlp";
    private static final String YTDLP_LATEST_URL =
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp";
    static final double MAX_DURATION_SECS = 7200.0;
    private static final int HTTP_403_MAX_ATTEMPTS = 5;
    private static final long HTTP_403_BACKOFF_MS = 1_000L;
    private static final int STDERR_TAIL_CHARS = 16_384;
    /** Android file names hold 255 bytes; this leaves room for suffixes like `.f137.mp4.part`. */
    private static final int MAX_STEM_BYTES = 220;
    private static final Pattern PCT_PATTERN = Pattern.compile("DOCLIP_PCT:\\s*([0-9]+(?:\\.[0-9]+)?)%");
    private static final Pattern GENERIC_PCT_PATTERN = Pattern.compile("\\[download\\]\\s+([0-9]+(?:\\.[0-9]+)?)%");
    private static final Object INIT_LOCK = new Object();

    private LocalYtDlpEngine() {}

    static boolean isBundled(Context context) {
        File binDir = new File(context.getApplicationInfo().nativeLibraryDir);
        File pythonBin = new File(binDir, "libpython.so");
        File pythonZip = new File(binDir, "libpython.zip.so");
        return pythonBin.isFile() && pythonZip.isFile();
    }

    private static File baseDir(Context context) {
        return new File(context.getNoBackupFilesDir(), BASE_DIR_NAME);
    }

    private static File pythonDir(Context context) {
        return new File(new File(baseDir(context), "packages"), "python");
    }

    private static File ffmpegDir(Context context) {
        return new File(new File(baseDir(context), "packages"), "ffmpeg");
    }

    private static File ytdlpFile(Context context) {
        return new File(new File(baseDir(context), "yt-dlp"), "yt-dlp");
    }

    static void ensureInitialized(Context context, ProgressSink sink) throws IOException {
        synchronized (INIT_LOCK) {
            File binDir = new File(context.getApplicationInfo().nativeLibraryDir);
            File pythonBin = new File(binDir, "libpython.so");
            File pythonZip = new File(binDir, "libpython.zip.so");
            if (!pythonBin.isFile() || !pythonZip.isFile()) {
                throw new IOException(
                        "Embedded yt-dlp runtime not bundled in this APK. Build via mobile/build-apk.bat.");
            }

            File pyDir = pythonDir(context);
            File pyStamp = new File(pyDir, ".doclip_stamp");
            String expectedPyStamp = pythonZip.length() + ":" + pythonZip.lastModified();
            if (!expectedPyStamp.equals(readSmallFile(pyStamp))) {
                if (sink != null) {
                    sink.onProgress(1, 5, "Initializing built-in Python 3.12 runtime (first run)...");
                }
                deleteRecursively(pyDir);
                pyDir.mkdirs();
                unzipWithSymlinks(pythonZip, pyDir);
                writeSmallFile(pyStamp, expectedPyStamp);
            }

            File ffZip = new File(binDir, "libffmpeg.zip.so");
            if (ffZip.isFile()) {
                File ffDir = ffmpegDir(context);
                File ffStamp = new File(ffDir, ".doclip_stamp");
                String expectedFfStamp = ffZip.length() + ":" + ffZip.lastModified();
                if (!expectedFfStamp.equals(readSmallFile(ffStamp))) {
                    if (sink != null) {
                        sink.onProgress(1, 10, "Initializing built-in FFmpeg runtime (first run)...");
                    }
                    deleteRecursively(ffDir);
                    ffDir.mkdirs();
                    unzipWithSymlinks(ffZip, ffDir);
                    writeSmallFile(ffStamp, expectedFfStamp);
                }
            }

            File ytdlp = ytdlpFile(context);
            String installed = readSmallFile(ytdlpStampFile(context));
            String expected = bundledYtDlpStamp(context);
            boolean current = expected.equals(installed)
                    || updatedYtDlpStamp(context).equals(installed);
            if (!ytdlp.isFile() || !current) {
                if (sink != null) {
                    sink.onProgress(1, 15, "Extracting built-in yt-dlp engine...");
                }
                ytdlp.getParentFile().mkdirs();
                File tmp = new File(ytdlp.getParentFile(), "yt-dlp.bundled.tmp");
                extractBundledYtDlp(context, tmp);
                installYtDlp(context, tmp, expected);
            }
        }
    }

    private static File ytdlpStampFile(Context context) {
        return new File(ytdlpFile(context).getParentFile(), ".doclip_stamp");
    }

    private static String bundledYtDlpStamp(Context context) throws IOException {
        long length;
        try (InputStream in = context.getAssets().open("ytdlp")) {
            // For an asset stream this is the whole uncompressed size.
            length = in.available();
        } catch (IOException missing) {
            length = 0;
        }
        return appVersionCode(context) + ":" + length;
    }

    /** Marks a copy installed by {@link #updateYtDlp}, kept until the app itself is updated. */
    private static String updatedYtDlpStamp(Context context) throws IOException {
        return appVersionCode(context) + ":updated";
    }

    // getLongVersionCode() needs API 28 and the app supports 26.
    @SuppressWarnings("deprecation")
    private static int appVersionCode(Context context) throws IOException {
        try {
            return context.getPackageManager()
                    .getPackageInfo(context.getPackageName(), 0).versionCode;
        } catch (PackageManager.NameNotFoundException ex) {
            throw new IOException("Could not read the app version.", ex);
        }
    }

    /** Swaps in a complete file, so an interrupted copy never becomes the engine. */
    private static void installYtDlp(Context context, File complete, String stamp) throws IOException {
        synchronized (INIT_LOCK) {
            if (!complete.renameTo(ytdlpFile(context))) {
                throw new IOException("Failed to replace yt-dlp zipapp.");
            }
            writeSmallFile(ytdlpStampFile(context), stamp);
        }
    }

    private static void extractBundledYtDlp(Context context, File dest) throws IOException {
        try (InputStream in = context.getAssets().open("ytdlp");
             OutputStream out = new FileOutputStream(dest)) {
            byte[] buf = new byte[32768];
            for (int r; (r = in.read(buf)) != -1; ) {
                out.write(buf, 0, r);
            }
        } catch (IOException assetErr) {
            // Fallback: download official zipapp directly if asset was omitted in a dev APK
            downloadFileOverHttps(YTDLP_LATEST_URL, dest);
        }
    }

    private static Map<String, String> buildRuntimeEnv(Context context) {
        File binDir = new File(context.getApplicationInfo().nativeLibraryDir);
        File pyUsr = new File(pythonDir(context), "usr");
        File pyLib = new File(pyUsr, "lib");
        File ffLib = new File(new File(ffmpegDir(context), "usr"), "lib");

        StringBuilder ld = new StringBuilder();
        ld.append(pyLib.getAbsolutePath());
        if (ffLib.isDirectory()) {
            ld.append(":").append(ffLib.getAbsolutePath());
        }
        String existingLd = System.getenv("LD_LIBRARY_PATH");
        if (existingLd != null && !existingLd.isEmpty()) {
            ld.append(":").append(existingLd);
        }

        String sysPath = System.getenv("PATH");
        String pathVal = (sysPath == null || sysPath.isEmpty())
                ? binDir.getAbsolutePath()
                : sysPath + ":" + binDir.getAbsolutePath();

        Map<String, String> env = new HashMap<>();
        env.put("LD_LIBRARY_PATH", ld.toString());
        env.put("PYTHONHOME", pyUsr.getAbsolutePath());
        env.put("HOME", pyUsr.getAbsolutePath());
        env.put("SSL_CERT_FILE", new File(pyUsr, "etc/tls/cert.pem").getAbsolutePath());
        env.put("TMPDIR", context.getCacheDir().getAbsolutePath());
        env.put("XDG_CACHE_HOME", new File(context.getCacheDir(), "yt-dlp").getAbsolutePath());
        env.put("PATH", pathVal);
        return env;
    }

    static void downloadLocal(
            Context context,
            String requestJson,
            String outputDirPath,
            ProgressSink sink
    ) {
        try {
            ensureInitialized(context, sink);

            JSONObject req = new JSONObject(requestJson);
            String platform = req.optString("platform", "youtube");
            String url = req.optString("url", "").trim();
            String rawName = req.optString("custom_name", "clip").trim();
            String format = req.optString("format", "mp4").trim().toLowerCase();
            if (!"mp3".equals(format)) format = "mp4";

            String stem = sanitizeStem(rawName);
            File outDir = new File(outputDirPath);
            outDir.mkdirs();

            File binDir = new File(context.getApplicationInfo().nativeLibraryDir);
            File pythonBin = new File(binDir, "libpython.so");
            File ffmpegBin = new File(binDir, "libffmpeg.so");
            File qjsBin = new File(binDir, "libqjs.so");
            File ytdlp = ytdlpFile(context);
            Map<String, String> env = buildRuntimeEnv(context);

            // Stage 1: Probe URL metadata and enforce 2-hour ceiling
            sink.onProgress(1, 20, "Stage 1/2: Inspecting URL metadata on device...");
            List<String> probeCmd = new ArrayList<>();
            probeCmd.add(pythonBin.getAbsolutePath());
            probeCmd.add(ytdlp.getAbsolutePath());
            probeCmd.add("--no-cache-dir");
            probeCmd.add("--no-playlist");
            probeCmd.add("--no-warnings");
            probeCmd.add("--dump-json");
            if (qjsBin.isFile()) {
                probeCmd.add("--js-runtimes");
                probeCmd.add("quickjs:" + qjsBin.getAbsolutePath());
            }
            probeCmd.add(url);

            CommandResult probeRes = runRetryingHttp403(probeCmd, env, outDir, stem, null);
            if (probeRes.exitCode != 0) {
                throw new IOException(compactError(probeRes.stderr, probeRes.stdout, "yt-dlp probe failed."));
            }

            String probeLine = firstJsonLine(probeRes.stdout);
            if (probeLine == null) {
                throw new IOException("Could not parse video metadata from yt-dlp.");
            }
            JSONObject meta = new JSONObject(probeLine);
            String remoteTitle = meta.optString("title", stem);
            double durationSecs = meta.optDouble("duration", 0.0);
            int width = meta.optInt("width", 0);
            int height = meta.optInt("height", 0);

            if (durationSecs > MAX_DURATION_SECS) {
                throw new IOException("Video exceeds the maximum 2-hour (02:00:00) DoClip ceiling.");
            }

            // Stage 2: Download & mux directly on device with live 0..100% progress
            sink.onProgress(2, 0, "Stage 2/2: Downloading (" + remoteTitle + ") 0%...");
            // yt-dlp reads the path as a template, where a literal percent sign is doubled.
            String outTemplate = new File(outDir, stem).getAbsolutePath().replace("%", "%%")
                    + ".%(ext)s";

            List<String> dlCmd = new ArrayList<>();
            dlCmd.add(pythonBin.getAbsolutePath());
            dlCmd.add(ytdlp.getAbsolutePath());
            dlCmd.add("--no-cache-dir");
            dlCmd.add("--no-playlist");
            dlCmd.add("--newline");
            dlCmd.add("--progress");
            dlCmd.add("--progress-template");
            dlCmd.add("download:DOCLIP_PCT:%(progress._percent_str)s");
            if (qjsBin.isFile()) {
                dlCmd.add("--js-runtimes");
                dlCmd.add("quickjs:" + qjsBin.getAbsolutePath());
            }
            if (ffmpegBin.isFile()) {
                dlCmd.add("--ffmpeg-location");
                dlCmd.add(ffmpegBin.getAbsolutePath());
            }

            if ("mp3".equals(format)) {
                dlCmd.add("-x");
                dlCmd.add("--audio-format");
                dlCmd.add("mp3");
                dlCmd.add("--audio-quality");
                // Already compressed, as `MP3_VBR_QUALITY` in shared/media.rs.
                dlCmd.add("5");
            } else {
                dlCmd.add("-f");
                if (ffmpegBin.isFile()) {
                    dlCmd.add("bestvideo[height<=1080][ext=mp4]+bestaudio[ext=m4a]/best[height<=1080][ext=mp4]/best[ext=mp4]/best");
                    dlCmd.add("--merge-output-format");
                    dlCmd.add("mp4");
                } else {
                    dlCmd.add("best[height<=1080][ext=mp4]/best[ext=mp4]/best");
                }
            }

            dlCmd.add("-o");
            dlCmd.add(outTemplate);
            dlCmd.add(url);

            CommandResult dlRes = runRetryingHttp403(dlCmd, env, outDir, stem, line -> {
                Matcher m = PCT_PATTERN.matcher(line);
                if (!m.find()) {
                    m = GENERIC_PCT_PATTERN.matcher(line);
                    if (!m.find()) return;
                }
                try {
                    int pct = Math.max(0, Math.min(99, (int) Math.round(Double.parseDouble(m.group(1)))));
                    sink.onProgress(2, pct, "Stage 2/2: Downloading on device... " + pct + "%");
                } catch (NumberFormatException ignored) {
                }
            });

            if (dlRes.exitCode != 0) {
                throw new IOException(compactError(dlRes.stderr, dlRes.stdout, "yt-dlp download failed."));
            }

            File finalFile = locateDownloadedFile(outDir, stem, format);
            if (finalFile == null || !finalFile.isFile()) {
                throw new IOException("Downloaded file not found in " + outDir.getAbsolutePath());
            }

            // Fill missing duration/dimensions from Android's native MediaMetadataRetriever
            if (durationSecs <= 0.0 || ("mp4".equals(format) && (width == 0 || height == 0))) {
                MediaMetadataRetriever mmr = new MediaMetadataRetriever();
                try {
                    mmr.setDataSource(finalFile.getAbsolutePath());
                    String durMs = mmr.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION);
                    String wStr = mmr.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH);
                    String hStr = mmr.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT);
                    if (durationSecs <= 0.0 && durMs != null) {
                        durationSecs = Double.parseDouble(durMs) / 1000.0;
                    }
                    if (width == 0 && wStr != null) width = Integer.parseInt(wStr);
                    if (height == 0 && hStr != null) height = Integer.parseInt(hStr);
                } catch (Exception ignored) {
                } finally {
                    try {
                        mmr.release();
                    } catch (Exception ignored) {
                    }
                }
            }

            if (durationSecs > MAX_DURATION_SECS) {
                finalFile.delete();
                throw new IOException("Downloaded file exceeds the 2-hour (02:00:00) DoClip limit.");
            }

            JSONObject payload = new JSONObject();
            payload.put("title", stem);
            payload.put("file_name", finalFile.getName());
            payload.put("local_file_path", finalFile.getAbsolutePath());
            payload.put("format", format);
            payload.put("platform", platform);
            payload.put("source_url", url);
            payload.put("duration_secs", durationSecs);
            payload.put("width", width);
            payload.put("height", height);
            payload.put("local_size_bytes", finalFile.length());

            sink.onProgress(0, 100, "");
            sink.onDownloadComplete(payload.toString());
        } catch (Exception | OutOfMemoryError | LinkageError ex) {
            sink.onProgress(0, 0, "");
            sink.onStatus("On-device yt-dlp error: " + ex.getMessage(), true);
        }
    }

    static void updateYtDlp(Context context, ProgressSink sink) {
        try {
            ensureInitialized(context, null);
            File tmp = new File(ytdlpFile(context).getParentFile(), "yt-dlp.tmp");
            downloadFileOverHttps(YTDLP_LATEST_URL, tmp);
            if (tmp.length() < 500_000L) {
                tmp.delete();
                throw new IOException("Downloaded yt-dlp file is unexpectedly small.");
            }
            // Run before it replaces the working copy, which a broken download must not take away.
            File binDir = new File(context.getApplicationInfo().nativeLibraryDir);
            File pythonBin = new File(binDir, "libpython.so");
            List<String> verCmd = new ArrayList<>();
            verCmd.add(pythonBin.getAbsolutePath());
            verCmd.add(tmp.getAbsolutePath());
            verCmd.add("--version");
            CommandResult ver = runCommand(verCmd, buildRuntimeEnv(context), null);
            String version = ver.stdout.trim();
            if (ver.exitCode != 0 || version.isEmpty()) {
                tmp.delete();
                throw new IOException("the new version does not run on this device, so the previous one was kept. "
                        + compactError(ver.stderr, ver.stdout, ""));
            }
            installYtDlp(context, tmp, updatedYtDlpStamp(context));
            sink.onStatus("Built-in yt-dlp updated to " + version + "!", false);
        } catch (Exception | OutOfMemoryError | LinkageError ex) {
            sink.onStatus("Failed to update built-in yt-dlp: " + ex.getMessage(), true);
        }
    }

    private interface LineConsumer {
        void accept(String line);
    }

    private static final class CommandResult {
        final int exitCode;
        final String stdout;
        final String stderr;

        CommandResult(int exitCode, String stdout, String stderr) {
            this.exitCode = exitCode;
            this.stdout = stdout;
            this.stderr = stderr;
        }
    }

    /** Same retry decision as `retry_on_http_403` in shared/media.rs. */
    static boolean isHttp403(int exitCode, String stderr) {
        if (exitCode == 0 || stderr == null) return false;
        String lower = stderr.toLowerCase(Locale.ROOT);
        return lower.contains("http error 403") || lower.contains("403: forbidden");
    }

    private static CommandResult runRetryingHttp403(
            List<String> cmd,
            Map<String, String> env,
            File outDir,
            String stem,
            LineConsumer onLine
    ) throws IOException, InterruptedException {
        Set<File> preexisting = filesWithStem(outDir, stem);
        for (int attempt = 1; ; attempt++) {
            CommandResult result = runCommand(cmd, env, onLine);
            if (result.exitCode != 0) {
                // A stale `.part` would be resumed against the new (re-signed) media URL.
                for (File leftover : filesWithStem(outDir, stem)) {
                    if (!preexisting.contains(leftover)) leftover.delete();
                }
            }
            if (!isHttp403(result.exitCode, result.stderr)) return result;
            if (attempt >= HTTP_403_MAX_ATTEMPTS) {
                throw new IOException("The site refused access (HTTP 403 Forbidden) "
                        + HTTP_403_MAX_ATTEMPTS
                        + " times in a row. Wait a few minutes or update yt-dlp in Settings.");
            }
            Thread.sleep(HTTP_403_BACKOFF_MS * attempt);
        }
    }

    private static Set<File> filesWithStem(File dir, String stem) {
        Set<File> found = new HashSet<>();
        File[] files = dir.listFiles();
        if (files == null) return found;
        for (File f : files) {
            if (f.getName().startsWith(stem + ".")) found.add(f);
        }
        return found;
    }

    private static CommandResult runCommand(
            List<String> cmd,
            Map<String, String> env,
            LineConsumer onLine
    ) throws IOException, InterruptedException {
        ProcessBuilder pb = new ProcessBuilder(cmd);
        pb.environment().putAll(env);
        Process proc = pb.start();

        StringBuilder outBuf = new StringBuilder();
        StringBuilder errBuf = new StringBuilder();

        Thread errThread = new Thread(() -> {
            try (BufferedReader br = new BufferedReader(
                    new InputStreamReader(proc.getErrorStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = br.readLine()) != null) {
                    // Keep the tail: yt-dlp prints the failing `ERROR:` line last.
                    errBuf.append(line).append('\n');
                    if (errBuf.length() > STDERR_TAIL_CHARS) {
                        errBuf.delete(0, errBuf.length() - STDERR_TAIL_CHARS);
                    }
                    if (onLine != null) onLine.accept(line);
                }
            } catch (IOException ignored) {
            }
        }, "DoClip-YtDlp-Err");
        errThread.start();

        try (BufferedReader br = new BufferedReader(
                new InputStreamReader(proc.getInputStream(), StandardCharsets.UTF_8))) {
            String line;
            while ((line = br.readLine()) != null) {
                outBuf.append(line).append('\n');
                if (onLine != null) onLine.accept(line);
            }
        }

        errThread.join(10_000);
        int code = proc.waitFor();
        return new CommandResult(code, outBuf.toString(), errBuf.toString());
    }

    private static File locateDownloadedFile(File outDir, String stem, String format) {
        File exact = new File(outDir, stem + "." + format);
        if (exact.isFile()) return exact;
        File[] files = outDir.listFiles();
        if (files == null) return null;
        File best = null;
        for (File f : files) {
            if (f.isFile() && f.getName().startsWith(stem + ".")) {
                if (best == null || f.lastModified() > best.lastModified()) {
                    best = f;
                }
            }
        }
        return best;
    }

    /** Same rules as `validate_asset_name` in shared/domain.rs, so a validated name is kept. */
    static String sanitizeStem(String raw) {
        String s = raw.replaceAll("(?i)\\.(mp4|mp3)$", "")
                .replaceAll("[<>:\"/\\\\|?*\\p{Cntrl}\\s]+", "_")
                .replaceAll("^[._ ]+", "");
        s = truncateUtf8(s, MAX_STEM_BYTES).replaceAll("[._ ]+$", "");
        return s.isEmpty() ? "clip_video" : s;
    }

    private static String truncateUtf8(String s, int maxBytes) {
        int bytes = 0;
        for (int i = 0; i < s.length(); ) {
            int codePoint = s.codePointAt(i);
            bytes += codePoint < 0x80 ? 1 : codePoint < 0x800 ? 2 : codePoint < 0x10000 ? 3 : 4;
            if (bytes > maxBytes) return s.substring(0, i);
            i += Character.charCount(codePoint);
        }
        return s;
    }

    private static String firstJsonLine(String stdout) {
        for (String line : stdout.split("\\r?\\n")) {
            String t = line.trim();
            if (t.startsWith("{") && t.endsWith("}")) {
                return t;
            }
        }
        return null;
    }

    private static String compactError(String stderr, String stdout, String fallback) {
        String src = (stderr != null && !stderr.trim().isEmpty()) ? stderr : stdout;
        if (src == null || src.trim().isEmpty()) return fallback;
        String[] lines = src.trim().split("\\r?\\n");
        for (int i = lines.length - 1; i >= 0; i--) {
            String l = lines[i].trim();
            if (!l.isEmpty()) {
                return l.length() > 260 ? l.substring(0, 260) : l;
            }
        }
        return fallback;
    }

    private static void downloadFileOverHttps(String urlStr, File dest) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setInstanceFollowRedirects(true);
        conn.setConnectTimeout(20_000);
        conn.setReadTimeout(90_000);
        conn.setRequestProperty("User-Agent", "DoClip-Android");
        int code = conn.getResponseCode();
        if (code >= 400) {
            throw new IOException("HTTP " + code + " downloading " + urlStr);
        }
        try (InputStream in = new BufferedInputStream(conn.getInputStream());
             OutputStream out = new FileOutputStream(dest)) {
            byte[] buf = new byte[32768];
            for (int r; (r = in.read(buf)) != -1; ) {
                out.write(buf, 0, r);
            }
        }
    }

    /**
     * Unzips a ZIP archive while preserving UNIX symlinks (mode 0120000 in ZIP Central Directory
     * external file attributes) via android.system.Os.symlink. Required for Android shared library
     * version symlinks inside libpython.zip.so and libffmpeg.zip.so.
     */
    private static void unzipWithSymlinks(File zipFile, File targetDir) throws IOException {
        Map<String, Integer> unixModes = ZipModes.read(zipFile);
        String canonicalBase = targetDir.getCanonicalPath() + File.separator;

        try (ZipFile zf = new ZipFile(zipFile)) {
            java.util.Enumeration<? extends ZipEntry> entries = zf.entries();
            List<String[]> deferredSymlinks = new ArrayList<>();

            while (entries.hasMoreElements()) {
                ZipEntry entry = entries.nextElement();
                String name = entry.getName();
                File out = new File(targetDir, name);
                if (!out.getCanonicalPath().startsWith(canonicalBase)
                        && !out.getCanonicalPath().equals(targetDir.getCanonicalPath())) {
                    throw new IOException("Blocked unsafe ZIP path: " + name);
                }

                Integer modeObj = unixModes.get(name);
                int fileType = modeObj != null ? (modeObj & 0xF000) : 0;

                if (entry.isDirectory()) {
                    out.mkdirs();
                } else if (fileType == 0xA000) {
                    // UNIX symlink: entry payload is the UTF-8 symlink target path
                    String target = readEntryString(zf, entry).trim();
                    deferredSymlinks.add(new String[]{out.getAbsolutePath(), target});
                } else {
                    File parent = out.getParentFile();
                    if (parent != null) parent.mkdirs();
                    try (InputStream in = zf.getInputStream(entry);
                         OutputStream os = new FileOutputStream(out)) {
                        byte[] buf = new byte[32768];
                        for (int r; (r = in.read(buf)) != -1; ) {
                            os.write(buf, 0, r);
                        }
                    }
                    if (modeObj != null && (modeObj & 0111) != 0) {
                        out.setExecutable(true, false);
                    }
                }
            }

            for (String[] link : deferredSymlinks) {
                File linkFile = new File(link[0]);
                File parent = linkFile.getParentFile();
                if (parent != null) parent.mkdirs();
                if (linkFile.exists()) linkFile.delete();
                try {
                    Os.symlink(link[1], linkFile.getAbsolutePath());
                } catch (Exception err) {
                    throw new IOException("Failed to create symlink " + link[0] + " -> " + link[1] + ": " + err.getMessage(), err);
                }
            }
        }
    }

    private static String readEntryString(ZipFile zf, ZipEntry entry) throws IOException {
        try (InputStream in = zf.getInputStream(entry)) {
            ByteArrayOutputStream baos = new ByteArrayOutputStream();
            byte[] buf = new byte[1024];
            for (int r; (r = in.read(buf)) != -1; ) {
                baos.write(buf, 0, r);
            }
            return baos.toString(StandardCharsets.UTF_8.name());
        }
    }

    private static String readSmallFile(File f) {
        if (!f.isFile()) return "";
        try (InputStream in = new BufferedInputStream(new java.io.FileInputStream(f))) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buf = new byte[256];
            for (int r; (r = in.read(buf)) != -1; ) {
                out.write(buf, 0, r);
            }
            return out.toString(StandardCharsets.UTF_8.name()).trim();
        } catch (IOException ex) {
            return "";
        }
    }

    private static void writeSmallFile(File f, String text) throws IOException {
        try (OutputStream out = new FileOutputStream(f)) {
            out.write(text.getBytes(StandardCharsets.UTF_8));
        }
    }

    private static void deleteRecursively(File f) {
        if (f == null || !f.exists()) return;
        if (f.isDirectory()) {
            File[] kids = f.listFiles();
            if (kids != null) {
                for (File k : kids) {
                    deleteRecursively(k);
                }
            }
        }
        f.delete();
    }
}
