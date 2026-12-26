/** Rules behind the Library screen. */
import type { MediaAsset } from "./types";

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

export function isAudioClip(asset: Pick<MediaAsset, "format">): boolean {
    return asset.format.toLowerCase() === "mp3";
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

export type DownloadPlatform = "youtube" | "x" | "reddit" | "instagram" | "tiktok";

export const PLATFORM_NAMES: Record<DownloadPlatform, string> = {
    youtube: "YouTube",
    x: "X",
    reddit: "Reddit",
    instagram: "Instagram",
    tiktok: "TikTok",
};

const PLATFORM_HOSTS: Record<DownloadPlatform, { exact: string[]; suffix: string[] }> = {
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

/** Mirrors `MediaPlatform::detect_from_url` in shared/domain.rs, which checks the link again. */
export function detectPlatform(raw: string): DownloadPlatform | null {
    const lower = raw.trim().toLowerCase();
    const rest = /^https?:\/\/(.*)$/s.exec(lower)?.[1];
    if (rest === undefined) return null;
    const host = rest.split(/[/?#]/)[0];
    const found = (Object.keys(PLATFORM_HOSTS) as DownloadPlatform[]).find((platform) => {
        const { exact, suffix } = PLATFORM_HOSTS[platform];
        return exact.includes(host) || suffix.some((end) => host.endsWith(end));
    });
    return found ?? null;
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
    if (isAudioClip(asset)) return "MP3";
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
