/** Rules behind the Edit Video, 60 Seconds and History screens. */
import { isVideoFormat } from "./library";
import type { HistoryEntry, MediaAsset } from "./types";

export const RECENT_LIMIT = 20;
/** Mirrors `SPLIT_CHUNK_SECS` in shared/domain.rs. */
export const SPLIT_CHUNK_SECS = 60;
/** Mirrors `FILMSTRIP_FRAMES` in shared/media.rs. */
export const FILMSTRIP_FRAMES = 16;
const MAX_SPLIT_SECS = 10800;

export type PickerChip = "recent" | "all" | number;

/**
 * Videos the picker lists; a number chip is a folder id. `longerThan` hides shorter clips, and the
 * selected video stays listed even when it is older than the recent ones.
 */
export function filterLibrary(
    assets: readonly MediaAsset[],
    chip: PickerChip,
    query: string,
    longerThan = 0,
    selectedId = 0
): MediaAsset[] {
    const needle = query.trim().toLowerCase();
    const eligible = (a: MediaAsset) =>
        isVideoFormat(a.format) && (longerThan <= 0 || a.duration_secs > longerThan);
    const list = assets.filter(
        (a) =>
            eligible(a) &&
            (typeof chip !== "number" || a.vault_id === chip) &&
            (!needle || a.title.toLowerCase().includes(needle))
    );
    list.sort((a, b) => (chip === "all" ? a.title.localeCompare(b.title) : b.id - a.id));
    // A search reaches the whole library, not only the newest videos.
    if (chip !== "recent" || needle) return list;
    const recent = list.slice(0, RECENT_LIMIT);
    const selected = list.slice(RECENT_LIMIT).find((a) => a.id === selectedId);
    return selected ? [selected, ...recent] : recent;
}

/** `?asset_id=` of a screen opened from History. */
export function requestedAssetId(url: string): number | null {
    const id = Number(new URLSearchParams(url.split("?")[1] ?? "").get("asset_id"));
    return Number.isInteger(id) && id > 0 ? id : null;
}

export interface SplitPart {
    index: number;
    start: number;
    end: number;
    duration: number;
}

/** Mirrors `plan_60s_splits` in shared/domain.rs; empty when the video cannot be split. */
export function planSplitParts(duration: number): SplitPart[] {
    if (!(duration > SPLIT_CHUNK_SECS) || duration > MAX_SPLIT_SECS) return [];
    const parts: SplitPart[] = [];
    let cursor = 0;
    while (cursor < duration - 0.05) {
        const end = Math.min(cursor + SPLIT_CHUNK_SECS, duration);
        if (end - cursor >= 0.25) {
            parts.push({ index: parts.length + 1, start: cursor, end, duration: end - cursor });
        }
        cursor = end;
    }
    return parts;
}

export function isShortPart(part: SplitPart): boolean {
    return part.duration < SPLIT_CHUNK_SECS - 0.5;
}

export function filmstripTimestamp(duration: number, index: number): number {
    return (Math.max(0, duration) / FILMSTRIP_FRAMES) * (index + 0.5);
}

export function filmstripIndexAt(duration: number, secs: number): number {
    if (duration <= 0) return 0;
    const slot = Math.floor((Math.max(0, secs) / duration) * FILMSTRIP_FRAMES);
    return Math.min(FILMSTRIP_FRAMES - 1, slot);
}

export function parseTimestamp(raw: string): number | null {
    const trimmed = raw.trim();
    if (!trimmed) return null;
    if (/^\d+(\.\d+)?$/.test(trimmed)) return Number(trimmed);
    const parts = trimmed.split(":").map((p) => Number(p));
    if (parts.some((n) => Number.isNaN(n))) return null;
    if (parts.length === 2) return parts[0] * 60 + parts[1];
    if (parts.length === 3) return parts[0] * 3600 + parts[1] * 60 + parts[2];
    return null;
}

/** Below this a difference is only the rounding of `formatTimestamp`. */
const SAME_TIME_SECS = 0.001;

/**
 * The trim to send: an end that is the clip's own is left empty, so nothing is cut there. Text that
 * is not a time goes as it is, and the server says what is wrong with it.
 */
export function trimFields(
    start: string,
    end: string,
    duration: number
): { start_time: string; end_time: string } {
    const startSecs = parseTimestamp(start);
    const endSecs = parseTimestamp(end);
    const endsAtClipEnd =
        endSecs !== null && duration > 0 && Math.abs(endSecs - duration) <= SAME_TIME_SECS;
    return { start_time: startSecs === 0 ? "" : start, end_time: endsAtClipEnd ? "" : end };
}

export type TrimDrag =
    | { kind: "start" }
    | { kind: "end" }
    | { kind: "window"; anchorFrac: number; origStartFrac: number; widthFrac: number };

/** Mirrors `apply_trim_drag` in the desktop app: new `[start, end]` for a pointer at `frac`. */
export function applyTrimDrag(
    drag: TrimDrag,
    frac: number,
    start: number,
    end: number,
    duration: number
): [number, number] {
    if (duration <= 0.1) return [0, 0];
    const minGap = Math.max(0.1, Math.min(0.5, duration * 0.25));
    const f = Math.max(0, Math.min(1, frac));
    if (drag.kind === "start") {
        const next = Math.max(0, Math.min(Math.max(0, end - minGap), f * duration));
        return [next, Math.max(next + minGap, Math.min(duration, end))];
    }
    if (drag.kind === "end") {
        const next = Math.max(Math.min(duration, start + minGap), f * duration);
        return [Math.max(0, Math.min(next - minGap, start)), next];
    }
    const width = Math.max(minGap / duration, Math.min(1, drag.widthFrac));
    const startFrac = Math.max(
        0,
        Math.min(1 - width, drag.origStartFrac + (f - drag.anchorFrac))
    );
    return [startFrac * duration, Math.min(duration, (startFrac + width) * duration)];
}

export interface CropRect {
    x: number;
    y: number;
    width: number;
    height: number;
}

/** Largest centered, even-sized rectangle with the `ratioW:ratioH` shape. */
export function presetCrop(
    width: number,
    height: number,
    ratioW: number,
    ratioH: number
): CropRect {
    let w = width;
    let h = Math.floor((w * ratioH) / ratioW);
    if (h > height) {
        h = height;
        w = Math.floor((h * ratioW) / ratioH);
    }
    w = Math.max(16, w - (w % 2));
    h = Math.max(16, h - (h % 2));
    return { x: Math.floor((width - w) / 2), y: Math.floor((height - h) / 2), width: w, height: h };
}

export const CROP_FORMATS = [
    { id: "original", ratio: null },
    { id: "9:16", ratio: [9, 16] },
    { id: "1:1", ratio: [1, 1] },
    { id: "16:9", ratio: [16, 9] },
    { id: "free", ratio: null },
] as const;

export type CropFormatId = (typeof CROP_FORMATS)[number]["id"];

/** Format of `crop`, matched by size so that a moved preset keeps its chip. */
export function cropFormat(crop: CropRect | null, width: number, height: number): CropFormatId {
    if (!crop) return "original";
    const match = CROP_FORMATS.find((format) => {
        if (!format.ratio) return false;
        const preset = presetCrop(width, height, format.ratio[0], format.ratio[1]);
        return (
            Math.abs(preset.width - crop.width) <= 2 && Math.abs(preset.height - crop.height) <= 2
        );
    });
    return match?.id ?? "free";
}

/** Actions that made a file, with the filter each one has; every other action is organisation. */
export const HISTORY_FILTERS = [
    { code: "all", label: "history.f_all" },
    { code: "download_completed", label: "history.f_downloads" },
    { code: "video_edited", label: "history.f_edits" },
    { code: "video_split_60s", label: "history.f_splits" },
    { code: "audio_extracted_mp3", label: "history.f_audio" },
    { code: "upload_imported", label: "history.f_uploads" },
    { code: "organisation", label: "history.f_organisation" },
] as const;

export type HistoryFilter = (typeof HISTORY_FILTERS)[number]["code"];

export function isMediaEntry(entry: HistoryEntry): boolean {
    return HISTORY_FILTERS.some((filter) => filter.code === entry.action);
}

export function matchesHistory(entry: HistoryEntry, filter: HistoryFilter, query: string): boolean {
    if (filter === "organisation" && isMediaEntry(entry)) return false;
    if (filter !== "all" && filter !== "organisation" && entry.action !== filter) return false;
    const needle = query.trim().toLowerCase();
    if (!needle) return true;
    return [entry.title, entry.details, entry.source_url].some((field) =>
        field.toLowerCase().includes(needle)
    );
}

/** Actions told in one line when several happen in a row. */
const GROUPED_ACTIONS = new Set(["vault_created", "vault_cover_updated", "category_created"]);

export interface HistoryDay {
    /** `dd/mm/yyyy`. */
    date: string;
    /** A file entry alone, or the organisation entries told in one line. */
    rows: HistoryEntry[][];
}

/** Splits the entries (newest first) by day, joining runs of the same grouped action. */
export function groupHistory(entries: readonly HistoryEntry[]): HistoryDay[] {
    const days: HistoryDay[] = [];
    for (const entry of entries) {
        const date = entry.created_at.split(" ")[0];
        let day = days[days.length - 1];
        if (day?.date !== date) {
            day = { date, rows: [] };
            days.push(day);
        }
        const row = day.rows[day.rows.length - 1];
        if (row && GROUPED_ACTIONS.has(entry.action) && row[0].action === entry.action) row.push(entry);
        else day.rows.push([entry]);
    }
    return days;
}

/** The playlist a file was in when the entry was written: `<playlist>/<video|audio>/<file>`. */
export function playlistOfPath(path: string): string {
    const parts = path.split(/[\\/]/);
    return parts[parts.length - 3] ?? "";
}

/** `dd/mm/yyyy`, the date part of the timestamps stored by shared/store.rs. */
export function formatDate(date: Date): string {
    const pad = (n: number) => String(n).padStart(2, "0");
    return `${pad(date.getDate())}/${pad(date.getMonth() + 1)}/${date.getFullYear()}`;
}

export function dayKey(date: string, now: Date): "history.today" | "history.yesterday" | null {
    if (date === formatDate(now)) return "history.today";
    const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
    return date === formatDate(yesterday) ? "history.yesterday" : null;
}
