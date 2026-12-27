import { isAudioFormat } from "./library";
import type { MediaAsset } from "./types";

export interface PlayerTrack {
    /** Media URL; two tracks with the same `src` are the same media. */
    src: string;
    /** `null` for a local file that is not in the library yet. */
    assetId: number | null;
    vaultId: number | null;
    kind: "audio" | "video";
    format?: string;
    title: string;
    folder: string;
    posterUrl: string | null;
    durationSecs: number;
    /** Path of the screen the playback was started from. */
    originUrl: string;
}

export function pathOf(url: string): string {
    return url.split("?")[0];
}

export function trackFromAsset(asset: MediaAsset, originUrl: string): PlayerTrack {
    return {
        src: `/media/${asset.id}`,
        assetId: asset.id,
        vaultId: asset.vault_id,
        kind: isAudioFormat(asset.format) ? "audio" : "video",
        format: asset.format,
        title: asset.title,
        folder: asset.vault_name,
        posterUrl: asset.thumbnail_path ? `/thumb/${asset.id}` : null,
        durationSecs: asset.duration_secs,
        originUrl,
    };
}

/** The tracks of `queue` that share the folder and kind of `current`. */
export function playlistOf(queue: readonly PlayerTrack[], current: PlayerTrack): PlayerTrack[] {
    return queue.filter((track) => track.vaultId === current.vaultId && track.kind === current.kind);
}

/** Previous (`-1`) or next (`1`) track, wrapping around. `null` when `current` is not listed. */
export function adjacentTrack(
    queue: readonly PlayerTrack[],
    current: PlayerTrack,
    delta: 1 | -1
): PlayerTrack | null {
    const index = queue.findIndex((track) => track.src === current.src);
    if (index < 0) return null;
    return queue[(index + delta + queue.length) % queue.length];
}
