import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { Play, RefreshCw } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview, SeekRequest } from "../components/MediaPreview";
import { pathOf } from "../playerQueue";
import { closeIfSource, sessionAssetOn } from "../playerSession";
import {
    HISTORY_FILTERS,
    SPLIT_CHUNK_SECS,
    dayKey,
    historyKindKey,
    matchesHistory,
} from "../studio";
import {
    HistoryEntry,
    MediaAsset,
    SharedProps,
    formatBytes,
    formatDuration,
    pushToast,
} from "../types";
import { Lang, normalizeLang, t } from "../i18n";
import { apiFetch } from "../api";

interface HistoryPageProps {
    entries: HistoryEntry[];
    assets?: MediaAsset[];
}

const PLATFORMS: Record<string, string> = {
    youtube: "YouTube",
    x: "X.com",
    reddit: "Reddit",
    instagram: "Instagram",
    tiktok: "TikTok",
};

const SECONDARY =
    "rounded-md border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-800 disabled:opacity-50";

function splitTimestamp(createdAt: string): [string, string] {
    const [date, time = ""] = createdAt.split(" ");
    return [date, time];
}

function dayLabel(lang: Lang, date: string): string {
    const key = dayKey(date, new Date());
    return key ? t(lang, key) : date;
}

export default function History({ entries, assets = [] }: HistoryPageProps) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);
    const assetById = useMemo(() => new Map(assets.map((asset) => [asset.id, asset])), [assets]);
    const liveAsset = (entry: HistoryEntry): MediaAsset | null =>
        entry.asset_exists && entry.asset_id != null
            ? (assetById.get(entry.asset_id) ?? null)
            : null;

    const [filter, setFilter] = useState("all");
    const [query, setQuery] = useState("");
    // The entry of the media already playing here, or else the newest one still on disk.
    const [selectedId, setSelectedId] = useState<number | null>(() => {
        const playing = sessionAssetOn(assets, pathOf(url));
        const match = entries.find((entry) => {
            const asset = liveAsset(entry);
            return asset !== null && (!playing || asset.id === playing.id);
        });
        return match?.id ?? null;
    });
    const [seekRequest, setSeekRequest] = useState<SeekRequest | null>(null);
    const [extracting, setExtracting] = useState(false);

    const days = useMemo(() => {
        const groups: { date: string; items: HistoryEntry[] }[] = [];
        for (const entry of entries) {
            if (!matchesHistory(entry, filter, query)) continue;
            const [date] = splitTimestamp(entry.created_at);
            const last = groups[groups.length - 1];
            if (last?.date === date) last.items.push(entry);
            else groups.push({ date, items: [entry] });
        }
        return groups;
    }, [entries, filter, query]);

    const selected = entries.find((entry) => entry.id === selectedId) ?? null;
    const selectedAsset = selected ? liveAsset(selected) : null;

    const play = (entry: HistoryEntry, asset: MediaAsset) => {
        setSelectedId(entry.id);
        setSeekRequest({
            time: 0,
            autoPlay: true,
            src: `/media/${asset.id}`,
            nonce: Date.now() + Math.random(),
        });
    };

    const copyLink = async (link: string) => {
        try {
            await navigator.clipboard.writeText(link);
            pushToast("success", t(lang, "history.link_copied"));
        } catch {
            pushToast("warning", "Clipboard unavailable in this browser context.");
        }
    };

    const extractMp3 = async (asset: MediaAsset) => {
        setExtracting(true);
        try {
            const resp = await apiFetch(`/api/v1/assets/${asset.id}/extract-mp3`, {
                method: "POST",
            });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Failed to extract MP3 audio.");
            } else {
                pushToast("success", `MP3: ${data.asset?.file_name ?? asset.title}`);
                router.reload({ only: ["entries", "assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            pushToast("error", "Network error extracting MP3.");
        } finally {
            setExtracting(false);
        }
    };

    const openInFolder = (asset: MediaAsset) =>
        router.visit(`/vault?vault_id=${asset.vault_id}&asset_id=${asset.id}`);
    const edit = (asset: MediaAsset) => router.visit(`/edit-video?asset_id=${asset.id}`);
    const split = (asset: MediaAsset) => router.visit(`/split-60s?asset_id=${asset.id}`);

    const meta = (entry: HistoryEntry, asset: MediaAsset | null): string => {
        const kind = t(lang, historyKindKey(entry.action));
        if (!asset) return `${kind} · ${entry.details}`;
        const platform =
            entry.action === "download_completed" ? PLATFORMS[asset.platform] : undefined;
        return [
            kind,
            platform,
            asset.vault_name,
            formatBytes(asset.size_bytes),
            formatDuration(asset.duration_secs),
        ]
            .filter(Boolean)
            .join(" · ");
    };

    const renderPreview = () => {
        if (!selected) {
            return <p className="text-sm text-slate-400">{t(lang, "history.pick_preview")}</p>;
        }
        const [date, time] = splitTimestamp(selected.created_at);
        const audio = selectedAsset?.format.toLowerCase() === "mp3";
        const shortSide = selectedAsset
            ? Math.min(selectedAsset.width, selectedAsset.height)
            : 0;
        return (
            <>
                {selectedAsset && (
                    <MediaPreview
                        asset={selectedAsset}
                        queue={assets}
                        seekRequest={seekRequest}
                    />
                )}
                <div className="space-y-1">
                    <div className="truncate text-base font-bold text-white">{selected.title}</div>
                    {selectedAsset && (
                        <p className="text-xs text-slate-400">
                            {[
                                `${selectedAsset.vault_name} / ${audio ? "audio" : "video"}`,
                                shortSide > 0 ? `${shortSide}p` : "",
                                formatBytes(selectedAsset.size_bytes),
                                formatDuration(selectedAsset.duration_secs),
                            ]
                                .filter(Boolean)
                                .join(" · ")}
                        </p>
                    )}
                    <p className="text-xs text-slate-400">
                        {t(lang, historyKindKey(selected.action))} · {dayLabel(lang, date)} {time}
                        {selectedAsset && PLATFORMS[selectedAsset.platform]
                            ? ` · ${PLATFORMS[selectedAsset.platform]}`
                            : ""}
                    </p>
                    {selected.source_url && (
                        <p title={selected.source_url} className="truncate text-xs text-slate-400">
                            {selected.source_url}
                        </p>
                    )}
                </div>

                {selectedAsset ? (
                    <div className="space-y-2">
                        {!audio && (
                            <>
                                <button
                                    type="button"
                                    onClick={() => edit(selectedAsset)}
                                    className="accent-solid w-full rounded-md px-4 py-2.5 text-sm font-bold"
                                >
                                    {t(lang, "history.edit_this")}
                                </button>
                                <button
                                    type="button"
                                    disabled={selectedAsset.duration_secs <= SPLIT_CHUNK_SECS}
                                    onClick={() => split(selectedAsset)}
                                    className={`${SECONDARY} w-full`}
                                >
                                    {t(lang, "history.split_this")}
                                </button>
                                <button
                                    type="button"
                                    disabled={extracting}
                                    onClick={() => void extractMp3(selectedAsset)}
                                    className={`${SECONDARY} w-full`}
                                >
                                    {extracting ? "..." : t(lang, "history.extract_mp3")}
                                </button>
                            </>
                        )}
                        <button
                            type="button"
                            onClick={() => openInFolder(selectedAsset)}
                            className={`${SECONDARY} w-full`}
                        >
                            {t(lang, "btn.view_in_folder")}
                        </button>
                    </div>
                ) : (
                    <p className="text-sm text-slate-400">{t(lang, "history.gone")}</p>
                )}
                <button
                    type="button"
                    onClick={() => {
                        if (selectedAsset) closeIfSource(`/media/${selectedAsset.id}`);
                        setSelectedId(null);
                    }}
                    className={`${SECONDARY} w-full`}
                >
                    {t(lang, "btn.close")}
                </button>
            </>
        );
    };

    return (
        <AppLayout
            active="history"
            title={t(lang, "nav.history")}
            subtitle={t(lang, "history.intro")}
        >
            <div className="studio @container">
                <div className="grid items-start gap-4 @2xl:grid-cols-[minmax(11rem,14rem)_minmax(0,1fr)] @6xl:grid-cols-[minmax(12rem,16rem)_minmax(0,1fr)_minmax(18rem,27rem)]">
                    <div className="space-y-2.5 rounded-md border border-slate-800 bg-slate-900/70 p-3 @2xl:sticky @2xl:top-24 @2xl:row-span-2 @6xl:row-span-1">
                        <h2 className="text-base font-bold text-white">
                            {t(lang, "history.filter_title")}
                        </h2>
                        <div className="space-y-0.5">
                            {HISTORY_FILTERS.map((item) => (
                                <button
                                    key={item.code}
                                    type="button"
                                    aria-pressed={filter === item.code}
                                    onClick={() => setFilter(item.code)}
                                    className={`flex w-full items-center justify-between gap-2 rounded-md border px-2.5 py-1.5 text-left text-sm ${
                                        filter === item.code
                                            ? "accent-soft accent-text"
                                            : "border-transparent hover:bg-slate-800/60"
                                    }`}
                                >
                                    <span className="truncate">{t(lang, item.label)}</span>
                                    <span className="text-xs text-slate-400">
                                        {
                                            entries.filter((e) =>
                                                matchesHistory(e, item.code, "")
                                            ).length
                                        }
                                    </span>
                                </button>
                            ))}
                        </div>
                        <input
                            type="search"
                            value={query}
                            onChange={(e) => setQuery(e.target.value)}
                            placeholder={t(lang, "history.search")}
                            aria-label={t(lang, "history.search")}
                            className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                        />
                        <button
                            type="button"
                            onClick={() => router.reload({ only: ["entries", "assets"] })}
                            className={`${SECONDARY} inline-flex items-center gap-1.5`}
                        >
                            <RefreshCw className="h-3.5 w-3.5" />
                            {t(lang, "history.refresh")}
                        </button>
                    </div>

                    <div className="min-w-0 space-y-1.5 rounded-md border border-slate-800 bg-slate-900/70 p-3 @6xl:max-h-[calc(100vh-7.5rem)] @6xl:overflow-y-auto">
                        {days.length === 0 && (
                            <p className="p-6 text-sm text-slate-400">
                                {t(
                                    lang,
                                    entries.length === 0 ? "history.empty" : "history.no_match"
                                )}
                            </p>
                        )}
                        {days.map((day) => (
                            <div key={day.items[0].id} className="space-y-1.5">
                                <h3 className="px-1 pt-1 text-sm font-bold text-slate-400">
                                    {dayLabel(lang, day.date)}
                                </h3>
                                <ul className="space-y-1.5">
                                    {day.items.map((entry) => {
                                        const asset = liveAsset(entry);
                                        const audio = asset?.format.toLowerCase() === "mp3";
                                        const poster = asset?.thumbnail_path
                                            ? `/thumb/${asset.id}`
                                            : null;
                                        return (
                                            <li
                                                key={entry.id}
                                                className={`flex flex-wrap items-center gap-3 rounded-md border p-2 ${
                                                    selectedId === entry.id
                                                        ? "accent-soft"
                                                        : "border-transparent bg-slate-800/60"
                                                }`}
                                            >
                                                <button
                                                    type="button"
                                                    disabled={!asset}
                                                    onClick={() => asset && play(entry, asset)}
                                                    aria-label={`${t(lang, "btn.play")} ${entry.title}`}
                                                    className="relative flex aspect-video w-32 shrink-0 items-center justify-center overflow-hidden rounded bg-slate-800"
                                                >
                                                    {poster && (
                                                        <img
                                                            src={poster}
                                                            alt=""
                                                            loading="lazy"
                                                            className="absolute inset-0 h-full w-full object-cover"
                                                        />
                                                    )}
                                                    {asset && (
                                                        <Play className="relative h-6 w-6 fill-white text-white drop-shadow" />
                                                    )}
                                                </button>
                                                <button
                                                    type="button"
                                                    aria-pressed={selectedId === entry.id}
                                                    onClick={() => setSelectedId(entry.id)}
                                                    className="min-w-48 flex-1 text-left"
                                                >
                                                    <span className="block truncate text-sm font-bold text-white">
                                                        {entry.title}
                                                    </span>
                                                    <span className="block truncate text-xs text-slate-400">
                                                        {meta(entry, asset)}
                                                    </span>
                                                </button>
                                                <div className="flex flex-wrap gap-1.5">
                                                    {asset && (
                                                        <>
                                                            <button
                                                                type="button"
                                                                disabled={audio}
                                                                onClick={() => edit(asset)}
                                                                className="accent-solid rounded-md px-4 py-1.5 text-xs font-bold disabled:opacity-40"
                                                            >
                                                                {t(lang, "btn.edit")}
                                                            </button>
                                                            <button
                                                                type="button"
                                                                disabled={
                                                                    audio ||
                                                                    asset.duration_secs <=
                                                                        SPLIT_CHUNK_SECS
                                                                }
                                                                onClick={() => split(asset)}
                                                                className={SECONDARY}
                                                            >
                                                                {t(lang, "history.cut60")}
                                                            </button>
                                                            <button
                                                                type="button"
                                                                onClick={() => openInFolder(asset)}
                                                                className={SECONDARY}
                                                            >
                                                                {t(lang, "btn.open_folder")}
                                                            </button>
                                                        </>
                                                    )}
                                                    {entry.source_url && (
                                                        <button
                                                            type="button"
                                                            title={entry.source_url}
                                                            onClick={() =>
                                                                void copyLink(entry.source_url)
                                                            }
                                                            className={SECONDARY}
                                                        >
                                                            {t(lang, "btn.copy_link")}
                                                        </button>
                                                    )}
                                                </div>
                                            </li>
                                        );
                                    })}
                                </ul>
                            </div>
                        ))}
                    </div>

                    <div className="min-w-0 space-y-3 rounded-md border border-slate-800 bg-slate-900/70 p-4 @2xl:col-start-2 @6xl:col-start-3">
                        <h2 className="text-base font-bold text-white">
                            {t(lang, "vault.col_preview")}
                        </h2>
                        {renderPreview()}
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
