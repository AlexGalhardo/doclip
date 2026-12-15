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

export interface ToolsStatus {
    yt_dlp: string | null;
    ffmpeg: string | null;
    ffprobe: string | null;
}

export interface SharedProps {
    auth: {
        username: string;
        is_admin: boolean;
    } | null;
    build_tag: string;
    build_display: string;
    tools: ToolsStatus;
    total_size_bytes: number;
    flash?: {
        success?: string;
        error?: string;
    };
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
