package com.alexgalhardo.doclip;

import java.net.URI;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Locale;

/**
 * Pure-Java helper for Android YouTube bot-gate detection and fallback client profiles.
 *
 * Mobile carrier CGNAT / IPv6 ranges frequently trigger YouTube's anonymous
 * "Sign in to confirm you're not a bot" wall on the default web client. Retrying with IPv4 and
 * alternative YouTube clients (android_vr / tv_embedded / mweb) recovers public downloads
 * automatically without requiring browser cookies.
 */
final class YouTubeFallback {
    private static final List<List<String>> PROFILES = Collections.unmodifiableList(Arrays.asList(
            // 0: default yt-dlp strategy (with QuickJS + EJS)
            Collections.emptyList(),
            // 1: IPv4 + VR/TV embedded clients (dodges carrier IPv6 bot blocks and web PO-token gate)
            Collections.unmodifiableList(Arrays.asList(
                    "--force-ipv4", "--extractor-args", "youtube:player_client=android_vr,tv_embedded"
            )),
            // 2: IPv4 + TV embedded / mobile web fallback
            Collections.unmodifiableList(Arrays.asList(
                    "--force-ipv4", "--extractor-args", "youtube:player_client=tv_embedded,mweb"
            )),
            // 3: IPv4 + pure android_vr
            Collections.unmodifiableList(Arrays.asList(
                    "--force-ipv4", "--extractor-args", "youtube:player_client=android_vr"
            )),
            // 4: IPv6-safe fallback (for IPv6-only 5G/NAT64 mobile networks where --force-ipv4 fails)
            Collections.unmodifiableList(Arrays.asList(
                    "--extractor-args", "youtube:player_client=android_vr,tv_embedded"
            ))
    ));

    private YouTubeFallback() {}

    static int profileCount() {
        return PROFILES.size();
    }

    static List<String> profileArgs(int index) {
        if (index < 0 || index >= PROFILES.size()) {
            return Collections.emptyList();
        }
        return PROFILES.get(index);
    }

    static boolean isYouTubeHost(String host) {
        if (host == null) return false;
        String lower = host.toLowerCase(Locale.ROOT);
        return "youtube.com".equals(lower)
                || lower.endsWith(".youtube.com")
                || "youtu.be".equals(lower)
                || "youtube-nocookie.com".equals(lower)
                || lower.endsWith(".youtube-nocookie.com");
    }

    static boolean isYouTubeUrl(String rawUrl) {
        if (rawUrl == null || rawUrl.trim().isEmpty()) return false;
        try {
            URI uri = URI.create(rawUrl.trim());
            String scheme = uri.getScheme();
            return ("https".equalsIgnoreCase(scheme) || "http".equalsIgnoreCase(scheme))
                    && isYouTubeHost(uri.getHost());
        } catch (IllegalArgumentException ex) {
            return false;
        }
    }

    /**
     * Returns true when yt-dlp failed on YouTube due to anonymous bot-gating, missing challenge
     * formats, or network family mismatch (e.g. IPv6-only carrier rejection of --force-ipv4).
     */
    static boolean shouldTryFallback(String stderr) {
        if (stderr == null || stderr.trim().isEmpty()) return false;
        String lower = stderr.toLowerCase(Locale.ROOT);
        return lower.contains("sign in to confirm")
                || lower.contains("not a bot")
                || lower.contains("use --cookies")
                || lower.contains("cookies-from-browser")
                || lower.contains("failed to extract any player response")
                || lower.contains("requested format is not available")
                || lower.contains("network is unreachable")
                || lower.contains("failed to resolve")
                || lower.contains("unable to extract initial player response");
    }
}
