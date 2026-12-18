import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    History as HistoryIcon,
    RefreshCw,
    Calendar,
    Copy,
    Link2,
    Play,
    FolderOpen,
    X,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import { HistoryEntry, MediaAsset, SharedProps, pushToast } from "../types";
import { normalizeLang, t } from "../i18n";

interface HistoryPageProps {
    entries: HistoryEntry[];
    assets?: MediaAsset[];
}

const FILTERS: { code: string; label: string }[] = [
    { code: "all", label: "All" },
    { code: "download_completed", label: "Downloads" },
    { code: "video_edited", label: "Edits" },
    { code: "video_split_60s", label: "60s Splits" },
    { code: "audio_extracted_mp3", label: "MP3 Audio" },
    { code: "vault_created", label: "Folders" },
    { code: "category_created", label: "Categories" },
    { code: "asset_renamed", label: "Renames" },
    { code: "asset_moved", label: "Moves" },
    { code: "asset_deleted", label: "Deletions" },
];

export default function History({ entries, assets = [] }: HistoryPageProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);
    const [filter, setFilter] = useState("all");
    const [playingAsset, setPlayingAsset] = useState<MediaAsset | null>(null);

    const assetById = useMemo(() => {
        const map = new Map<number, MediaAsset>();
        for (const asset of assets) {
            map.set(asset.id, asset);
        }
        return map;
    }, [assets]);

    const filtered = useMemo(
        () => entries.filter((e) => filter === "all" || e.action === filter),
        [entries, filter]
    );

    const copyLink = async (link: string) => {
        try {
            await navigator.clipboard.writeText(link);
            pushToast("success", t(lang, "history.link_copied"));
        } catch {
            pushToast("warning", "Clipboard unavailable in this browser context.");
        }
    };

    return (
        <AppLayout
            active="history"
            title={t(lang, "nav.history")}
            subtitle={t(lang, "sub.history")}
        >
            <div className="space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-2 rounded-2xl border border-slate-800 bg-slate-900/60 p-3">
                    <div className="flex flex-wrap items-center gap-1.5">
                        {FILTERS.map((f) => (
                            <button
                                key={f.code}
                                type="button"
                                onClick={() => setFilter(f.code)}
                                className={`rounded-lg px-2.5 py-1.5 text-xs font-semibold transition ${
                                    filter === f.code
                                        ? "bg-indigo-600 text-white"
                                        : "border border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                                }`}
                            >
                                {f.label}
                            </button>
                        ))}
                    </div>
                    <button
                        type="button"
                        onClick={() => router.reload({ only: ["entries", "assets"] })}
                        className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-800"
                    >
                        <RefreshCw className="h-3.5 w-3.5" />
                        Refresh
                    </button>
                </div>

                {playingAsset && (
                    <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
                        <div className="flex items-center justify-between">
                            <span className="text-sm font-bold text-white">
                                {t(lang, "vault.col_preview")} · {playingAsset.file_name}
                            </span>
                            <button
                                type="button"
                                onClick={() => setPlayingAsset(null)}
                                className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-xs font-medium text-slate-300 hover:bg-slate-800"
                            >
                                <X className="h-3.5 w-3.5" />
                                {t(lang, "btn.close")}
                            </button>
                        </div>
                        <MediaPreview asset={playingAsset} />
                    </div>
                )}

                {filtered.length === 0 ? (
                    <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-slate-800 bg-slate-900/40 p-10 text-center text-slate-400">
                        <HistoryIcon className="mb-2 h-8 w-8 text-indigo-400/70" />
                        <p className="text-sm font-medium text-slate-300">
                            No activity recorded yet.
                        </p>
                        <p className="mt-1 text-xs text-slate-500">
                            Create a folder, download a video, edit, split 60s or extract MP3 audio
                            to see audit entries here.
                        </p>
                    </div>
                ) : (
                    <div className="space-y-2">
                        {filtered.map((entry) => {
                            const badgeClass = entry.action.includes("deleted")
                                ? "border-rose-500/50 text-rose-400 bg-rose-950/30"
                                : entry.action.includes("created") ||
                                    entry.action.includes("completed") ||
                                    entry.action.includes("extracted")
                                  ? "border-emerald-500/50 text-emerald-400 bg-emerald-950/30"
                                  : "border-indigo-500/50 text-indigo-300 bg-indigo-950/30";
                            const liveAsset =
                                entry.asset_exists && entry.asset_id != null
                                    ? (assetById.get(entry.asset_id) ?? null)
                                    : null;
                            const isPlaying =
                                liveAsset != null && playingAsset?.id === liveAsset.id;

                            return (
                                <div
                                    key={entry.id}
                                    className={`space-y-2 rounded-2xl border bg-slate-900/60 px-4 py-3 ${
                                        isPlaying ? "border-indigo-500" : "border-slate-800"
                                    }`}
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-3">
                                        <div className="min-w-0 flex-1 space-y-1">
                                            <div className="flex flex-wrap items-center gap-2">
                                                <span
                                                    className={`rounded-full border px-2 py-0.5 text-[11px] font-semibold ${badgeClass}`}
                                                >
                                                    {entry.action}
                                                </span>
                                                <span className="truncate text-sm font-semibold text-white">
                                                    {entry.title}
                                                </span>
                                            </div>
                                            {entry.details && (
                                                <p className="truncate text-xs text-slate-400">
                                                    {entry.details}
                                                </p>
                                            )}
                                        </div>

                                        <div className="flex flex-wrap items-center gap-2">
                                            {liveAsset && (
                                                <>
                                                    <button
                                                        type="button"
                                                        onClick={() => {
                                                            setPlayingAsset(liveAsset);
                                                            window.scrollTo({
                                                                top: 0,
                                                                behavior: "smooth",
                                                            });
                                                        }}
                                                        className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1 text-xs font-semibold transition ${
                                                            isPlaying
                                                                ? "bg-indigo-600 text-white"
                                                                : "border border-slate-700 bg-slate-950 text-slate-200 hover:bg-slate-800"
                                                        }`}
                                                    >
                                                        <Play className="h-3.5 w-3.5" />
                                                        {t(lang, "btn.play")}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            router.visit(
                                                                `/vault?vault_id=${liveAsset.vault_id}&asset_id=${liveAsset.id}`
                                                            )
                                                        }
                                                        className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-xs font-semibold text-slate-200 transition hover:bg-slate-800"
                                                    >
                                                        <FolderOpen className="h-3.5 w-3.5" />
                                                        {t(lang, "btn.view_in_folder")}
                                                    </button>
                                                </>
                                            )}
                                            <span className="inline-flex shrink-0 items-center gap-1 text-xs text-slate-400">
                                                <Calendar className="h-3.5 w-3.5" />
                                                {entry.created_at}
                                            </span>
                                        </div>
                                    </div>

                                    {entry.source_url && (
                                        <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950 px-3 py-1.5">
                                            <div className="flex min-w-0 flex-1 items-center gap-2">
                                                <Link2 className="h-3.5 w-3.5 shrink-0 text-slate-400" />
                                                <span
                                                    title={entry.source_url}
                                                    className="truncate font-mono text-xs text-slate-200"
                                                >
                                                    {entry.source_url}
                                                </span>
                                            </div>
                                            <button
                                                type="button"
                                                onClick={() => void copyLink(entry.source_url)}
                                                className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-xs font-medium text-slate-200 transition hover:bg-slate-800"
                                            >
                                                <Copy className="h-3 w-3" />
                                                {t(lang, "btn.copy_link")}
                                            </button>
                                        </div>
                                    )}
                                </div>
                            );
                        })}
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
