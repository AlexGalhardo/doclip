/** Rules behind the Library screen. */
import { AUDIO_FORMATS, VIDEO_FORMATS, type MediaAsset } from "./types";

export type FormatFilter = "all" | "mp4" | "mp3";

export interface ClipFilter {
    vaultId: number | "all";
    categoryId: number | "all";
    format: FormatFilter;
    search: string;
}

export const NO_FILTER: ClipFilter = {
    vaultId: "all",
    categoryId: "all",
    format: "all",
    search: "",
};

const AUDIO_FORMAT_SET = new Set<string>(AUDIO_FORMATS);
const VIDEO_FORMAT_SET = new Set<string>(VIDEO_FORMATS);

export function isAudioFormat(fmt: string): boolean {
    const normalized = fmt.trim().replace(/^\./, "").toLowerCase();
    return AUDIO_FORMAT_SET.has(normalized) || normalized === "vorbis";
}

export function isVideoFormat(fmt: string): boolean {
    const normalized = fmt.trim().replace(/^\./, "").toLowerCase();
    if (AUDIO_FORMAT_SET.has(normalized) || normalized === "vorbis") return false;
    return VIDEO_FORMAT_SET.has(normalized);
}

export function isAudioClip(asset: Pick<MediaAsset, "format">): boolean {
    return isAudioFormat(asset.format);
}

/** Clips of the chosen playlist and category, before the format and the search. */
export function clipsInScope(
    assets: readonly MediaAsset[],
    { vaultId, categoryId }: Pick<ClipFilter, "vaultId" | "categoryId">
): MediaAsset[] {
    return assets.filter(
        (asset) =>
            (vaultId === "all" || asset.vault_id === vaultId) &&
            (categoryId === "all" || asset.category_id === categoryId)
    );
}

/** Narrows `clips` by format and by name. */
export function matchingClips(
    clips: readonly MediaAsset[],
    { format, search }: Pick<ClipFilter, "format" | "search">
): MediaAsset[] {
    const needle = search.trim().toLowerCase();
    return clips.filter(
        (asset) =>
            (format === "all" || isAudioClip(asset) === (format === "mp3")) &&
            (!needle || `${asset.title} ${asset.file_name}`.toLowerCase().includes(needle))
    );
}

export type DownloadPlatform = "youtube" | "x" | "reddit" | "instagram" | "tiktok" | "stream";

export const PLATFORM_NAMES: Record<DownloadPlatform, string> = {
    youtube: "YouTube",
    x: "X",
    reddit: "Reddit",
    instagram: "Instagram",
    tiktok: "TikTok",
    stream: "HLS / DASH",
};

type SitePlatform = Exclude<DownloadPlatform, "stream">;

const PLATFORM_HOSTS: Record<SitePlatform, { exact: string[]; suffix: string[] }> = {
    youtube: {
        exact: ["youtu.be", "youtube.com", "youtube-nocookie.com"],
        suffix: [".youtube.com", ".youtube-nocookie.com"],
    },
    x: {
        exact: ["x.com", "twitter.com", "fxtwitter.com", "vxtwitter.com"],
        suffix: [".x.com", ".twitter.com"],
    },
    reddit: { exact: ["reddit.com", "redd.it"], suffix: [".reddit.com", ".redd.it"] },
    instagram: { exact: ["instagram.com", "instagr.am"], suffix: [".instagram.com"] },
    tiktok: { exact: ["tiktok.com"], suffix: [".tiktok.com"] },
};

/** Mirrors `is_public_stream_manifest_url` in shared/domain.rs (blocks loopback/private/link-local hosts). */
function isPublicStreamManifestUrl(lower: string): boolean {
    if (!lower.startsWith("https://")) return false;
    const rest = lower.slice("https://".length);
    const authority = rest.split(/[/?#]/)[0] ?? "";
    if (!authority || authority.includes("@")) return false;
    const host = authority.startsWith("[")
        ? (authority.slice(1).split("]")[0] ?? "")
        : (authority.split(":")[0] ?? "");
    if (
        !host ||
        host === "localhost" ||
        host.endsWith(".localhost") ||
        host.endsWith(".local") ||
        host.endsWith(".internal") ||
        !host.includes(".")
    ) {
        return false;
    }
    const ipv4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(host);
    if (ipv4) {
        const [a, b, c, d] = ipv4.slice(1).map(Number);
        if (a > 255 || b > 255 || c > 255 || d > 255) return false;
        const disallowed =
            a === 0 ||
            a === 10 ||
            a === 127 ||
            (a === 169 && b === 254) ||
            (a === 172 && b >= 16 && b <= 31) ||
            (a === 192 && b === 168) ||
            (a === 100 && (b & 0xc0) === 64) ||
            (a >= 224 && a <= 239) ||
            (a === 255 && b === 255 && c === 255 && d === 255);
        if (disallowed) return false;
    }
    const pathOnly = (rest.split(/[?#]/)[0] ?? "").slice(authority.length);
    return pathOnly.endsWith(".m3u8") || pathOnly.endsWith(".mpd") || pathOnly.endsWith(".m3u");
}

/** Mirrors `MediaPlatform::detect_from_url` in shared/domain.rs, which checks the link again. */
export function detectPlatform(raw: string): DownloadPlatform | null {
    const lower = raw.trim().toLowerCase();
    const rest = /^https?:\/\/(.*)$/s.exec(lower)?.[1];
    if (rest === undefined) return null;
    const host = rest.split(/[/?#]/)[0];
    const found = (Object.keys(PLATFORM_HOSTS) as SitePlatform[]).find((platform) => {
        const { exact, suffix } = PLATFORM_HOSTS[platform];
        return exact.includes(host) || suffix.some((end) => host.endsWith(end));
    });
    if (found) return found;
    return isPublicStreamManifestUrl(lower) ? "stream" : null;
}

/** A length in words, for the sum of many clips. */
export function formatTotalDuration(secs: number): string {
    const total = Number.isFinite(secs) ? Math.max(0, Math.round(secs)) : 0;
    const hours = Math.floor(total / 3600);
    const minutes = Math.floor((total % 3600) / 60);
    if (hours > 0) return `${hours} h ${String(minutes).padStart(2, "0")} min`;
    return minutes > 0 ? `${minutes} min` : `${total} s`;
}

/** The short side of the video, as in "1080p", whether it is wide or tall. */
export function qualityOf(asset: Pick<MediaAsset, "format" | "width" | "height">): string {
    if (isAudioClip(asset)) return asset.format.trim().toUpperCase() || "AUDIO";
    const side = Math.min(asset.width, asset.height);
    return side > 0 ? `${side}p` : "";
}

/** Label key of where a clip came from, or the name of the site it was downloaded from. */
export function originOf(platform: string): { key: string } | { name: string } {
    if (platform in PLATFORM_NAMES) return { name: PLATFORM_NAMES[platform as DownloadPlatform] };
    switch (platform) {
        case "edited":
            return { key: "origin.edit" };
        case "split60":
            return { key: "origin.split" };
        default:
            return { key: "origin.upload" };
    }
}

/** A link without its scheme, for a narrow line. */
export function shortLink(url: string): string {
    return url.replace(/^https?:\/\/(www\.)?/i, "");
}

/** Where a clip came from is shown only when it is a web address, not an internal mark. */
export function isWebLink(source: string): boolean {
    return /^https?:\/\//i.test(source);
}

/** Categories are stored in capitals; people read `Sci fi`, as on the desktop. */
export function categoryTitle(name: string): string {
    return name.charAt(0).toUpperCase() + name.slice(1).toLowerCase();
}
