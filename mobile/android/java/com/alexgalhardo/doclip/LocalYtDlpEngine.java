package com.alexgalhardo.doclip;

import android.content.Context;
import android.content.pm.PackageManager;
import android.media.MediaMetadataRetriever;
import android.system.Os;

import org.json.JSONArray;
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
import java.net.URI;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicReference;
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
    static final double MAX_DURATION_SECS = 10800.0;
    private static final int HTTP_403_MAX_ATTEMPTS = 5;
    private static final long HTTP_403_BACKOFF_MS = 1_000L;
    private static final int STDERR_TAIL_CHARS = 16_384;
    /** Android file names hold 255 bytes; this leaves room for suffixes like `.f137.mp4.part`. */
    private static final int MAX_STEM_BYTES = 220;
    private static final Pattern PCT_PATTERN = Pattern.compile("DOCLIP_PCT:\\s*([0-9]+(?:\\.[0-9]+)?)%");
    private static final Pattern GENERIC_PCT_PATTERN = Pattern.compile("\\[download\\]\\s+([0-9]+(?:\\.[0-9]+)?)%");
    private static final int REDDIT_MAX_PAGE_BYTES = 4 * 1024 * 1024;
    private static final int REDDIT_MAX_OEMBED_BYTES = 256 * 1024;
    private static final int REDDIT_MAX_REDIRECTS = 5;
    private static final int REDDIT_TIMEOUT_MS = 15_000;
    private static final String REDDIT_BROWSER_UA =
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    private static final Pattern V_REDD_IT_PATTERN =
            Pattern.compile("v\\.redd\\.it/([a-z0-9]{4,32})(?:[^A-Za-z0-9_-]|$)");
    private static final Pattern SHREDDIT_PLAYER_SRC_PATTERN =
            Pattern.compile("<shreddit-player\\b[^>]*\\bsrc=\"([^\"]+)\"");
    private static final Pattern POST_EVENT_URL_PATTERN =
            Pattern.compile("(?:&quot;|\")post(?:&quot;|\"):\\{[^}]*(?:&quot;|\")url(?:&quot;|\"):(?:&quot;|\")([^\"&<]+)(?:&quot;|\")");
    private static final Pattern CANONICAL_POST_PATTERN =
            Pattern.compile("https://www\\.reddit\\.com/r/[A-Za-z0-9_-]+/comments/[A-Za-z0-9]+(?:/[^\"'<>\\s?]*)?");
    private static final Object INIT_LOCK = new Object();
    private static final AtomicBoolean CANCELLED = new AtomicBoolean(false);
    private static final AtomicReference<Process> ACTIVE_PROCESS = new AtomicReference<>(null);
    private static final int[] STANDARD_VIDEO_HEIGHTS_DESC = {2160, 1440, 1080, 720, 480, 360};
    private static final Set<String> VIDEO_FORMATS = new HashSet<>(
            Arrays.asList("mp4", "mkv", "webm", "mov"));
    private static final Set<String> AUDIO_FORMATS = new HashSet<>(
            Arrays.asList("mp3", "m4a", "aac", "flac", "wav", "ogg", "opus"));
    private static final Set<String> SUBTITLE_FORMATS = new HashSet<>(
            Arrays.asList("srt", "vtt", "ass", "ssa"));
    private static final Set<String> PRIMARY_AUTO_SUB_LANGS = new HashSet<>(Arrays.asList(
            "en", "en-us", "en-gb", "en-orig", "pt", "pt-br", "pt-pt", "es", "es-419",
            "fr", "de", "it", "ja", "ko", "zh", "zh-hans", "zh-hant", "ru"));

    private static final class CancelledException extends Exception {
        private static final long serialVersionUID = 1L;
    }

    private LocalYtDlpEngine() {}

    static void cancelActiveDownload() {
        CANCELLED.set(true);
        Process proc = ACTIVE_PROCESS.get();
        if (proc != null) {
            proc.destroy();
            proc.destroyForcibly();
        }
    }

    static boolean isAudioFormat(String format) {
        return format != null && AUDIO_FORMATS.contains(format.toLowerCase(Locale.ROOT));
    }

    static boolean isVideoFormat(String format) {
        return format != null && VIDEO_FORMATS.contains(format.toLowerCase(Locale.ROOT));
    }

    static String normalizeFormat(String raw) {
        if (raw == null) return "mp4";
        String f = raw.trim().toLowerCase(Locale.ROOT);
        if (f.startsWith(".")) f = f.substring(1);
        if (VIDEO_FORMATS.contains(f) || AUDIO_FORMATS.contains(f)) {
            return f;
        }
        return "mp4";
    }

    static String normalizeSubtitleFormat(String raw) {
        if (raw == null) return "srt";
        String f = raw.trim().toLowerCase(Locale.ROOT);
        if (f.startsWith(".")) f = f.substring(1);
        return SUBTITLE_FORMATS.contains(f) ? f : "srt";
    }

    static String ytDlpAudioFormat(String format) {
        if ("ogg".equals(format)) return "vorbis";
        return format;
    }

    static boolean isValidSubLangCode(String lang) {
        if (lang == null || lang.isEmpty() || lang.length() > 24 || "live_chat".equals(lang)) {
            return false;
        }
        for (int i = 0; i < lang.length(); i++) {
            char c = lang.charAt(i);
            boolean ok = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')
                    || (c >= '0' && c <= '9') || c == '-' || c == '_';
            if (!ok) return false;
        }
        return true;
    }

    static boolean isDrmError(String stderr) {
        if (stderr == null || stderr.isEmpty()) return false;
        String lower = stderr.toLowerCase(Locale.ROOT);
        return lower.contains("drm protected")
                || lower.contains("this video is drm")
                || lower.contains("widevine")
                || lower.contains("fairplay")
                || lower.contains("playready");
    }

    private static int mapHeightToStandardTier(int height) {
        if (height >= 2000) return 2160;
        if (height >= 1300) return 1440;
        if (height >= 960) return 1080;
        if (height >= 640) return 720;
        if (height >= 420) return 480;
        if (height >= 300) return 360;
        return 0;
    }

    private static long estimateStreamBytes(JSONObject fmt, double durationSecs) {
        long size = fmt.optLong("filesize", 0L);
        if (size > 0L) return size;
        long approx = fmt.optLong("filesize_approx", 0L);
        if (approx > 0L) return approx;
        double tbr = fmt.optDouble("tbr", 0.0);
        if (durationSecs > 0.0 && tbr > 0.0) {
            return Math.round(tbr * 1000.0 / 8.0 * durationSecs);
        }
        return 0L;
    }

    private static JSONArray extractAvailableQualities(JSONObject meta, double durationSecs) {
        JSONArray formats = meta.optJSONArray("formats");
        long bestAudioBytes = 0L;
        if (formats != null) {
            for (int i = 0; i < formats.length(); i++) {
                JSONObject fmt = formats.optJSONObject(i);
                if (fmt == null) continue;
                String vcodec = fmt.optString("vcodec", "");
                String acodec = fmt.optString("acodec", "");
                if ("none".equals(vcodec) && !acodec.isEmpty() && !"none".equals(acodec)) {
                    long b = estimateStreamBytes(fmt, durationSecs);
                    if (b > bestAudioBytes) bestAudioBytes = b;
                }
            }
        }

        Map<Integer, Long> byTier = new TreeMap<>();
        if (formats != null) {
            for (int i = 0; i < formats.length(); i++) {
                JSONObject fmt = formats.optJSONObject(i);
                if (fmt == null) continue;
                int h = fmt.optInt("height", 0);
                if (h <= 0) continue;
                if ("none".equals(fmt.optString("vcodec", ""))) continue;
                int tier = mapHeightToStandardTier(h);
                if (tier == 0) continue;
                boolean videoOnly = "none".equals(fmt.optString("acodec", ""));
                long streamBytes = estimateStreamBytes(fmt, durationSecs);
                long est = streamBytes > 0L ? (videoOnly ? streamBytes + bestAudioBytes : streamBytes) : 0L;
                Long prev = byTier.get(tier);
                if (prev == null || est > prev) {
                    byTier.put(tier, est);
                }
            }
        }

        if (byTier.isEmpty()) {
            int fallbackTier = mapHeightToStandardTier(meta.optInt("height", 0));
            if (fallbackTier > 0) {
                byTier.put(fallbackTier, 0L);
            }
        }

        JSONArray result = new JSONArray();
        for (int tier : STANDARD_VIDEO_HEIGHTS_DESC) {
            if (!byTier.containsKey(tier)) continue;
            long est = byTier.get(tier);
            try {
                JSONObject opt = new JSONObject();
                opt.put("height", tier);
                opt.put("label", tier + "p");
                if (est > 0L) {
                    opt.put("estimated_bytes", est);
                }
                result.put(opt);
            } catch (Exception ignored) {
            }
        }
        return result;
    }

    private static String firstTrackLabel(JSONArray entries, String fallback) {
        if (entries != null) {
            for (int i = 0; i < entries.length(); i++) {
                JSONObject entry = entries.optJSONObject(i);
                if (entry == null) continue;
                String name = entry.optString("name", "").trim();
                if (!name.isEmpty()) return name;
            }
        }
        return fallback;
    }

    private static JSONArray extractSubtitleTracks(JSONObject meta) {
        JSONArray result = new JSONArray();
        Set<String> seenLower = new HashSet<>();

        JSONObject manual = meta.optJSONObject("subtitles");
        if (manual != null) {
            Iterator<String> keys = manual.keys();
            while (keys.hasNext()) {
                String lang = keys.next();
                if (!isValidSubLangCode(lang)) continue;
                String label = firstTrackLabel(manual.optJSONArray(lang), lang);
                seenLower.add(lang.toLowerCase(Locale.ROOT));
                try {
                    JSONObject track = new JSONObject();
                    track.put("lang", lang);
                    track.put("label", label);
                    track.put("auto_generated", false);
                    result.put(track);
                } catch (Exception ignored) {
                }
            }
        }

        JSONObject autoCaps = meta.optJSONObject("automatic_captions");
        if (autoCaps != null) {
            int autoCount = autoCaps.length();
            Iterator<String> keys = autoCaps.keys();
            while (keys.hasNext()) {
                String lang = keys.next();
                if (!isValidSubLangCode(lang)) continue;
                String lower = lang.toLowerCase(Locale.ROOT);
                if (seenLower.contains(lower)) continue;
                boolean keep = autoCount <= 20
                        || PRIMARY_AUTO_SUB_LANGS.contains(lower)
                        || lower.endsWith("-orig");
                if (!keep) continue;
                String baseLabel = firstTrackLabel(autoCaps.optJSONArray(lang), lang);
                seenLower.add(lower);
                try {
                    JSONObject track = new JSONObject();
                    track.put("lang", lang);
                    track.put("label", baseLabel + " (auto)");
                    track.put("auto_generated", true);
                    result.put(track);
                } catch (Exception ignored) {
                }
            }
        }

        return result;
    }

    static String probeUrl(Context context, String rawUrl, String cookiesFile) throws IOException {
        ensureInitialized(context, null);
        String url = rawUrl == null ? "" : rawUrl.trim();
        if (url.isEmpty()) {
            throw new IOException("Empty URL.");
        }

        File binDir = new File(context.getApplicationInfo().nativeLibraryDir);
        File pythonBin = new File(binDir, "libpython.so");
        File qjsBin = new File(binDir, "libqjs.so");
        File ytdlp = ytdlpFile(context);
        Map<String, String> env = buildRuntimeEnv(context);

        String effectiveUrl = url;
        String titleHint = null;
        if (isRedditUrl(url)) {
            ResolvedReddit resolved = resolveRedditUrl(url);
            effectiveUrl = resolved.targetUrl;
            titleHint = resolved.titleHint;
        }

        boolean hasCookies = cookiesFile != null && !cookiesFile.trim().isEmpty()
                && new File(cookiesFile.trim()).isFile();
        boolean tryYouTubeFallback = !hasCookies && YouTubeFallback.isYouTubeUrl(effectiveUrl);
        int maxProfiles = tryYouTubeFallback ? YouTubeFallback.profileCount() : 1;

        CommandResult res = null;
        for (int profileIdx = 0; profileIdx < maxProfiles; profileIdx++) {
            List<String> probeCmd = buildProbeCommand(
                    pythonBin,
                    ytdlp,
                    qjsBin,
                    hasCookies ? cookiesFile.trim() : null,
                    effectiveUrl,
                    YouTubeFallback.profileArgs(profileIdx)
            );
            try {
                res = runCommand(probeCmd, env, null, false);
            } catch (InterruptedException ex) {
                Thread.currentThread().interrupt();
                throw new IOException("Probe interrupted.", ex);
            } catch (CancelledException ex) {
                throw new IOException("download_cancelled");
            }
            if (res.exitCode == 0) {
                break;
            }
            if (isDrmError(res.stderr) || !YouTubeFallback.shouldTryFallback(res.stderr)) {
                break;
            }
        }
        if (res == null || res.exitCode != 0) {
            if (res != null && isDrmError(res.stderr)) {
                throw new IOException("@err.media.drm_protected");
            }
            throw new IOException(compactError(
                    res != null ? res.stderr : "",
                    res != null ? res.stdout : "",
                    "yt-dlp probe failed."));
        }

        String probeLine = firstJsonLine(res.stdout);
        if (probeLine == null) {
            throw new IOException("Could not parse video metadata from yt-dlp.");
        }

        try {
            JSONObject meta = new JSONObject(probeLine);
            if (meta.optBoolean("is_live", false)
                    || "is_live".equals(meta.optString("live_status", ""))
                    || "is_upcoming".equals(meta.optString("live_status", ""))) {
                throw new IOException("Live or scheduled streams cannot be downloaded.");
            }
            String remoteTitle = meta.optString("title", "");
            if (titleHint != null && !titleHint.isEmpty()
                    && (remoteTitle.isEmpty() || "HLSPlaylist".equalsIgnoreCase(remoteTitle))) {
                remoteTitle = titleHint;
            }
            double durationSecs = meta.optDouble("duration", 0.0);
            if (Double.isNaN(durationSecs) || durationSecs < 0.0) durationSecs = 0.0;
            if (durationSecs > MAX_DURATION_SECS) {
                throw new IOException("Video exceeds the maximum 3-hour (03:00:00) DoClip ceiling.");
            }
            int width = meta.optInt("width", 0);
            int height = meta.optInt("height", 0);

            JSONObject out = new JSONObject();
            out.put("url", url);
            out.put("title", remoteTitle);
            out.put("duration_secs", durationSecs);
            out.put("width", width);
            out.put("height", height);
            out.put("available_qualities", extractAvailableQualities(meta, durationSecs));
            out.put("subtitles", extractSubtitleTracks(meta));
            return out.toString();
        } catch (IOException ex) {
            throw ex;
        } catch (Exception ex) {
            throw new IOException("Failed to build probe payload: " + ex.getMessage(), ex);
        }
    }

    private static List<String> buildProbeCommand(
            File pythonBin,
            File ytdlp,
            File qjsBin,
            String cookiesFile,
            String effectiveUrl,
            List<String> extraArgs
    ) {
        List<String> probeCmd = new ArrayList<>();
        probeCmd.add(pythonBin.getAbsolutePath());
        probeCmd.add(ytdlp.getAbsolutePath());
        if (!qjsBin.isFile()) {
            probeCmd.add("--no-cache-dir");
        }
        probeCmd.add("--no-playlist");
        probeCmd.add("--no-warnings");
        probeCmd.add("--dump-json");
        if (cookiesFile != null && !cookiesFile.isEmpty()) {
            probeCmd.add("--cookies");
            probeCmd.add(cookiesFile);
        }
        if (qjsBin.isFile()) {
            probeCmd.add("--js-runtimes");
            probeCmd.add("quickjs:" + qjsBin.getAbsolutePath());
            probeCmd.add("--remote-components");
            probeCmd.add("ejs:github");
        }
        if (extraArgs != null && !extraArgs.isEmpty()) {
            probeCmd.addAll(extraArgs);
        }
        probeCmd.add("--");
        probeCmd.add(effectiveUrl);
        return probeCmd;
    }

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
        File outDir = null;
        String stem = null;
        Set<File> preexisting = new HashSet<>();
        try {
            CANCELLED.set(false);
            ensureInitialized(context, sink);

            JSONObject req = new JSONObject(requestJson);
            String platform = req.optString("platform", "youtube");
            String url = req.optString("url", "").trim();
            String rawName = req.optString("custom_name", "clip").trim();
            String format = normalizeFormat(req.optString("format", "mp4"));
            int maxHeight = Math.max(0, req.optInt("max_height", 0));
            String subtitleLang = req.optString("subtitle_lang", "").trim();
            String subtitleFormat = normalizeSubtitleFormat(req.optString("subtitle_format", "srt"));
            boolean subtitleAuto = req.optBoolean("subtitle_auto", false);
            boolean subtitlesOnly = req.optBoolean("subtitles_only", false);
            String cookiesFile = req.optString("cookies_file", "").trim();

            if (subtitlesOnly && !isValidSubLangCode(subtitleLang)) {
                throw new IOException("@err.media.no_subtitles");
            }

            stem = sanitizeStem(rawName);
            outDir = new File(outputDirPath);
            outDir.mkdirs();
            preexisting = filesWithStem(outDir, stem);

            if (CANCELLED.get()) {
                throw new CancelledException();
            }

            File binDir = new File(context.getApplicationInfo().nativeLibraryDir);
            File pythonBin = new File(binDir, "libpython.so");
            File ffmpegBin = new File(binDir, "libffmpeg.so");
            File qjsBin = new File(binDir, "libqjs.so");
            File ytdlp = ytdlpFile(context);
            Map<String, String> env = buildRuntimeEnv(context);

            // Resolve Reddit links via public embed.reddit.com + oEmbed (no cookies needed).
            // The user's original link stays in `url` so `source_url` preserves it.
            String effectiveUrl = url;
            String titleHint = null;
            if (isRedditUrl(url)) {
                sink.onProgress(1, 18, "Stage 1/2: Resolving Reddit post...");
                ResolvedReddit resolved = resolveRedditUrl(url);
                effectiveUrl = resolved.targetUrl;
                titleHint = resolved.titleHint;
            }

            if (CANCELLED.get()) {
                throw new CancelledException();
            }

            // Stage 1: Probe URL metadata and enforce 3-hour ceiling
            sink.onProgress(1, 20, "Stage 1/2: Inspecting URL metadata on device...");
            boolean hasCookies = !cookiesFile.isEmpty() && new File(cookiesFile).isFile();
            boolean tryYouTubeFallback = !hasCookies && YouTubeFallback.isYouTubeUrl(effectiveUrl);
            int maxProfiles = tryYouTubeFallback ? YouTubeFallback.profileCount() : 1;
            int winningProfileIdx = 0;

            CommandResult probeRes = null;
            for (int profileIdx = 0; profileIdx < maxProfiles; profileIdx++) {
                List<String> probeCmd = buildProbeCommand(
                        pythonBin,
                        ytdlp,
                        qjsBin,
                        hasCookies ? cookiesFile : null,
                        effectiveUrl,
                        YouTubeFallback.profileArgs(profileIdx)
                );
                probeRes = runRetryingHttp403(probeCmd, env, outDir, stem, null, true);
                if (probeRes.exitCode == 0) {
                    winningProfileIdx = profileIdx;
                    break;
                }
                if (isDrmError(probeRes.stderr)
                        || !YouTubeFallback.shouldTryFallback(probeRes.stderr)) {
                    break;
                }
            }
            if (probeRes == null || probeRes.exitCode != 0) {
                if (probeRes != null && isDrmError(probeRes.stderr)) {
                    throw new IOException("@err.media.drm_protected");
                }
                throw new IOException(compactError(
                        probeRes != null ? probeRes.stderr : "",
                        probeRes != null ? probeRes.stdout : "",
                        "yt-dlp probe failed."));
            }

            String probeLine = firstJsonLine(probeRes.stdout);
            if (probeLine == null) {
                throw new IOException("Could not parse video metadata from yt-dlp.");
            }
            JSONObject meta = new JSONObject(probeLine);
            if (meta.optBoolean("is_live", false)
                    || "is_live".equals(meta.optString("live_status", ""))
                    || "is_upcoming".equals(meta.optString("live_status", ""))) {
                throw new IOException("Live or scheduled streams exceed the 3-hour DoClip ceiling.");
            }
            String remoteTitle = meta.optString("title", stem);
            if (titleHint != null && !titleHint.isEmpty()
                    && (remoteTitle.isEmpty() || "HLSPlaylist".equalsIgnoreCase(remoteTitle))) {
                remoteTitle = titleHint;
            }
            double durationSecs = meta.optDouble("duration", 0.0);
            if (Double.isNaN(durationSecs) || durationSecs < 0.0) durationSecs = 0.0;
            int width = meta.optInt("width", 0);
            int height = meta.optInt("height", 0);

            if (durationSecs > MAX_DURATION_SECS) {
                throw new IOException("Video exceeds the maximum 3-hour (03:00:00) DoClip ceiling.");
            }

            if (CANCELLED.get()) {
                throw new CancelledException();
            }

            // Stage 2: Download & mux directly on device with live 0..100% progress
            sink.onProgress(2, 0, "Stage 2/2: Downloading (" + remoteTitle + ") 0%...");
            // yt-dlp reads the path as a template, where a literal percent sign is doubled.
            String outTemplate = new File(outDir, stem).getAbsolutePath().replace("%", "%%")
                    + ".%(ext)s";

            CommandResult dlRes = null;
            for (int profileIdx = winningProfileIdx; profileIdx < maxProfiles; profileIdx++) {
                List<String> dlCmd = new ArrayList<>();
                dlCmd.add(pythonBin.getAbsolutePath());
                dlCmd.add(ytdlp.getAbsolutePath());
                if (!qjsBin.isFile()) {
                    dlCmd.add("--no-cache-dir");
                }
                dlCmd.add("--no-playlist");
                dlCmd.add("--match-filter");
                dlCmd.add("!is_live");
                dlCmd.add("--newline");
                dlCmd.add("--progress");
                dlCmd.add("--progress-template");
                dlCmd.add("download:DOCLIP_PCT:%(progress._percent_str)s");
                if (hasCookies) {
                    dlCmd.add("--cookies");
                    dlCmd.add(cookiesFile);
                }
                if (qjsBin.isFile()) {
                    dlCmd.add("--js-runtimes");
                    dlCmd.add("quickjs:" + qjsBin.getAbsolutePath());
                    dlCmd.add("--remote-components");
                    dlCmd.add("ejs:github");
                }
                dlCmd.addAll(YouTubeFallback.profileArgs(profileIdx));
                if (ffmpegBin.isFile()) {
                    dlCmd.add("--ffmpeg-location");
                    dlCmd.add(ffmpegBin.getAbsolutePath());
                }

                if (!subtitlesOnly) {
                    appendFormatArgs(dlCmd, format, maxHeight, ffmpegBin.isFile());
                }
                appendSubtitleArgs(dlCmd, subtitleLang, subtitleFormat, subtitleAuto, subtitlesOnly);

                dlCmd.add("-o");
                dlCmd.add(outTemplate);
                dlCmd.add("--");
                dlCmd.add(effectiveUrl);

                dlRes = runRetryingHttp403(dlCmd, env, outDir, stem, line -> {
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
                }, true);

                if (CANCELLED.get()) {
                    throw new CancelledException();
                }
                if (dlRes.exitCode == 0) {
                    break;
                }
                if (isDrmError(dlRes.stderr) || !YouTubeFallback.shouldTryFallback(dlRes.stderr)) {
                    break;
                }
                sweepNewStemFiles(outDir, stem, preexisting);
            }

            if (dlRes == null || dlRes.exitCode != 0) {
                if (dlRes != null && isDrmError(dlRes.stderr)) {
                    throw new IOException("@err.media.drm_protected");
                }
                throw new IOException(compactError(
                        dlRes != null ? dlRes.stderr : "",
                        dlRes != null ? dlRes.stdout : "",
                        "yt-dlp download failed."));
            }

            List<File> subtitleFiles = listSubtitleFiles(outDir, stem);
            JSONArray subtitlesJson = buildSubtitlesJson(subtitleFiles, stem);

            if (subtitlesOnly) {
                if (subtitleFiles.isEmpty()) {
                    throw new IOException("@err.media.no_subtitles");
                }
                File firstSub = subtitleFiles.get(0);
                long totalSubBytes = 0L;
                for (File sf : subtitleFiles) totalSubBytes += sf.length();
                JSONObject payload = new JSONObject();
                payload.put("subtitles_only", true);
                payload.put("title", stem);
                payload.put("file_name", firstSub.getName());
                payload.put("local_file_path", firstSub.getAbsolutePath());
                payload.put("format", format);
                payload.put("platform", platform);
                payload.put("source_url", url);
                payload.put("duration_secs", durationSecs);
                payload.put("width", 0);
                payload.put("height", 0);
                payload.put("local_size_bytes", totalSubBytes);
                payload.put("subtitles", subtitlesJson);

                sink.onProgress(0, 100, "");
                sink.onDownloadComplete(payload.toString());
                return;
            }

            File finalFile = locateDownloadedFile(outDir, stem, format);
            if (finalFile == null || !finalFile.isFile()) {
                throw new IOException("Downloaded file not found in " + outDir.getAbsolutePath());
            }

            // Fill missing duration/dimensions from Android's native MediaMetadataRetriever
            if (durationSecs <= 0.0 || (isVideoFormat(format) && (width == 0 || height == 0))) {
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
                sweepNewStemFiles(outDir, stem, preexisting);
                throw new IOException("Downloaded file exceeds the 3-hour (03:00:00) DoClip limit.");
            }

            JSONObject payload = new JSONObject();
            payload.put("subtitles_only", false);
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
            payload.put("subtitles", subtitlesJson);

            sink.onProgress(0, 100, "");
            sink.onDownloadComplete(payload.toString());
        } catch (CancelledException ex) {
            if (outDir != null && stem != null) {
                sweepNewStemFiles(outDir, stem, preexisting);
            }
            sink.onProgress(0, 0, "");
            sink.onStatus("download_cancelled", false);
        } catch (Exception | OutOfMemoryError | LinkageError ex) {
            if (CANCELLED.get()) {
                if (outDir != null && stem != null) {
                    sweepNewStemFiles(outDir, stem, preexisting);
                }
                sink.onProgress(0, 0, "");
                sink.onStatus("download_cancelled", false);
            } else {
                sink.onProgress(0, 0, "");
                sink.onStatus("@mobile.download_failed|" + ex.getMessage(), true);
            }
        } finally {
            CANCELLED.set(false);
        }
    }

    /** Mirrors `build_ytdlp_format_args` in shared/media.rs; never downscales chosen `maxHeight`. */
    private static void appendFormatArgs(
            List<String> cmd,
            String format,
            int maxHeight,
            boolean hasFfmpeg
    ) {
        if (isAudioFormat(format)) {
            cmd.add("-x");
            cmd.add("--audio-format");
            cmd.add(ytDlpAudioFormat(format));
            if ("mp3".equals(format) || "ogg".equals(format)) {
                cmd.add("--audio-quality");
                cmd.add("5");
            } else if ("m4a".equals(format) || "aac".equals(format) || "opus".equals(format)) {
                cmd.add("--audio-quality");
                cmd.add("0");
            }
            return;
        }

        String hFilter = maxHeight > 0 ? "[height<=" + maxHeight + "]" : "";
        cmd.add("-f");
        if (hasFfmpeg) {
            String selector;
            if ("mp4".equals(format) || "mov".equals(format)) {
                selector = hFilter.isEmpty()
                        ? "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/bv*+ba/b"
                        : "bv*" + hFilter + "[ext=mp4]+ba[ext=m4a]/bv*" + hFilter + "+ba/b" + hFilter + "/bv*+ba/b";
            } else if ("webm".equals(format)) {
                selector = hFilter.isEmpty()
                        ? "bv*[ext=webm]+ba[ext=webm]/b[ext=webm]/bv*+ba/b"
                        : "bv*" + hFilter + "[ext=webm]+ba[ext=webm]/bv*" + hFilter + "+ba/b" + hFilter + "/bv*+ba/b";
            } else {
                selector = hFilter.isEmpty()
                        ? "bv*+ba/b"
                        : "bv*" + hFilter + "+ba/b" + hFilter + "/bv*+ba/b";
            }
            cmd.add(selector);
            cmd.add("--merge-output-format");
            cmd.add(format);
            if ("mov".equals(format)) {
                cmd.add("--remux-video");
                cmd.add("mov");
            }
        } else {
            cmd.add("b" + hFilter + "[ext=" + format + "]/b" + hFilter + "/b");
        }
    }

    /** Mirrors `build_ytdlp_subtitle_args` in shared/media.rs. */
    private static void appendSubtitleArgs(
            List<String> cmd,
            String subtitleLang,
            String subtitleFormat,
            boolean subtitleAuto,
            boolean subtitlesOnly
    ) {
        if (!isValidSubLangCode(subtitleLang)) return;
        cmd.add("--write-subs");
        if (subtitleAuto) {
            cmd.add("--write-auto-subs");
        }
        cmd.add("--sub-langs");
        cmd.add(subtitleLang);
        cmd.add("--convert-subs");
        cmd.add(subtitleFormat);
        if (subtitlesOnly) {
            cmd.add("--skip-download");
        }
    }

    private static List<File> listSubtitleFiles(File dir, String stem) {
        List<File> found = new ArrayList<>();
        File[] files = dir.listFiles();
        if (files == null) return found;
        String prefix = stem + ".";
        for (File f : files) {
            if (!f.isFile()) continue;
            String name = f.getName();
            if (!name.startsWith(prefix)) continue;
            int lastDot = name.lastIndexOf('.');
            if (lastDot < 0) continue;
            String ext = name.substring(lastDot + 1).toLowerCase(Locale.ROOT);
            if (SUBTITLE_FORMATS.contains(ext)) {
                found.add(f);
            }
        }
        return found;
    }

    private static JSONArray buildSubtitlesJson(List<File> subtitleFiles, String stem) {
        JSONArray arr = new JSONArray();
        String prefix = stem + ".";
        for (File f : subtitleFiles) {
            String name = f.getName();
            int lastDot = name.lastIndexOf('.');
            if (lastDot < 0) continue;
            String ext = name.substring(lastDot + 1).toLowerCase(Locale.ROOT);
            String middle = name.length() > prefix.length() && lastDot > prefix.length()
                    ? name.substring(prefix.length(), lastDot)
                    : "und";
            try {
                JSONObject obj = new JSONObject();
                obj.put("file_name", name);
                obj.put("file_path", f.getAbsolutePath());
                obj.put("lang", middle);
                obj.put("format", ext);
                obj.put("size_bytes", f.length());
                arr.put(obj);
            } catch (Exception ignored) {
            }
        }
        return arr;
    }

    private static void sweepNewStemFiles(File dir, String stem, Set<File> preexisting) {
        for (File leftover : filesWithStem(dir, stem)) {
            if (!preexisting.contains(leftover)) {
                leftover.delete();
            }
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
            CommandResult ver = runCommand(verCmd, buildRuntimeEnv(context), null, false);
            String version = ver.stdout.trim();
            if (ver.exitCode != 0 || version.isEmpty()) {
                tmp.delete();
                throw new IOException("the new version does not run on this device, so the previous one was kept. "
                        + compactError(ver.stderr, ver.stdout, ""));
            }
            installYtDlp(context, tmp, updatedYtDlpStamp(context));
            sink.onStatus("@mobile.downloader_updated|" + version, false);
        } catch (Exception | OutOfMemoryError | LinkageError ex) {
            sink.onStatus("@mobile.downloader_failed|" + ex.getMessage(), true);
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
            LineConsumer onLine,
            boolean trackCancel
    ) throws IOException, InterruptedException, CancelledException {
        Set<File> preexisting = filesWithStem(outDir, stem);
        for (int attempt = 1; ; attempt++) {
            if (trackCancel && CANCELLED.get()) {
                sweepNewStemFiles(outDir, stem, preexisting);
                throw new CancelledException();
            }
            CommandResult result = runCommand(cmd, env, onLine, trackCancel);
            if (result.exitCode != 0) {
                // A stale `.part` would be resumed against the new (re-signed) media URL.
                sweepNewStemFiles(outDir, stem, preexisting);
            }
            if (trackCancel && CANCELLED.get()) {
                throw new CancelledException();
            }
            if (!isHttp403(result.exitCode, result.stderr)) return result;
            if (attempt >= HTTP_403_MAX_ATTEMPTS) {
                throw new IOException("The site refused access (HTTP 403 Forbidden) "
                        + HTTP_403_MAX_ATTEMPTS
                        + " times in a row. Wait a few minutes or update yt-dlp in Settings.");
            }
            long totalWait = HTTP_403_BACKOFF_MS * attempt;
            long slept = 0L;
            while (slept < totalWait) {
                if (trackCancel && CANCELLED.get()) {
                    throw new CancelledException();
                }
                long step = Math.min(100L, totalWait - slept);
                Thread.sleep(step);
                slept += step;
            }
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
            LineConsumer onLine,
            boolean trackCancel
    ) throws IOException, InterruptedException, CancelledException {
        if (trackCancel && CANCELLED.get()) {
            throw new CancelledException();
        }
        ProcessBuilder pb = new ProcessBuilder(cmd);
        pb.environment().putAll(env);
        Process proc = pb.start();
        if (trackCancel) {
            ACTIVE_PROCESS.set(proc);
            if (CANCELLED.get()) {
                proc.destroyForcibly();
            }
        }

        StringBuilder outBuf = new StringBuilder();
        StringBuilder errBuf = new StringBuilder();

        try {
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
            if (trackCancel && CANCELLED.get()) {
                throw new CancelledException();
            }
            return new CommandResult(code, outBuf.toString(), errBuf.toString());
        } finally {
            if (trackCancel) {
                ACTIVE_PROCESS.compareAndSet(proc, null);
            }
        }
    }

    private static File locateDownloadedFile(File outDir, String stem, String format) {
        File exact = new File(outDir, stem + "." + format);
        if (exact.isFile()) return exact;
        File[] files = outDir.listFiles();
        if (files == null) return null;
        File best = null;
        for (File f : files) {
            String name = f.getName();
            if (!f.isFile() || !name.startsWith(stem + ".")) continue;
            int dot = name.lastIndexOf('.');
            String ext = dot >= 0 ? name.substring(dot + 1).toLowerCase(Locale.ROOT) : "";
            if (SUBTITLE_FORMATS.contains(ext) || "part".equals(ext) || "ytdl".equals(ext)) {
                continue;
            }
            if (best == null || f.lastModified() > best.lastModified()) {
                best = f;
            }
        }
        return best;
    }

    /** Same rules as `validate_asset_name` in shared/domain.rs, so a validated name is kept. */
    static String sanitizeStem(String raw) {
        String s = raw.replaceAll("(?i)\\.(mp4|mkv|webm|mov|mp3|m4a|aac|flac|wav|ogg|opus)$", "")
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

    private static final class ResolvedReddit {
        final String targetUrl;
        final String titleHint;

        ResolvedReddit(String targetUrl, String titleHint) {
            this.targetUrl = targetUrl;
            this.titleHint = titleHint;
        }
    }

    static boolean isRedditHost(String host) {
        if (host == null) return false;
        String lower = host.toLowerCase(Locale.ROOT);
        return "reddit.com".equals(lower)
                || lower.endsWith(".reddit.com")
                || "redd.it".equals(lower)
                || lower.endsWith(".redd.it");
    }

    private static boolean isRedditUrl(String rawUrl) {
        try {
            URI uri = URI.create(rawUrl.trim());
            String scheme = uri.getScheme();
            return ("https".equalsIgnoreCase(scheme) || "http".equalsIgnoreCase(scheme))
                    && isRedditHost(uri.getHost());
        } catch (IllegalArgumentException ex) {
            return false;
        }
    }

    static boolean isValidRedditVideoId(String id) {
        if (id == null || id.length() < 4 || id.length() > 32 || "link".equals(id)) {
            return false;
        }
        for (int i = 0; i < id.length(); i++) {
            char c = id.charAt(i);
            if (!((c >= 'a' && c <= 'z') || (c >= '0' && c <= '9'))) {
                return false;
            }
        }
        return true;
    }

    private static boolean isSupportedExternalVideoUrl(String url) {
        try {
            URI uri = URI.create(url.trim());
            String scheme = uri.getScheme();
            String host = uri.getHost();
            if (host == null || !("https".equalsIgnoreCase(scheme) || "http".equalsIgnoreCase(scheme))) {
                return false;
            }
            String h = host.toLowerCase(Locale.ROOT);
            return "youtu.be".equals(h) || "youtube.com".equals(h) || h.endsWith(".youtube.com")
                    || "x.com".equals(h) || h.endsWith(".x.com")
                    || "twitter.com".equals(h) || h.endsWith(".twitter.com")
                    || "instagram.com".equals(h) || h.endsWith(".instagram.com") || "instagr.am".equals(h)
                    || "tiktok.com".equals(h) || h.endsWith(".tiktok.com");
        } catch (IllegalArgumentException ex) {
            return false;
        }
    }

    private static ResolvedReddit resolveRedditUrl(String rawUrl) throws IOException {
        return resolveRedditUrlInner(rawUrl, true);
    }

    private static ResolvedReddit resolveRedditUrlInner(String rawUrl, boolean allowCrosspost) throws IOException {
        URI uri;
        try {
            uri = URI.create(rawUrl.trim());
        } catch (IllegalArgumentException ex) {
            throw new IOException("Paste a link to a specific Reddit post or v.redd.it video.", ex);
        }
        String host = uri.getHost();
        if (!isRedditHost(host)) {
            throw new IOException("Paste a link to a specific Reddit post or v.redd.it video.");
        }
        String lowerHost = host.toLowerCase(Locale.ROOT);
        String path = uri.getPath() == null ? "" : uri.getPath();
        String[] rawSegs = path.split("/");
        List<String> segs = new ArrayList<>();
        for (String s : rawSegs) {
            if (!s.isEmpty()) segs.add(s);
        }

        if ("v.redd.it".equals(lowerHost)) {
            if (segs.isEmpty()) {
                throw new IOException("Paste a link to a specific Reddit post or v.redd.it video.");
            }
            String vid = segs.get(0);
            if (!isValidRedditVideoId(vid)) {
                throw new IOException("This Reddit post does not contain a video.");
            }
            return new ResolvedReddit("https://v.redd.it/" + vid + "/HLSPlaylist.m3u8", null);
        }

        // Follow /r/<sub>/s/<code> short share redirects strictly over HTTPS on Reddit hosts.
        if (segs.size() >= 4
                && "r".equalsIgnoreCase(segs.get(0))
                && "s".equalsIgnoreCase(segs.get(2))
                && segs.get(1).matches("[A-Za-z0-9_-]{1,64}")
                && segs.get(3).matches("[A-Za-z0-9]{1,24}")) {
            String start = "https://www.reddit.com/r/" + segs.get(1) + "/s/" + segs.get(3);
            String target = followRedditShareRedirects(start);
            return resolveRedditUrlInner(target, allowCrosspost);
        }

        String sub = "reddit";
        String postId = null;
        if ("redd.it".equals(lowerHost) && !segs.isEmpty()
                && segs.get(0).matches("[A-Za-z0-9]{1,24}") && !"link".equalsIgnoreCase(segs.get(0))) {
            postId = segs.get(0);
        } else if (segs.size() >= 4
                && "r".equalsIgnoreCase(segs.get(0))
                && "comments".equalsIgnoreCase(segs.get(2))
                && segs.get(1).matches("[A-Za-z0-9_-]{1,64}")
                && segs.get(3).matches("[A-Za-z0-9]{1,24}")) {
            sub = segs.get(1);
            postId = segs.get(3);
        } else if (segs.size() >= 2
                && "comments".equalsIgnoreCase(segs.get(0))
                && segs.get(1).matches("[A-Za-z0-9]{1,24}")) {
            postId = segs.get(1);
        }
        if (postId == null) {
            throw new IOException("Paste a link to a specific Reddit post or v.redd.it video.");
        }

        String embedUrl = "https://embed.reddit.com/r/" + sub + "/comments/" + postId + "/";
        String html = fetchRedditHttpsText(embedUrl, REDDIT_MAX_PAGE_BYTES);
        if (html.contains("pageType=page_not_found")) {
            throw new IOException("This post or video was removed, is private, or is no longer available.");
        }

        String videoId = extractRedditVideoIdFromHtml(html);
        if (videoId != null) {
            String canonical = extractCanonicalRedditPost(html);
            if (canonical == null) {
                canonical = "https://www.reddit.com/r/" + sub + "/comments/" + postId + "/";
            }
            String title = fetchRedditOembedTitle(canonical);
            return new ResolvedReddit("https://v.redd.it/" + videoId + "/HLSPlaylist.m3u8", title);
        }

        Matcher postUrlMatcher = POST_EVENT_URL_PATTERN.matcher(html);
        if (postUrlMatcher.find()) {
            String postUrl = decodeSimpleEntities(postUrlMatcher.group(1)).trim();
            if (postUrl.endsWith("/undefined")) {
                throw new IOException("This post or video was removed, is private, or is no longer available.");
            }
            if (isSupportedExternalVideoUrl(postUrl)) {
                return new ResolvedReddit(postUrl, null);
            }
            if (allowCrosspost && isRedditUrl(postUrl) && !postUrl.contains("/comments/" + postId)) {
                return resolveRedditUrlInner(postUrl, false);
            }
        }

        String lowerHtml = html.toLowerCase(Locale.ROOT);
        if (lowerHtml.contains("this post was removed")
                || lowerHtml.contains("this post was deleted")
                || lowerHtml.contains("private community")
                || lowerHtml.contains("content is private")) {
            throw new IOException("This post or video was removed, is private, or is no longer available.");
        }
        throw new IOException("This Reddit post does not contain a video.");
    }

    private static String extractRedditVideoIdFromHtml(String html) {
        Matcher player = SHREDDIT_PLAYER_SRC_PATTERN.matcher(html);
        if (player.find()) {
            String id = findValidVideoId(player.group(1));
            if (id != null) return id;
        }
        return findValidVideoId(html);
    }

    private static String findValidVideoId(String text) {
        Matcher m = V_REDD_IT_PATTERN.matcher(text);
        while (m.find()) {
            String candidate = m.group(1);
            if (isValidRedditVideoId(candidate)) {
                return candidate;
            }
        }
        return null;
    }

    private static String extractCanonicalRedditPost(String html) {
        Matcher m = CANONICAL_POST_PATTERN.matcher(html);
        return m.find() ? m.group(0) : null;
    }

    private static String decodeSimpleEntities(String s) {
        return s.replace("&amp;", "&")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&#x27;", "'")
                .replace("&#x2F;", "/");
    }

    private static String followRedditShareRedirects(String startUrl) throws IOException {
        String current = startUrl;
        for (int hop = 0; hop < REDDIT_MAX_REDIRECTS; hop++) {
            URI curUri = URI.create(current);
            if (!"https".equalsIgnoreCase(curUri.getScheme()) || !isRedditHost(curUri.getHost())) {
                throw new IOException("The Reddit share link redirected outside Reddit and was refused.");
            }
            HttpURLConnection conn = (HttpURLConnection) curUri.toURL().openConnection();
            conn.setInstanceFollowRedirects(false);
            conn.setRequestMethod("HEAD");
            conn.setConnectTimeout(REDDIT_TIMEOUT_MS);
            conn.setReadTimeout(REDDIT_TIMEOUT_MS);
            conn.setRequestProperty("User-Agent", REDDIT_BROWSER_UA);
            try {
                int code = conn.getResponseCode();
                if (code == 301 || code == 302 || code == 303 || code == 307 || code == 308) {
                    String loc = conn.getHeaderField("Location");
                    if (loc == null || loc.trim().isEmpty()) {
                        throw new IOException("The Reddit share link redirect was invalid.");
                    }
                    loc = loc.trim();
                    String next;
                    if (loc.startsWith("/") && !loc.startsWith("//")) {
                        next = "https://" + curUri.getHost() + loc;
                    } else if (loc.startsWith("https://")) {
                        next = loc;
                    } else {
                        throw new IOException("The Reddit share link redirected to a non-HTTPS address and was refused.");
                    }
                    URI nextUri = URI.create(next);
                    if (!isRedditHost(nextUri.getHost())) {
                        throw new IOException("The Reddit share link redirected outside Reddit and was refused.");
                    }
                    current = next;
                    if (!current.contains("/s/")) {
                        return current;
                    }
                } else if (code == 404 || code == 410) {
                    throw new IOException("This post or video was removed, is private, or is no longer available.");
                } else if (code == 401 || code == 403) {
                    throw new IOException("This link needs an account to view.");
                } else {
                    return current;
                }
            } finally {
                conn.disconnect();
            }
        }
        throw new IOException("Too many redirects resolving Reddit share link.");
    }

    private static String fetchRedditHttpsText(String urlStr, int maxBytes) throws IOException {
        URI uri = URI.create(urlStr);
        if (!"https".equalsIgnoreCase(uri.getScheme()) || !isRedditHost(uri.getHost())) {
            throw new IOException("Refused non-Reddit HTTPS fetch.");
        }
        HttpURLConnection conn = (HttpURLConnection) uri.toURL().openConnection();
        conn.setInstanceFollowRedirects(false);
        conn.setConnectTimeout(REDDIT_TIMEOUT_MS);
        conn.setReadTimeout(REDDIT_TIMEOUT_MS);
        conn.setRequestProperty("User-Agent", REDDIT_BROWSER_UA);
        try {
            int code = conn.getResponseCode();
            if (code == 404 || code == 410) {
                throw new IOException("This post or video was removed, is private, or is no longer available.");
            }
            if (code == 401 || code == 403) {
                throw new IOException("This link needs an account to view.");
            }
            if (code != 200) {
                throw new IOException("Could not reach Reddit (HTTP " + code + ").");
            }
            try (InputStream in = new BufferedInputStream(conn.getInputStream())) {
                ByteArrayOutputStream out = new ByteArrayOutputStream();
                byte[] buf = new byte[16384];
                int total = 0;
                for (int r; (r = in.read(buf)) != -1; ) {
                    total += r;
                    if (total > maxBytes) {
                        throw new IOException("Reddit returned an unexpectedly large page (over 4 MB).");
                    }
                    out.write(buf, 0, r);
                }
                return out.toString(StandardCharsets.UTF_8.name());
            }
        } finally {
            conn.disconnect();
        }
    }

    private static String fetchRedditOembedTitle(String postUrl) {
        try {
            String encoded = URLEncoder.encode(postUrl, StandardCharsets.UTF_8.name());
            String json = fetchRedditHttpsText(
                    "https://www.reddit.com/oembed?url=" + encoded,
                    REDDIT_MAX_OEMBED_BYTES
            );
            String title = new JSONObject(json).optString("title", "").trim();
            return title.isEmpty() ? null : title;
        } catch (Exception ignored) {
            return null;
        }
    }

    private static void downloadFileOverHttps(String urlStr, File dest) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) URI.create(urlStr).toURL().openConnection();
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
