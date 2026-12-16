import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { Timer, Upload, Play, HardDrive, Clock, Calendar, Loader2 } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import {
    Category,
    MediaAsset,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    pushToast,
    sanitizeFilename,
} from "../types";
import { normalizeLang, t } from "../i18n";

interface Split60Props {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

export default function Split60({ vaults, assets, categories }: Split60Props) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const eligibleVaultVideos = useMemo(
        () => assets.filter((a) => a.format.toLowerCase() === "mp4"),
        [assets]
    );

    const [sourceMode, setSourceMode] = useState<"upload" | "vault">(
        eligibleVaultVideos.length > 0 ? "vault" : "upload"
    );
    const [selectedAssetId, setSelectedAssetId] = useState<number>(
        eligibleVaultVideos[0]?.id ?? 0
    );
    const [uploadedFile, setUploadedFile] = useState<File | null>(null);
    const [localPreviewUrl, setLocalPreviewUrl] = useState<string | null>(null);
    const [localDuration, setLocalDuration] = useState(0);
    const [localDims, setLocalDims] = useState({ width: 0, height: 0 });

    const [baseName, setBaseName] = useState("");
    const [targetVaultId, setTargetVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);

    const [splitting, setSplitting] = useState(false);
    const [generatedClips, setGeneratedClips] = useState<MediaAsset[]>([]);
    const [activeClip, setActiveClip] = useState<MediaAsset | null>(null);

    const selectedAsset = useMemo(
        () => eligibleVaultVideos.find((a) => a.id === selectedAssetId) ?? null,
        [eligibleVaultVideos, selectedAssetId]
    );
    const selectedVault = useMemo(
        () => vaults.find((v) => v.id === targetVaultId) ?? vaults[0] ?? null,
        [vaults, targetVaultId]
    );

    const activeDuration =
        sourceMode === "upload" ? localDuration : selectedAsset?.duration_secs ?? 0;
    const activeName =
        sourceMode === "upload"
            ? uploadedFile?.name ?? "No video selected"
            : selectedAsset?.file_name ?? "No video selected";

    const previewPrefix = sanitizeFilename(
        baseName.trim() || selectedAsset?.title || "reels_clip",
        "reels_clip"
    );

    const plannedParts = useMemo(() => {
        if (activeDuration <= 60 || activeDuration > 600) return [];
        const parts: { index: number; start: number; end: number; dur: number }[] = [];
        let cursor = 0;
        let idx = 1;
        while (cursor < activeDuration - 0.05) {
            const end = Math.min(cursor + 60, activeDuration);
            parts.push({ index: idx++, start: cursor, end, dur: end - cursor });
            cursor = end;
        }
        return parts;
    }, [activeDuration]);

    const handleFileChange = (file: File | null) => {
        if (localPreviewUrl) URL.revokeObjectURL(localPreviewUrl);
        setUploadedFile(file);
        setGeneratedClips([]);
        setActiveClip(null);
        if (file) {
            setLocalPreviewUrl(URL.createObjectURL(file));
            setBaseName(file.name.replace(/\.[^.]+$/, ""));
        } else {
            setLocalPreviewUrl(null);
            setLocalDuration(0);
        }
    };

    const runSplit = async () => {
        setSplitting(true);
        setGeneratedClips([]);

        try {
            let resp: Response;
            if (sourceMode === "upload") {
                if (!uploadedFile) {
                    pushToast("warning", "Upload a video > 1 min (max 10 min) first.");
                    setSplitting(false);
                    return;
                }
                const form = new FormData();
                form.append("video", uploadedFile);
                form.append("base_name", baseName);
                form.append("vault_id", String(targetVaultId));
                if (categoryId) form.append("category_id", String(categoryId));
                resp = await fetch("/api/v1/split-60s/upload", {
                    method: "POST",
                    body: form,
                });
            } else {
                if (!selectedAsset) {
                    pushToast("warning", "Select a Vault video first.");
                    setSplitting(false);
                    return;
                }
                resp = await fetch("/api/v1/split-60s", {
                    method: "POST",
                    headers: { "Content-Type": "application/json" },
                    body: JSON.stringify({
                        asset_id: selectedAsset.id,
                        base_name: baseName || selectedAsset.title,
                        vault_id: targetVaultId,
                        category_id: categoryId || null,
                    }),
                });
            }

            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "60s split failed.");
            } else {
                const clips: MediaAsset[] = data.assets || [];
                setGeneratedClips(clips);
                setActiveClip(clips[0] ?? null);
                pushToast("success", `${clips.length} clips of 60s saved to Vault!`);
                router.reload({ only: ["assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            pushToast("error", "Network error splitting video.");
        } finally {
            setSplitting(false);
        }
    };

    const handleSplit = async (e: React.FormEvent) => {
        e.preventDefault();
        await runSplit();
    };

    const splitLabel = splitting
        ? "Splitting into 60s clips..."
        : plannedParts.length > 0
          ? `Split Into ${plannedParts.length} Reels`
          : t(lang, "split.run");

    const headerActions = (
        <button
            type="button"
            disabled={splitting || activeDuration > 600}
            onClick={() => void runSplit()}
            className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white shadow-md transition hover:bg-indigo-500 disabled:opacity-50"
        >
            {splitting ? (
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
                <Timer className="h-3.5 w-3.5" />
            )}
            {splitLabel}
        </button>
    );

    return (
        <AppLayout
            active="split60"
            title="60 Seconds Reels Splitter"
            subtitle={t(lang, "sub.split60")}
            headerActions={headerActions}
        >
            <div className="grid gap-5 xl:grid-cols-12">
                {/* Left Column: Numbered 60-Second Planned Parts & Generated Results */}
                <div className="space-y-5 xl:col-span-7">
                    <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
                        <div className="flex flex-wrap items-baseline justify-between gap-2 pb-1">
                            <h3 className="font-mono text-sm font-bold text-white">
                                {activeName}
                                {activeDuration > 0 ? ` · ${formatDuration(activeDuration)}` : ""}
                            </h3>
                            <span className="font-mono text-xs text-slate-400">
                                {plannedParts.length > 0
                                    ? `${plannedParts.length} parts · exports/${selectedVault?.name ?? "vault"}/video/`
                                    : "Requires duration > 1 min and <= 10 min"}
                            </span>
                        </div>

                        {plannedParts.length === 0 ? (
                            <div className="rounded-xl border border-slate-800 bg-slate-950 p-4 text-xs text-slate-400">
                                {activeDuration > 600
                                    ? "This video exceeds the strict 10-minute (600s) ceiling."
                                    : activeDuration > 0 && activeDuration <= 60
                                      ? "This video is already 60 seconds or shorter and does not need splitting."
                                      : "Select a Vault video or upload a local file between 1 and 10 minutes on the right to preview all 60-second parts."}
                            </div>
                        ) : (
                            <div className="space-y-2.5">
                                {plannedParts.map((part) => (
                                    <div
                                        key={part.index}
                                        className="flex items-center justify-between gap-3 rounded-xl border border-slate-800 bg-slate-950 px-3.5 py-3"
                                    >
                                        <div className="flex min-w-0 items-center gap-3">
                                            <span className="inline-flex h-8 min-w-11 shrink-0 items-center justify-center rounded-lg bg-indigo-600 px-2 font-mono text-xs font-bold text-white">
                                                {part.index}/{plannedParts.length}
                                            </span>
                                            <div className="min-w-0">
                                                <div className="truncate font-mono text-xs font-semibold text-white">
                                                    {previewPrefix}_parte
                                                    {String(part.index).padStart(2, "0")}.mp4
                                                </div>
                                                <div className="mt-0.5 font-mono text-[11px] text-slate-400">
                                                    {formatDuration(part.start)} &rarr;{" "}
                                                    {formatDuration(part.end)} ·{" "}
                                                    {Math.round(part.dur)}s
                                                </div>
                                            </div>
                                        </div>
                                        <span className="shrink-0 font-mono text-xs font-semibold text-slate-300">
                                            {Math.round(part.dur)}s
                                        </span>
                                    </div>
                                ))}
                            </div>
                        )}
                    </div>

                    {generatedClips.length > 0 && (
                        <div className="space-y-2.5 rounded-2xl border border-slate-700 bg-slate-900/70 p-5">
                            <div className="text-sm font-bold text-white">
                                {generatedClips.length} parts saved to Vault
                            </div>
                            {generatedClips.map((clip) => (
                                <button
                                    key={clip.id}
                                    type="button"
                                    onClick={() => setActiveClip(clip)}
                                    className={`flex w-full items-center justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-left text-xs transition ${
                                        activeClip?.id === clip.id
                                            ? "border-indigo-500 bg-indigo-600 text-white"
                                            : "border-slate-800 bg-slate-950 hover:border-slate-700"
                                    }`}
                                >
                                    <span className="truncate font-mono font-semibold">
                                        {clip.file_name}
                                    </span>
                                    <span className="flex shrink-0 items-center gap-2 opacity-80">
                                        <Clock className="h-3 w-3" />
                                        {formatDuration(clip.duration_secs)}
                                        <HardDrive className="h-3 w-3" />
                                        {formatBytes(clip.size_bytes)}
                                        <Calendar className="h-3 w-3" />
                                        {clip.created_at}
                                        <Play className="h-3.5 w-3.5" />
                                    </span>
                                </button>
                            ))}
                        </div>
                    )}
                </div>

                {/* Right Sticky Inspector: Clip Picker + Live Preview + Output Settings */}
                <div className="xl:col-span-5">
                    <form
                        onSubmit={handleSplit}
                        className="sticky top-24 space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5"
                    >
                        <div className="grid grid-cols-2 gap-2">
                            <button
                                type="button"
                                onClick={() => setSourceMode("vault")}
                                className={`rounded-xl border py-2 text-xs font-semibold transition ${
                                    sourceMode === "vault"
                                        ? "border-indigo-500 bg-indigo-600 text-white"
                                        : "border-slate-700 bg-slate-950 text-slate-300"
                                }`}
                            >
                                From Vault
                            </button>
                            <button
                                type="button"
                                onClick={() => setSourceMode("upload")}
                                className={`inline-flex items-center justify-center gap-1.5 rounded-xl border py-2 text-xs font-semibold transition ${
                                    sourceMode === "upload"
                                        ? "border-indigo-500 bg-indigo-600 text-white"
                                        : "border-slate-700 bg-slate-950 text-slate-300"
                                }`}
                            >
                                <Upload className="h-3.5 w-3.5" />
                                Upload Video
                            </button>
                        </div>

                        {sourceMode === "upload" ? (
                            <div>
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    Eligible Video (&gt; 1 min and &lt;= 10 min)
                                </label>
                                <input
                                    type="file"
                                    accept="video/*"
                                    onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
                                    className="block w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-200 file:mr-3 file:rounded-lg file:border-0 file:bg-indigo-600 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-white"
                                />
                            </div>
                        ) : (
                            <div>
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    Eligible Video (&gt; 1 min and &lt;= 10 min)
                                </label>
                                <select
                                    value={selectedAssetId}
                                    onChange={(e) => {
                                        setSelectedAssetId(Number(e.target.value));
                                        setGeneratedClips([]);
                                        setActiveClip(null);
                                    }}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 font-mono text-xs text-white"
                                >
                                    {eligibleVaultVideos.length === 0 && (
                                        <option value={0}>No videos yet</option>
                                    )}
                                    {eligibleVaultVideos.map((a) => (
                                        <option key={a.id} value={a.id}>
                                            {a.file_name} ({formatDuration(a.duration_secs)})
                                        </option>
                                    ))}
                                </select>
                            </div>
                        )}

                        {activeClip ? (
                            <MediaPreview asset={activeClip} />
                        ) : (
                            <MediaPreview
                                asset={sourceMode === "vault" ? selectedAsset : null}
                                localUrl={sourceMode === "upload" ? localPreviewUrl : null}
                                localName={uploadedFile?.name}
                                localSizeBytes={uploadedFile?.size}
                                localDuration={localDuration}
                                localWidth={localDims.width}
                                localHeight={localDims.height}
                                onMetadataLoaded={(meta) => {
                                    setLocalDuration(meta.duration);
                                    setLocalDims({ width: meta.width, height: meta.height });
                                }}
                            />
                        )}

                        <div>
                            <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                Output Prefix
                            </label>
                            <input
                                type="text"
                                value={baseName}
                                title="Base prefix used to name generated clips"
                                onChange={(e) => setBaseName(e.target.value)}
                                placeholder="podcast_best_moments"
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 font-mono text-xs text-white"
                            />
                        </div>

                        <div className="grid grid-cols-2 gap-2.5">
                            <div>
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    {t(lang, "dl.vault_label")}
                                </label>
                                <select
                                    value={targetVaultId}
                                    onChange={(e) => setTargetVaultId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-2.5 py-2 font-mono text-xs text-white"
                                >
                                    {vaults.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            {v.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    Category
                                </label>
                                <select
                                    value={categoryId}
                                    onChange={(e) => setCategoryId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-2.5 py-2 text-xs text-white"
                                >
                                    {categories.map((cat) => (
                                        <option key={cat.id} value={cat.id}>
                                            {cat.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>

                        {splitting && (
                            <div className="flex items-center gap-2.5 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-xs font-semibold text-white">
                                <Loader2 className="h-4 w-4 shrink-0 animate-spin" />
                                <span>Splitting into 60-second clips with FFmpeg...</span>
                            </div>
                        )}

                        <button
                            type="submit"
                            disabled={splitting || activeDuration > 600}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-3 text-sm font-bold text-white shadow-lg transition hover:bg-indigo-500 disabled:opacity-50"
                        >
                            {splitting ? (
                                <Loader2 className="h-4 w-4 animate-spin" />
                            ) : (
                                <Timer className="h-4 w-4" />
                            )}
                            {splitLabel}
                        </button>
                    </form>
                </div>
            </div>
        </AppLayout>
    );
}
