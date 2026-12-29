import { describe, expect, test } from "bun:test";

import {
    NO_FILTER,
    clipsInScope,
    detectPlatform,
    formatTotalDuration,
    groupVaults,
    isAudioClip,
    isAudioFormat,
    isVideoFormat,
    matchingClips,
    originOf,
    qualityOf,
    shortLink,
    isWebLink,
    categoryTitle,
    vaultLeafName,
    vaultParentName,
    vaultScopeIds,
} from "../resources/js/library";
import { formatBytes, type MediaAsset, type VaultRecord } from "../resources/js/types";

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
    test("is recognised across all 31 named sites, HLS/DASH streams and public video pages", () => {
        const links: [string, string][] = [
            ["https://www.youtube.com/watch?v=aqz-KE-bpKQ", "youtube"],
            ["HTTPS://YOUTU.BE/aqz", "youtube"],
            [" https://x.com/a/status/1 ", "x"],
            ["https://vxtwitter.com/a", "x"],
            ["https://old.reddit.com/r/a", "reddit"],
            ["https://v.redd.it/abc", "reddit"],
            ["http://instagr.am/p/1", "instagram"],
            ["https://vm.tiktok.com/x", "tiktok"],
            ["https://fb.watch/abc123/", "facebook"],
            ["https://www.threads.net/@user/post/1", "threads"],
            ["https://bsky.app/profile/alice/post/1", "bluesky"],
            ["https://www.tumblr.com/blog/1", "tumblr"],
            ["https://br.pinterest.com/pin/123/", "pinterest"],
            ["https://imgur.com/gallery/abc", "imgur"],
            ["https://vimeo.com/76979871", "vimeo"],
            ["https://dai.ly/x8abc", "dailymotion"],
            ["https://www.twitch.tv/videos/123", "twitch"],
            ["https://kick.com/channel", "kick"],
            ["https://rumble.com/v1abc", "rumble"],
            ["https://odysee.com/@ch/vid", "odysee"],
            ["https://framatube.org/w/abc", "peertube"],
            ["https://video.example.org/videos/watch/123", "peertube"],
            ["https://vkvideo.ru/video-1_2", "vk"],
            ["https://b23.tv/abc", "bilibili"],
            ["https://www.douyin.com/video/123", "douyin"],
            ["https://xhslink.com/a/123", "xiaohongshu"],
            ["https://weibo.com/tv/show/1", "weibo"],
            ["https://www.kuaishou.com/short-video/1", "kuaishou"],
            ["https://www.loom.com/share/abc", "loom"],
            ["https://www.ted.com/talks/sample", "ted"],
            ["https://archive.org/details/sample", "internet_archive"],
            ["https://streamable.com/abc", "streamable"],
            ["https://soundcloud.com/artist/track", "soundcloud"],
            ["https://www.mixcloud.com/user/show/", "mixcloud"],
            ["https://artist.bandcamp.com/track/song", "bandcamp"],
            ["https://cdn.example.com/live/master.m3u8", "stream"],
            ["https://media.example.org/vod/manifest.mpd?token=abc", "stream"],
            ["https://streams.example.net/list.m3u", "stream"],
            ["https://example.com/watch/video", "web"],
            ["https://youtube.com.evil.test/x", "web"],
        ];
        for (const [link, platform] of links) expect(detectPlatform(link)).toBe(platform as never);
    });

    test("is refused for local, private, non-https generic and malformed links", () => {
        for (const link of [
            "",
            "youtube.com/watch?v=1",
            "ftp://youtube.com",
            "http://example.com/video",
            "http://cdn.example.com/master.m3u8",
            "https://localhost/master.m3u8",
            "https://127.0.0.1/master.m3u8",
            "https://192.168.1.10/stream.mpd",
            "https://10.0.0.5/stream.m3u8",
            "https://169.254.169.254/latest/m3u8",
            "https://[::1]/video",
            "https://[::ffff:127.0.0.1]/video",
            "https://user:pass@cdn.example.com/stream.m3u8",
            "https://intranet/video",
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

describe("artist folders and playlist accordion grouping", () => {
    function vault(id: number, name: string, assetCount: number, sizeBytes: number): VaultRecord {
        return {
            id,
            name,
            folder_path: `exports/${name}`,
            category_id: null,
            category_name: "",
            cover_image_path: "",
            asset_count: assetCount,
            size_bytes: sizeBytes,
            created_at: "",
        };
    }

    const vaults: VaultRecord[] = [
        vault(1, "musicas", 2, 200),
        vault(2, "two_steps_from_hell", 0, 1500),
        vault(3, "two_steps_from_hell/battlecry", 1, 800),
        vault(4, "two_steps_from_hell/unleashed", 1, 700),
        vault(5, "orphan/hits", 1, 100),
    ];

    test("splits parent and leaf folder names", () => {
        expect(vaultParentName("two_steps_from_hell")).toBeNull();
        expect(vaultParentName("two_steps_from_hell/unleashed")).toBe("two_steps_from_hell");
        expect(vaultLeafName("two_steps_from_hell")).toBe("two_steps_from_hell");
        expect(vaultLeafName("two_steps_from_hell/unleashed")).toBe("unleashed");
    });

    test("groups nested playlists under their parent artist folder and keeps orphans visible", () => {
        const groups = groupVaults(vaults);
        expect(groups.map((g) => g.parent.name)).toEqual([
            "musicas",
            "two_steps_from_hell",
            "orphan/hits",
        ]);
        expect(groups[1].children.map((c) => vaultLeafName(c.name))).toEqual([
            "battlecry",
            "unleashed",
        ]);
        expect(groups[1].totalAssets).toBe(2);
    });

    test("includes child playlist clips when the parent artist folder is selected", () => {
        expect(vaultScopeIds(vaults, 2)).toEqual(new Set([2, 3, 4]));
        expect(vaultScopeIds(vaults, 3)).toEqual(new Set([3]));
        const nestedClips = [
            clip(10, 1, 7, "standalone"),
            clip(11, 3, 7, "victory"),
            clip(12, 4, 7, "impossible"),
        ];
        expect(
            ids(clipsInScope(nestedClips, { vaultId: 2, categoryId: "all" }, vaults)),
        ).toEqual([11, 12]);
        expect(
            ids(clipsInScope(nestedClips, { vaultId: 3, categoryId: "all" }, vaults)),
        ).toEqual([11]);
    });
});
