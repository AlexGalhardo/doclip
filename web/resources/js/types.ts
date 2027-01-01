import { Lang, t } from "./i18n";

export interface Category {
    id: number;
    name: string;
    slug: string;
    color: string;
    sort_order: number;
}

export interface VaultFolder {
    id: number;
    name: string;
    folder_path: string;
    description: string;
    cover_image_path?: string;
    asset_count: number;
    size_bytes: number;
    created_at: string;
    updated_at: string;
}

export type VideoFormat = "mp4" | "mkv" | "webm" | "mov";
export type AudioFormat = "mp3" | "m4a" | "aac" | "flac" | "wav" | "ogg" | "opus";
export type DownloadFormat = VideoFormat | AudioFormat;

export const VIDEO_FORMATS: readonly VideoFormat[] = ["mp4", "mkv", "webm", "mov"];
export const AUDIO_FORMATS: readonly AudioFormat[] = [
    "mp3",
    "m4a",
    "aac",
    "flac",
    "wav",
    "ogg",
    "opus",
];
export const ALL_DOWNLOAD_FORMATS: readonly DownloadFormat[] = [
    ...VIDEO_FORMATS,
    ...AUDIO_FORMATS,
];

export type SubtitleFormat = "srt" | "vtt" | "ass" | "ssa";
export const SUBTITLE_FORMATS: readonly SubtitleFormat[] = ["srt", "vtt", "ass", "ssa"];

export interface VideoQualityOption {
    height: number;
    label: string;
    estimated_bytes?: number | null;
}

export interface SubtitleTrack {
    lang: string;
    label: string;
    auto_generated?: boolean;
}

export interface SubtitleFile {
    file_name: string;
    lang: string;
    format: SubtitleFormat;
    size_bytes: number;
}

export type DownloadJobStage = "downloading" | "done" | "error" | "cancelled";

export interface MediaAsset {
    id: number;
    vault_id: number;
    vault_name: string;
    category_id: number | null;
    category_name: string;
    category_color: string;
    title: string;
    file_name: string;
    file_path: string;
    format: string;
    platform: string;
    source_url: string;
    duration_secs: number;
    width: number;
    height: number;
    size_bytes: number;
    thumbnail_path: string;
    compressed?: boolean;
    subtitles?: SubtitleFile[];
    created_at: string;
    updated_at: string;
}

/** `selectedId` while it is still in `items`, otherwise the first one (`0` for an empty list). */
export function keepSelectedId(
    items: readonly { id: number }[],
    selectedId: number | null
): number {
    const kept = items.some((item) => item.id === selectedId) ? selectedId : items[0]?.id;
    return kept ?? 0;
}

export function findById<T extends { id: number }>(
    items: readonly T[],
    id: number | null
): T | null {
    return items.find((item) => item.id === id) ?? null;
}

/** Folder and clip of a `/biblioteca?vault_id=<id>&asset_id=<id>` link, as History opens. */
export function vaultLinkOf(url: string): { vaultId: number | null; assetId: number | null } {
    const params = new URLSearchParams(url.split("?")[1] ?? "");
    const idOf = (name: string): number | null => {
        const id = Number(params.get(name));
        return Number.isInteger(id) && id > 0 ? id : null;
    };
    return { vaultId: idOf("vault_id"), assetId: idOf("asset_id") };
}

export interface HistoryEntry {
    id: number;
    action: string;
    entity_type: string;
    title: string;
    details: string;
    source_url: string;
    asset_id: number | null;
    vault_id: number | null;
    file_path: string;
    asset_exists: boolean;
    created_at: string;
}

export interface ToolsStatus {
    yt_dlp: string | null;
    ffmpeg: string | null;
    ffprobe: string | null;
}

export type AccentCode = "green" | "blue" | "red" | "orange" | "mono" | "purple";

/** Mirrors `AccentSwatch` in `shared/domain.rs`, the single source of the accent colors. */
export interface AccentSwatch {
    code: AccentCode;
    dark: string;
    dark_foreground: string;
    dark_soft: string;
    light: string;
    light_foreground: string;
    light_soft: string;
}

export interface AppPrefs {
    theme: string;
    lang: string;
    side_min: boolean;
    zoom_pct: number;
    fullscreen: boolean;
    auto_upgrade: boolean;
    auto_logout_mins?: number;
    volume_pct?: number;
    /** Every player starts its media again when it ends. */
    repeat?: boolean;
    accent?: AccentCode;
    setup_completed?: boolean;
    error_reports?: boolean;
    yt_dlp_path: string;
    ffmpeg_path: string;
    ffprobe_path: string;
    yt_dlp_cookies_browser?: string;
    yt_dlp_cookies_file?: string;
    default_vault_root: string;
    server_url: string;
}

export const AUTO_LOGOUT_OPTIONS = [0, 5, 15, 30, 60] as const;
export const DEFAULT_AUTO_LOGOUT_MINS = 30;
export const USERNAME_MIN_LEN = 4;
export const USERNAME_MAX_LEN = 16;

export function sanitizeUsernameInput(raw: string): string {
    return raw
        .toLowerCase()
        .replace(/[^a-z0-9_-]/g, "")
        .slice(0, USERNAME_MAX_LEN);
}

export interface PasswordStrength {
    minLen: boolean;
    hasUpper: boolean;
    hasLower: boolean;
    hasDigit: boolean;
    hasSpecial: boolean;
    allValid: boolean;
}

export function evaluatePasswordStrength(pw: string): PasswordStrength {
    const minLen = pw.length >= 8;
    const hasUpper = /[A-Z]/.test(pw);
    const hasLower = /[a-z]/.test(pw);
    const hasDigit = /[0-9]/.test(pw);
    const hasSpecial = /[^A-Za-z0-9\s]/.test(pw);
    return {
        minLen,
        hasUpper,
        hasLower,
        hasDigit,
        hasSpecial,
        allValid: minLen && hasUpper && hasLower && hasDigit && hasSpecial,
    };
}

export const MAX_CATEGORIES = 20;
export const MIN_ASSET_NAME_LEN = 4;
export const MAX_ASSET_NAME_LEN = 128;
/** Mirrors `MAX_DURATION_SECS` in shared/domain.rs (3 hours). */
export const MAX_DURATION_SECS = 10800;
export const PLAYLIST_COVER_MAX_BYTES = 5 * 1024 * 1024;
export const PLAYLIST_COVER_MIN_DIM = 256;
export const PLAYLIST_COVER_MAX_DIM = 4096;
export const PLAYLIST_COVER_MAX_ASPECT_RATIO = 1.5;

const _coverUploads = new Map<number, number>();

/** Call after uploading a cover, so that `vaultCoverUrl` stops pointing at the previous image. */
export function markCoverChanged(vaultId: number): void {
    _coverUploads.set(vaultId, (_coverUploads.get(vaultId) ?? 0) + 1);
}

export function vaultCoverUrl(vault: VaultFolder): string | null {
    if (!vault.cover_image_path) return null;
    const v = encodeURIComponent(vault.updated_at || vault.cover_image_path);
    // `updated_at` only has minute precision: two uploads in the same minute look the same.
    return `/vault-cover/${vault.id}?v=${v}&n=${_coverUploads.get(vault.id) ?? 0}`;
}

/** Why `file` cannot be a playlist cover, or `null` when it can. */
export async function validateCoverImageFile(lang: Lang, file: File): Promise<string | null> {
    const allowed = ["image/png", "image/jpeg", "image/webp"];
    if (!allowed.includes(file.type)) return t(lang, "cover.type");
    if (file.size > PLAYLIST_COVER_MAX_BYTES) {
        return t(lang, "cover.too_heavy").replace("{size}", formatBytes(file.size, lang));
    }
    return new Promise((resolve) => {
        const url = URL.createObjectURL(file);
        const img = new Image();
        img.onload = () => {
            URL.revokeObjectURL(url);
            const w = img.naturalWidth;
            const h = img.naturalHeight;
            const refuse = (key: string) => resolve(t(lang, key).replace("{size}", `${w}×${h}`));
            if (w < PLAYLIST_COVER_MIN_DIM || h < PLAYLIST_COVER_MIN_DIM) {
                refuse("cover.too_small");
            } else if (w > PLAYLIST_COVER_MAX_DIM || h > PLAYLIST_COVER_MAX_DIM) {
                refuse("cover.too_large");
            } else if (Math.max(w, h) / Math.min(w, h) > PLAYLIST_COVER_MAX_ASPECT_RATIO + 0.001) {
                refuse("cover.not_square");
            } else {
                resolve(null);
            }
        };
        img.onerror = () => {
            URL.revokeObjectURL(url);
            resolve(t(lang, "cover.unreadable"));
        };
        img.src = url;
    });
}

export interface RemotePreviewInfo {
    title: string;
    duration_secs: number;
    width: number;
    height: number;
    thumbnail_url: string;
    uploader: string;
    available_qualities?: VideoQualityOption[];
    subtitles?: SubtitleTrack[];
}

export interface SharedProps {
    auth: {
        username: string;
        is_admin: boolean;
        /** Signed in with the public password that versions before 0.17 came with. */
        default_password?: boolean;
    } | null;
    /** `false` in a build with accounts turned off, which has no password or codes to change. */
    accounts_enabled: boolean;
    app_version?: string;
    build_tag: string;
    build_display: string;
    tools: ToolsStatus;
    prefs?: AppPrefs;
    accent_swatches: AccentSwatch[];
    flash?: {
        success?: string;
        error?: string;
    };
}

export const PLAYBACK_SPEEDS = [0.5, 1, 1.25, 1.5, 2] as const;

// Top-right floating Toast Notification bus (Task 1)
export type ToastKind = "success" | "error" | "warning";
export interface ToastAction {
    label: string;
    href: string;
}

export interface ToastItem {
    id: number;
    kind: ToastKind;
    message: string;
    action?: ToastAction;
}

let _nextToastId = 1;
let _toasts: ToastItem[] = [];
const _toastListeners = new Set<(items: ToastItem[]) => void>();

function emitToasts() {
    const snap = [..._toasts];
    _toastListeners.forEach((fn) => fn(snap));
}

export function pushToast(kind: ToastKind, message: string, action?: ToastAction): void {
    const id = _nextToastId++;
    _toasts = [..._toasts, { id, kind, message, action }];
    emitToasts();
    // A toast with an explicit action stays until closed; error/warning toasts stay longer so
    // the user has time to read the message or click "Report".
    if (!action) {
        const durationMs = kind === "success" ? 4500 : 10_000;
        setTimeout(() => dismissToast(id), durationMs);
    }
}

export function dismissToast(id: number): void {
    _toasts = _toasts.filter((t) => t.id !== id);
    emitToasts();
}

export function subscribeToasts(fn: (items: ToastItem[]) => void): () => void {
    _toastListeners.add(fn);
    fn([..._toasts]);
    return () => {
        _toastListeners.delete(fn);
    };
}

// Session-only deletion guard (starts false on every page load, sign-out and visit to the login page).
let _sessionDeleteEnabled = false;
const _sessionDeleteListeners = new Set<(enabled: boolean) => void>();

export function getSessionDeleteEnabled(): boolean {
    return _sessionDeleteEnabled;
}

export function setSessionDeleteEnabled(next: boolean): void {
    _sessionDeleteEnabled = next;
    _sessionDeleteListeners.forEach((fn) => fn(next));
}

export function subscribeSessionDelete(fn: (enabled: boolean) => void): () => void {
    _sessionDeleteListeners.add(fn);
    return () => {
        _sessionDeleteListeners.delete(fn);
    };
}

export function sanitizeFilename(raw: string, fallback = "meme"): string {
    const cleaned = raw
        .trim()
        .replace(/\.(mp4|mkv|webm|mov|mp3|m4a|aac|flac|wav|ogg|opus)$/i, "")
        .replace(/[^a-zA-Z0-9_\-\s.]/g, "_")
        .replace(/\s+/g, "_")
        .replace(/_+/g, "_")
        .replace(/^[._]+|[._]+$/g, "");
    return cleaned.slice(0, MAX_ASSET_NAME_LEN) || fallback;
}

export function sanitizeCategoryInput(raw: string): string {
    return raw
        .normalize("NFD")
        .replace(/[\u0300-\u036f]/g, "")
        .toUpperCase()
        .replace(/[^A-Z0-9 ]+/g, "")
        .replace(/\s{2,}/g, " ")
        .slice(0, 48);
}

export function sanitizeVaultFolderName(raw: string): string {
    return raw
        .normalize("NFD")
        .replace(/[\u0300-\u036f]/g, "")
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, "_")
        .replace(/_+/g, "_")
        .replace(/^_+|_+$/g, "");
}

const NUMBER_LOCALES: Record<Lang, string> = { en: "en-US", pt: "pt-BR", es: "es-ES" };

/** A size with one decimal, written as numbers are in the language. */
export function formatBytes(bytes: number, lang: Lang): string {
    const units = ["B", "KB", "MB", "GB"];
    let value = Math.max(0, bytes);
    let unit = 0;
    while (value >= 1024 && unit < units.length - 1) {
        value /= 1024;
        unit += 1;
    }
    const digits = unit === 0 ? 0 : 1;
    const text = new Intl.NumberFormat(NUMBER_LOCALES[lang], {
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    }).format(value);
    return `${text} ${units[unit]}`;
}

/** Mirrors `split_part_stem` in shared/domain.rs. */
export function splitPartStem(base: string, index: number, total: number): string {
    const width = Math.max(2, String(total).length);
    return `${base}_parte${String(index).padStart(width, "0")}`;
}

export function formatDuration(secs: number): string {
    if (!Number.isFinite(secs) || secs <= 0) return "00:00";
    const total = Math.round(secs);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    const pad = (n: number) => String(n).padStart(2, "0");
    return h > 0 ? `${pad(h)}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}

/** Like `formatDuration`, but exact to the millisecond, for times that go back to the server. */
export function formatTimestamp(secs: number): string {
    const totalMs = Number.isFinite(secs) ? Math.max(0, Math.round(secs * 1000)) : 0;
    const whole = Math.floor(totalMs / 1000);
    const fraction = String(totalMs % 1000)
        .padStart(3, "0")
        .replace(/0+$/, "");
    const pad = (n: number) => String(n).padStart(2, "0");
    const minutes = `${pad(Math.floor((whole % 3600) / 60))}:${pad(whole % 60)}`;
    const clock = whole >= 3600 ? `${pad(Math.floor(whole / 3600))}:${minutes}` : minutes;
    return fraction ? `${clock}.${fraction}` : clock;
}
