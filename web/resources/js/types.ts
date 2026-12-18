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
    asset_count: number;
    size_bytes: number;
    created_at: string;
    updated_at: string;
}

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
    created_at: string;
    updated_at: string;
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

export interface AppPrefs {
    theme: string;
    lang: string;
    side_min: boolean;
    zoom_pct: number;
    fullscreen: boolean;
    auto_upgrade: boolean;
    yt_dlp_path: string;
    ffmpeg_path: string;
    ffprobe_path: string;
    yt_dlp_cookies_browser?: string;
    yt_dlp_cookies_file?: string;
    default_vault_root: string;
    server_url: string;
}

export const MAX_CATEGORIES = 20;
export const MIN_ASSET_NAME_LEN = 4;
export const MAX_ASSET_NAME_LEN = 128;

export interface RemotePreviewInfo {
    title: string;
    duration_secs: number;
    width: number;
    height: number;
    thumbnail_url: string;
    uploader: string;
}

export interface SharedProps {
    auth: {
        username: string;
        is_admin: boolean;
    } | null;
    app_version?: string;
    build_tag: string;
    build_display: string;
    tools: ToolsStatus;
    prefs?: AppPrefs;
    total_size_bytes: number;
    flash?: {
        success?: string;
        error?: string;
    };
}

export const PLAYBACK_SPEEDS = [0.5, 1, 1.25, 1.5, 2] as const;

// Top-right floating Toast Notification bus (Task 1)
export type ToastKind = "success" | "error" | "warning";
export interface ToastItem {
    id: number;
    kind: ToastKind;
    message: string;
}

let _nextToastId = 1;
let _toasts: ToastItem[] = [];
const _toastListeners = new Set<(items: ToastItem[]) => void>();

function emitToasts() {
    const snap = [..._toasts];
    _toastListeners.forEach((fn) => fn(snap));
}

export function pushToast(kind: ToastKind, message: string): void {
    const id = _nextToastId++;
    _toasts = [..._toasts, { id, kind, message }];
    emitToasts();
    setTimeout(() => dismissToast(id), 4500);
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

// Session-only deletion guard (always starts false on every new session / page reload).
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
        .replace(/\.(mp4|mp3)$/i, "")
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

export function formatBytes(bytes: number): string {
    const kb = 1024;
    const mb = kb * 1024;
    const gb = mb * 1024;
    if (bytes >= gb) return `${(bytes / gb).toFixed(2)} GB`;
    if (bytes >= mb) return `${(bytes / mb).toFixed(2)} MB`;
    if (bytes >= kb) return `${(bytes / kb).toFixed(1)} KB`;
    return `${bytes} B`;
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
