package com.alexgalhardo.doclip;

import java.util.List;

/**
 * Plain JVM test, run from {@code mobile/android}:
 * {@code javac -d <dir> java/com/alexgalhardo/doclip/YouTubeFallback.java tests/YouTubeFallbackTest.java
 * && java -cp <dir> com.alexgalhardo.doclip.YouTubeFallbackTest}
 */
final class YouTubeFallbackTest {
    private YouTubeFallbackTest() {}

    public static void main(String[] args) {
        recognisesYouTubeUrlsOnly();
        detectsBotGateAndClientFailures();
        providesDefaultIpv4AndIpv6SafeProfiles();
        System.out.println("ok");
    }

    private static void recognisesYouTubeUrlsOnly() {
        for (String url : new String[]{
                "https://www.youtube.com/watch?v=jNQXAC9IVRw",
                "https://youtu.be/jNQXAC9IVRw",
                "https://m.youtube.com/shorts/dQw4w9WgXcQ",
                "https://music.youtube.com/watch?v=dQw4w9WgXcQ",
                "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ"
        }) {
            if (!YouTubeFallback.isYouTubeUrl(url)) {
                throw new AssertionError("expected YouTube URL: " + url);
            }
        }
        for (String url : new String[]{
                "https://vimeo.com/123456",
                "https://notyoutube.com/watch?v=123",
                "https://www.reddit.com/r/videos/comments/abc/title/",
                "",
                "not-a-url"
        }) {
            if (YouTubeFallback.isYouTubeUrl(url)) {
                throw new AssertionError("did not expect YouTube URL: " + url);
            }
        }
    }

    private static void detectsBotGateAndClientFailures() {
        String[] triggers = {
                "ERROR: [youtube] abc: Sign in to confirm you're not a bot. Use --cookies-from-browser or --cookies for the authentication.",
                "ERROR: [youtube] abc: Requested format is not available. Use --list-formats for a list of available formats",
                "ERROR: [youtube] abc: Failed to extract any player response",
                "ERROR: Unable to download webpage: [Errno 101] Network is unreachable"
        };
        for (String stderr : triggers) {
            if (!YouTubeFallback.shouldTryFallback(stderr)) {
                throw new AssertionError("expected fallback trigger for: " + stderr);
            }
        }
        String[] nonTriggers = {
                "ERROR: [youtube] abc: Private video. Sign in if you've been granted access to this video",
                "ERROR: [youtube] abc: Video unavailable. This video has been removed by the uploader",
                "ERROR: This video is DRM protected"
        };
        for (String stderr : nonTriggers) {
            if (YouTubeFallback.shouldTryFallback(stderr)) {
                throw new AssertionError("did not expect fallback trigger for: " + stderr);
            }
        }
    }

    private static void providesDefaultIpv4AndIpv6SafeProfiles() {
        if (YouTubeFallback.profileCount() < 5) {
            throw new AssertionError("expected at least 5 profiles");
        }
        if (!YouTubeFallback.profileArgs(0).isEmpty()) {
            throw new AssertionError("profile 0 must be default (empty)");
        }
        List<String> firstFallback = YouTubeFallback.profileArgs(1);
        if (!firstFallback.contains("--force-ipv4")
                || !firstFallback.contains("youtube:player_client=android_vr,tv_embedded")) {
            throw new AssertionError("unexpected profile 1: " + firstFallback);
        }
        List<String> lastFallback = YouTubeFallback.profileArgs(YouTubeFallback.profileCount() - 1);
        if (lastFallback.contains("--force-ipv4")) {
            throw new AssertionError("final fallback must remain IPv6-compatible: " + lastFallback);
        }
    }
}
