/** Rules behind the Library screen. */
import { AUDIO_FORMATS, VIDEO_FORMATS, type MediaAsset, type VaultFolder } from "./types";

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

export function vaultParentName(name: string): string | null {
    const idx = name.indexOf("/");
    return idx > 0 ? name.slice(0, idx) : null;
}

export function vaultLeafName(name: string): string {
    const idx = name.lastIndexOf("/");
    return idx >= 0 ? name.slice(idx + 1) : name;
}

/** Vault IDs covered by `vaultId`: itself plus any direct child playlists nested inside it. */
export function vaultScopeIds(
    vaults: readonly Pick<VaultFolder, "id" | "name">[],
    vaultId: number
): Set<number> {
    const ids = new Set<number>([vaultId]);
    const selected = vaults.find((v) => v.id === vaultId);
    if (selected && !selected.name.includes("/")) {
        const prefix = `${selected.name}/`;
        for (const v of vaults) {
            if (v.name.startsWith(prefix)) ids.add(v.id);
        }
    }
    return ids;
}

export interface VaultGroup {
    parent: VaultFolder;
    children: VaultFolder[];
    totalAssets: number;
}

/** Groups a flat vault list into top-level artist/parent folders with their nested playlists. */
export function groupVaults(vaults: readonly VaultFolder[]): VaultGroup[] {
    const groups: VaultGroup[] = vaults
        .filter((v) => !v.name.includes("/"))
        .map((parent) => ({ parent, children: [], totalAssets: parent.asset_count }));

    for (const vault of vaults.filter((v) => v.name.includes("/"))) {
        const parentName = vaultParentName(vault.name);
        const group = parentName ? groups.find((g) => g.parent.name === parentName) : undefined;
        if (group) {
            group.children.push(vault);
            group.totalAssets += vault.asset_count;
        } else {
            groups.push({ parent: vault, children: [], totalAssets: vault.asset_count });
        }
    }

    return groups;
}

/** Clips of the chosen playlist (and any child playlists) and category, before format and search. */
export function clipsInScope(
    assets: readonly MediaAsset[],
    { vaultId, categoryId }: Pick<ClipFilter, "vaultId" | "categoryId">,
    vaults?: readonly Pick<VaultFolder, "id" | "name">[]
): MediaAsset[] {
    const scope = vaultId === "all" ? null : vaults ? vaultScopeIds(vaults, vaultId) : new Set([vaultId]);
    return assets.filter(
        (asset) =>
            (scope === null || scope.has(asset.vault_id)) &&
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

export type DownloadPlatform =
    | "youtube"
    | "x"
    | "reddit"
    | "instagram"
    | "tiktok"
    | "facebook"
    | "threads"
    | "bluesky"
    | "tumblr"
    | "pinterest"
    | "imgur"
    | "vimeo"
    | "dailymotion"
    | "twitch"
    | "kick"
    | "rumble"
    | "odysee"
    | "peertube"
    | "vk"
    | "bilibili"
    | "douyin"
    | "xiaohongshu"
    | "weibo"
    | "kuaishou"
    | "loom"
    | "ted"
    | "internet_archive"
    | "streamable"
    | "soundcloud"
    | "mixcloud"
    | "bandcamp"
    | "stream"
    | "web";

export const FEATURED_PLATFORMS: readonly DownloadPlatform[] = [
    "youtube",
    "x",
    "reddit",
    "instagram",
    "tiktok",
];

export const PLATFORM_NAMES: Record<DownloadPlatform, string> = {
    youtube: "YouTube",
    x: "X",
    reddit: "Reddit",
    instagram: "Instagram",
    tiktok: "TikTok",
    facebook: "Facebook",
    threads: "Threads",
    bluesky: "Bluesky",
    tumblr: "Tumblr",
    pinterest: "Pinterest",
    imgur: "Imgur",
    vimeo: "Vimeo",
    dailymotion: "Dailymotion",
    twitch: "Twitch",
    kick: "Kick",
    rumble: "Rumble",
    odysee: "Odysee",
    peertube: "PeerTube",
    vk: "VK",
    bilibili: "Bilibili",
    douyin: "Douyin",
    xiaohongshu: "Xiaohongshu",
    weibo: "Weibo",
    kuaishou: "Kuaishou",
    loom: "Loom",
    ted: "TED",
    internet_archive: "Internet Archive",
    streamable: "Streamable",
    soundcloud: "SoundCloud",
    mixcloud: "Mixcloud",
    bandcamp: "Bandcamp",
    stream: "HLS / DASH",
    web: "Web Page",
};

type SitePlatform = Exclude<DownloadPlatform, "stream" | "web">;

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
    facebook: { exact: ["facebook.com", "fb.watch", "fb.com"], suffix: [".facebook.com", ".fb.com"] },
    threads: { exact: ["threads.net", "threads.com"], suffix: [".threads.net", ".threads.com"] },
    bluesky: { exact: ["bsky.app", "bsky.social"], suffix: [".bsky.app", ".bsky.social"] },
    tumblr: { exact: ["tumblr.com"], suffix: [".tumblr.com"] },
    pinterest: { exact: ["pinterest.com", "pin.it"], suffix: [".pinterest.com"] },
    imgur: { exact: ["imgur.com"], suffix: [".imgur.com"] },
    vimeo: { exact: ["vimeo.com"], suffix: [".vimeo.com"] },
    dailymotion: { exact: ["dailymotion.com", "dai.ly"], suffix: [".dailymotion.com"] },
    twitch: { exact: ["twitch.tv"], suffix: [".twitch.tv"] },
    kick: { exact: ["kick.com"], suffix: [".kick.com"] },
    rumble: { exact: ["rumble.com"], suffix: [".rumble.com"] },
    odysee: { exact: ["odysee.com", "lbry.tv"], suffix: [".odysee.com", ".lbry.tv"] },
    peertube: {
        exact: [
            "peertube.tv",
            "framatube.org",
            "tilvids.com",
            "spectra.video",
            "diode.zone",
            "makertube.net",
            "peertube.social",
        ],
        suffix: [
            ".peertube.tv",
            ".framatube.org",
            ".tilvids.com",
            ".spectra.video",
            ".diode.zone",
            ".makertube.net",
            ".peertube.social",
        ],
    },
    vk: { exact: ["vk.com", "vkvideo.ru", "vk.ru"], suffix: [".vk.com", ".vkvideo.ru", ".vk.ru"] },
    bilibili: { exact: ["bilibili.com", "b23.tv", "bilibili.tv"], suffix: [".bilibili.com", ".bilibili.tv"] },
    douyin: { exact: ["douyin.com", "iesdouyin.com"], suffix: [".douyin.com", ".iesdouyin.com"] },
    xiaohongshu: { exact: ["xiaohongshu.com", "xhslink.com"], suffix: [".xiaohongshu.com"] },
    weibo: { exact: ["weibo.com", "weibo.cn"], suffix: [".weibo.com", ".weibo.cn"] },
    kuaishou: {
        exact: ["kuaishou.com", "gifshow.com", "chenzhongtech.com"],
        suffix: [".kuaishou.com", ".gifshow.com", ".chenzhongtech.com"],
    },
    loom: { exact: ["loom.com"], suffix: [".loom.com"] },
    ted: { exact: ["ted.com"], suffix: [".ted.com"] },
    internet_archive: { exact: ["archive.org"], suffix: [".archive.org"] },
    streamable: { exact: ["streamable.com"], suffix: [".streamable.com"] },
    soundcloud: { exact: ["soundcloud.com", "snd.sc"], suffix: [".soundcloud.com"] },
    mixcloud: { exact: ["mixcloud.com"], suffix: [".mixcloud.com"] },
    bandcamp: { exact: ["bandcamp.com"], suffix: [".bandcamp.com"] },
};

const PINTEREST_TLDS = new Set([
    "com",
    "co.uk",
    "fr",
    "de",
    "es",
    "it",
    "jp",
    "ca",
    "com.au",
    "com.mx",
    "com.br",
    "pt",
    "nl",
    "at",
    "ch",
    "se",
    "dk",
    "ie",
    "nz",
    "ph",
    "ru",
    "cl",
    "co.kr",
]);

function isPinterestHost(host: string): boolean {
    if (host === "pin.it" || host === "pinterest.com" || host.endsWith(".pinterest.com")) return true;
    const idx = host.lastIndexOf("pinterest.");
    if (idx === -1 || (idx > 0 && host[idx - 1] !== ".")) return false;
    return PINTEREST_TLDS.has(host.slice(idx + "pinterest.".length));
}

function isDisallowedIpv4(host: string): boolean {
    const ipv4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(host);
    if (!ipv4) return false;
    const [a, b, c, d] = ipv4.slice(1).map(Number);
    if (a > 255 || b > 255 || c > 255 || d > 255) return true;
    return (
        a === 0 ||
        a === 10 ||
        a === 127 ||
        (a === 169 && b === 254) ||
        (a === 172 && b >= 16 && b <= 31) ||
        (a === 192 && b === 168) ||
        (a === 100 && (b & 0xc0) === 64) ||
        (a >= 224 && a <= 239) ||
        (a === 255 && b === 255 && c === 255 && d === 255)
    );
}

/** Mirrors `is_public_https_url` in shared/domain.rs (blocks loopback/private/link-local hosts). */
function isPublicHttpsUrl(lower: string): boolean {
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
        host.startsWith(".") ||
        host.endsWith(".") ||
        !host.includes(".")
    ) {
        return false;
    }
    if (authority.startsWith("[")) {
        // IPv6 literal checks: loopback, unspecified, multicast, ULA fc00::/7, link-local fe80::/10, v4-mapped
        if (
            host === "::1" ||
            host === "::" ||
            host.startsWith("ff") ||
            host.startsWith("fc") ||
            host.startsWith("fd") ||
            host.startsWith("fe8") ||
            host.startsWith("fe9") ||
            host.startsWith("fea") ||
            host.startsWith("feb")
        ) {
            return false;
        }
        const v4Mapped = /^::ffff:(\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3})$/.exec(host);
        if (v4Mapped && isDisallowedIpv4(v4Mapped[1])) return false;
    } else if (isDisallowedIpv4(host)) {
        return false;
    }
    return true;
}

/** Mirrors `is_public_stream_manifest_url` in shared/domain.rs. */
function isPublicStreamManifestUrl(lower: string): boolean {
    if (!isPublicHttpsUrl(lower)) return false;
    const rest = lower.slice("https://".length);
    const authority = rest.split(/[/?#]/)[0] ?? "";
    const pathOnly = (rest.split(/[?#]/)[0] ?? "").slice(authority.length);
    return pathOnly.endsWith(".m3u8") || pathOnly.endsWith(".mpd") || pathOnly.endsWith(".m3u");
}

/** Mirrors `MediaPlatform::detect_from_url` in shared/domain.rs, which checks the link again. */
export function detectPlatform(raw: string): DownloadPlatform | null {
    const trimmed = raw.trim();
    if (!trimmed || /[\x00-\x1f\x7f]/.test(trimmed)) return null;
    const lower = trimmed.toLowerCase();
    const rest = /^https?:\/\/(.*)$/s.exec(lower)?.[1];
    if (rest === undefined) return null;
    const authority = rest.split(/[/?#]/)[0] ?? "";
    if (!authority || authority.includes("@")) return null;
    const host = authority.startsWith("[")
        ? (authority.slice(1).split("]")[0] ?? "")
        : (authority.split(":")[0] ?? "");

    const found = (Object.keys(PLATFORM_HOSTS) as SitePlatform[]).find((platform) => {
        if (platform === "pinterest") return isPinterestHost(host);
        if (platform === "peertube") {
            const { exact, suffix } = PLATFORM_HOSTS.peertube;
            if (
                exact.includes(host) ||
                suffix.some((end) => host.endsWith(end)) ||
                host.startsWith("peertube.") ||
                host.includes(".peertube.")
            ) {
                return true;
            }
            const pathOnly = (rest.split(/[?#]/)[0] ?? "").slice(authority.length);
            return isPublicHttpsUrl(lower) && pathOnly.startsWith("/videos/watch/");
        }
        const { exact, suffix } = PLATFORM_HOSTS[platform];
        return exact.includes(host) || suffix.some((end) => host.endsWith(end));
    });
    if (found) return found;
    if (isPublicStreamManifestUrl(lower)) return "stream";
    return isPublicHttpsUrl(lower) ? "web" : null;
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
