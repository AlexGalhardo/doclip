import { describe, expect, test } from "bun:test";

import {
    NO_FILTER,
    clipsInScope,
    detectPlatform,
    formatTotalDuration,
    isAudioClip,
    isAudioFormat,
    isVideoFormat,
    matchingClips,
    originOf,
    qualityOf,
    shortLink,
    isWebLink,
    categoryTitle,
} from "../resources/js/library";
import { formatBytes, type MediaAsset } from "../resources/js/types";

function clip(id: number, vaultId: number, categoryId: number | null, title: string, format = "mp4") {
    return {
        id,
        vault_id: vaultId,
        category_id: categoryId,
        category_name: "MEMES",
        title,
        file_name: `${title}.${format}`,
        format,
    } as MediaAsset;
}

const clips = [
    clip(1, 1, 7, "bunny_butterfly"),
    clip(2, 1, null, "Sintel_Audio", "mp3"),
    clip(3, 2, 7, "coffee_run"),
];
const ids = (list: MediaAsset[]) => list.map((asset) => asset.id);

describe("clips shown in the library", () => {
    test("follow the playlist and the category", () => {
        expect(ids(clipsInScope(clips, NO_FILTER))).toEqual([1, 2, 3]);
        expect(ids(clipsInScope(clips, { vaultId: 1, categoryId: "all" }))).toEqual([1, 2]);
        expect(ids(clipsInScope(clips, { vaultId: "all", categoryId: 7 }))).toEqual([1, 3]);
    });

    test("are narrowed by format", () => {
        expect(ids(matchingClips(clips, { format: "mp3", search: "" }))).toEqual([2]);
        expect(ids(matchingClips(clips, { format: "mp4", search: "" }))).toEqual([1, 3]);
    });

    test("are searched by name, whatever the case", () => {
        expect(ids(matchingClips(clips, { format: "all", search: " sintel " }))).toEqual([2]);
        expect(ids(matchingClips(clips, { format: "all", search: ".mp4" }))).toEqual([1, 3]);
        expect(ids(matchingClips(clips, { format: "all", search: "memes" }))).toEqual([]);
    });
});

describe("the site of a link", () => {
    test("is recognised as the server does", () => {
        const links: [string, string][] = [
            ["https://www.youtube.com/watch?v=aqz-KE-bpKQ", "youtube"],
            ["HTTPS://YOUTU.BE/aqz", "youtube"],
            [" https://x.com/a/status/1 ", "x"],
            ["https://vxtwitter.com/a", "x"],
            ["https://old.reddit.com/r/a", "reddit"],
            ["https://v.redd.it/abc", "reddit"],
            ["http://instagr.am/p/1", "instagram"],
            ["https://vm.tiktok.com/x", "tiktok"],
            ["https://cdn.example.com/live/master.m3u8", "stream"],
            ["https://media.example.org/vod/manifest.mpd?token=abc", "stream"],
            ["https://streams.example.net/list.m3u", "stream"],
        ];
        for (const [link, platform] of links) expect(detectPlatform(link)).toBe(platform as never);
    });

    test("is refused for other sites, look-alikes and links without a scheme", () => {
        for (const link of [
            "",
            "youtube.com/watch?v=1",
            "https://example.com/youtube.com",
            "https://notyoutube.com/x",
            "https://youtube.com.evil.test/x",
            "ftp://youtube.com",
            "http://cdn.example.com/master.m3u8",
            "https://localhost/master.m3u8",
            "https://127.0.0.1/master.m3u8",
            "https://192.168.1.10/stream.mpd",
            "https://10.0.0.5/stream.m3u8",
            "https://169.254.169.254/latest.m3u8",
            "https://user:pass@cdn.example.com/stream.m3u8",
        ]) {
            expect(detectPlatform(link)).toBeNull();
        }
    });
});

test("classifies all 11 video and audio formats consistently", () => {
    for (const fmt of ["mp4", "mkv", "webm", "mov"]) {
        expect(isVideoFormat(fmt)).toBe(true);
        expect(isAudioFormat(fmt)).toBe(false);
        expect(isAudioClip({ format: fmt })).toBe(false);
    }
    for (const fmt of ["mp3", "m4a", "aac", "flac", "wav", "ogg", "opus"]) {
        expect(isAudioFormat(fmt)).toBe(true);
        expect(isVideoFormat(fmt)).toBe(false);
        expect(isAudioClip({ format: fmt })).toBe(true);
    }
    expect(qualityOf({ format: "flac", width: 0, height: 0 })).toBe("FLAC");
    expect(qualityOf({ format: "mkv", width: 1920, height: 1080 })).toBe("1080p");
    expect(originOf("stream")).toEqual({ name: "HLS / DASH" });
});

test("total lengths are said in words", () => {
    expect([0, 45, 60, 3599, 3960, 7200].map(formatTotalDuration)).toEqual([
        "0 s",
        "45 s",
        "1 min",
        "59 min",
        "1 h 06 min",
        "2 h 00 min",
    ]);
});

test("sizes have one decimal and follow the language", () => {
    const mb = 1024 * 1024;
    const sizes = [0, 512, 2048, 179.94 * mb, 1536 * mb];
    expect(sizes.map((bytes) => formatBytes(bytes, "en"))).toEqual([
        "0 B",
        "512 B",
        "2.0 KB",
        "179.9 MB",
        "1.5 GB",
    ]);
    expect(formatBytes(179.94 * mb, "pt")).toBe("179,9 MB");
    expect(formatBytes(179.94 * mb, "es")).toBe("179,9 MB");
});

test("quality is the short side of the video", () => {
    expect(qualityOf({ format: "mp4", width: 1920, height: 1080 })).toBe("1080p");
    expect(qualityOf({ format: "mp4", width: 608, height: 1080 })).toBe("608p");
    expect(qualityOf({ format: "mp4", width: 0, height: 0 })).toBe("");
    expect(qualityOf({ format: "mp3", width: 0, height: 0 })).toBe("MP3");
});

test("says where a clip came from", () => {
    expect(originOf("youtube")).toEqual({ name: "YouTube" });
    expect(originOf("local")).toEqual({ key: "origin.upload" });
    expect(originOf("edited")).toEqual({ key: "origin.edit" });
    expect(shortLink("https://www.youtube.com/watch?v=1")).toBe("youtube.com/watch?v=1");
});

test("an internal mark is not shown as the source of a clip", () => {
    expect(isWebLink("https://youtu.be/abc")).toBe(true);
    expect(isWebLink("extracted:12")).toBe(false);
    expect(isWebLink("")).toBe(false);
});

test("categories stored in capitals read as on the desktop", () => {
    expect(categoryTitle("SCI FI")).toBe("Sci fi");
    expect(categoryTitle("ANIMATION")).toBe("Animation");
    expect(categoryTitle("")).toBe("");
});
