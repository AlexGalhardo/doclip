import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { Scissors, Upload, Crop, CheckCircle2, Loader2 } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { CropOverlay, MediaPreview } from "../components/MediaPreview";
import {
    Category,
    MediaAsset,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    pushToast,
} from "../types";
import { normalizeLang, t } from "../i18n";

interface EditVideoProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

export default function EditVideo({ vaults, assets, categories }: EditVideoProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const videoAssets = useMemo(
        () => assets.filter((a) => a.format.toLowerCase() === "mp4"),
        [assets]
    );

    const [sourceMode, setSourceMode] = useState<"vault" | "upload">("vault");
    const [selectedAssetId, setSelectedAssetId] = useState<number>(videoAssets[0]?.id ?? 0);
    const [uploadedFile, setUploadedFile] = useState<File | null>(null);
    const [localPreviewUrl, setLocalPreviewUrl] = useState<string | null>(null);
    const [localMeta, setLocalMeta] = useState({ duration: 0, width: 0, height: 0 });

    const [startTime, setStartTime] = useState("00:00");
    const [endTime, setEndTime] = useState("");
    // Task 9: Visual manual mouse-drag crop (NO numeric X/Y/W/H inputs!)
    const [cropRect, setCropRect] = useState<CropOverlay | null>(null);

    const [outputName, setOutputName] = useState("");
    const [targetVaultId, setTargetVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);
    const [processing, setProcessing] = useState(false);
    const [resultAsset, setResultAsset] = useState<MediaAsset | null>(null);

    const selectedAsset = useMemo(
        () => videoAssets.find((a) => a.id === selectedAssetId) ?? null,
        [videoAssets, selectedAssetId]
    );

    const activeWidth = sourceMode === "upload" ? localMeta.width : selectedAsset?.width ?? 0;
    const activeHeight = sourceMode === "upload" ? localMeta.height : selectedAsset?.height ?? 0;

    const applyPreset = (ratioW: number, ratioH: number) => {
        if (activeWidth <= 0 || activeHeight <= 0) {
            pushToast("warning", "Select a video first to apply a crop preset.");
            return;
        }
        let w = activeWidth;
        let h = Math.floor((w * ratioH) / ratioW);
        if (h > activeHeight) {
            h = activeHeight;
            w = Math.floor((h * ratioW) / ratioH);
        }
        w = Math.max(16, w - (w % 2));
        h = Math.max(16, h - (h % 2));
        setCropRect({
            x: Math.floor((activeWidth - w) / 2),
            y: Math.floor((activeHeight - h) / 2),
            width: w,
            height: h,
        });
    };

    const handleFileChange = (file: File | null) => {
        if (localPreviewUrl) URL.revokeObjectURL(localPreviewUrl);
        setUploadedFile(file);
        setResultAsset(null);
        setCropRect(null);
        if (file) {
            setLocalPreviewUrl(URL.createObjectURL(file));
            if (!outputName) {
                setOutputName(file.name.replace(/\.[^.]+$/, "") + "_edit");
            }
        } else {
            setLocalPreviewUrl(null);
        }
    };

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setProcessing(true);

        try {
            const enableCrop = cropRect !== null && cropRect.width >= 16 && cropRect.height >= 16;
            let resp: Response;
            if (sourceMode === "upload") {
                if (!uploadedFile) {
                    pushToast("warning", "Select a video file to edit.");
                    setProcessing(false);
                    return;
                }
                const form = new FormData();
                form.append("video", uploadedFile);
                form.append("start_time", startTime);
                form.append("end_time", endTime);
                form.append("enable_crop", enableCrop ? "1" : "0");
                form.append("crop_x", String(cropRect?.x ?? 0));
                form.append("crop_y", String(cropRect?.y ?? 0));
                form.append("crop_w", String(cropRect?.width ?? 0));
                form.append("crop_h", String(cropRect?.height ?? 0));
                form.append("output_name", outputName);
                form.append("vault_id", String(targetVaultId));
                if (categoryId) form.append("category_id", String(categoryId));
                resp = await fetch("/api/v1/edit-video/upload", {
                    method: "POST",
                    body: form,
                });
            } else {
                if (!selectedAsset) {
                    pushToast("warning", "Select a Vault video first.");
                    setProcessing(false);
                    return;
                }
                resp = await fetch("/api/v1/edit-video", {
                    method: "POST",
                    headers: { "Content-Type": "application/json" },
                    body: JSON.stringify({
                        asset_id: selectedAsset.id,
                        start_time: startTime,
                        end_time: endTime,
                        enable_crop: enableCrop,
                        crop_x: cropRect?.x ?? 0,
                        crop_y: cropRect?.y ?? 0,
                        crop_w: cropRect?.width ?? 0,
                        crop_h: cropRect?.height ?? 0,
                        output_name: outputName,
                        vault_id: targetVaultId,
                        category_id: categoryId || null,
                    }),
                });
            }

            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Video edit failed.");
            } else {
                setResultAsset(data.asset);
                pushToast("success", `Saved: ${data.asset.file_name} (${formatBytes(data.asset.size_bytes)})`);
                router.reload({ only: ["assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            pushToast("error", "Network error while editing video.");
        } finally {
            setProcessing(false);
        }
    };

    return (
        <AppLayout
            active="edit"
            title={t(lang, "nav.edit_video")}
            subtitle={t(lang, "sub.edit_video")}
        >
            <div className="grid gap-6 xl:grid-cols-12">
                <form
                    onSubmit={handleSubmit}
                    className="space-y-5 rounded-2xl border border-slate-800 bg-slate-900/70 p-6 xl:col-span-6"
                >
                    <div className="grid grid-cols-2 gap-2">
                        <button
                            type="button"
                            onClick={() => setSourceMode("vault")}
                            className={`rounded-xl border py-2.5 text-sm font-semibold transition ${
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
                            className={`inline-flex items-center justify-center gap-2 rounded-xl border py-2.5 text-sm font-semibold transition ${
                                sourceMode === "upload"
                                    ? "border-indigo-500 bg-indigo-600 text-white"
                                    : "border-slate-700 bg-slate-950 text-slate-300"
                            }`}
                        >
                            <Upload className="h-4 w-4" />
                            Local Upload
                        </button>
                    </div>

                    {sourceMode === "vault" ? (
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase text-slate-400">
                                Vault Video
                            </label>
                            <select
                                value={selectedAssetId}
                                onChange={(e) => {
                                    setSelectedAssetId(Number(e.target.value));
                                    setResultAsset(null);
                                    setCropRect(null);
                                }}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-sm text-white"
                            >
                                {videoAssets.length === 0 && <option value={0}>No videos yet</option>}
                                {videoAssets.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.title} [{formatDuration(a.duration_secs)} ·{" "}
                                        {formatBytes(a.size_bytes)}]
                                    </option>
                                ))}
                            </select>
                        </div>
                    ) : (
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase text-slate-400">
                                Video File (max 10 min)
                            </label>
                            <input
                                type="file"
                                accept="video/*"
                                onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
                                className="block w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-200 file:mr-4 file:rounded-lg file:border-0 file:bg-indigo-600 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-white"
                            />
                        </div>
                    )}

                    {/* Trim range */}
                    <div className="rounded-xl border border-slate-800 bg-slate-950/60 p-4">
                        <div className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-indigo-300">
                            <Scissors className="h-4 w-4" />
                            Trim (MM:SS)
                        </div>
                        <div className="grid gap-3 sm:grid-cols-2">
                            <div>
                                <label className="mb-1 block text-xs text-slate-400">Start</label>
                                <input
                                    type="text"
                                    value={startTime}
                                    title="Start timestamp in MM:SS or seconds (e.g. 00:05)"
                                    onChange={(e) => setStartTime(e.target.value)}
                                    placeholder="00:00"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400">End</label>
                                <input
                                    type="text"
                                    value={endTime}
                                    title="End timestamp in MM:SS or seconds (e.g. 00:30)"
                                    onChange={(e) => setEndTime(e.target.value)}
                                    placeholder="00:30"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-white"
                                />
                            </div>
                        </div>
                    </div>

                    {/* Visual Crop instructions + presets (NO numeric inputs!) */}
                    <div className="rounded-xl border border-amber-500/40 bg-slate-950/60 p-4">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                            <div className="inline-flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-amber-300">
                                <Crop className="h-4 w-4" />
                                {t(lang, "edit.visual_crop")}
                            </div>
                            <div className="flex flex-wrap items-center gap-1.5">
                                <button
                                    type="button"
                                    onClick={() => applyPreset(9, 16)}
                                    className="rounded-lg bg-slate-800 px-2.5 py-1 text-xs font-semibold text-slate-200 hover:bg-indigo-600 hover:text-white"
                                >
                                    9:16 Reels
                                </button>
                                <button
                                    type="button"
                                    onClick={() => applyPreset(1, 1)}
                                    className="rounded-lg bg-slate-800 px-2.5 py-1 text-xs font-semibold text-slate-200 hover:bg-indigo-600 hover:text-white"
                                >
                                    1:1
                                </button>
                                <button
                                    type="button"
                                    onClick={() => applyPreset(16, 9)}
                                    className="rounded-lg bg-slate-800 px-2.5 py-1 text-xs font-semibold text-slate-200 hover:bg-indigo-600 hover:text-white"
                                >
                                    16:9
                                </button>
                                {cropRect && (
                                    <button
                                        type="button"
                                        onClick={() => setCropRect(null)}
                                        className="rounded-lg bg-rose-600 px-2.5 py-1 text-xs font-semibold text-white hover:bg-rose-500"
                                    >
                                        {t(lang, "edit.clear_crop")}
                                    </button>
                                )}
                            </div>
                        </div>
                        <p className="mt-2 text-xs text-slate-400">
                            {cropRect
                                ? `Active visual crop: ${cropRect.width}×${cropRect.height} px at (${cropRect.x}, ${cropRect.y}) — drag on the preview on the right to adjust.`
                                : "Click and drag directly over the video preview on the right to draw your crop box visually."}
                        </p>
                    </div>

                    <div className="grid gap-3 sm:grid-cols-3">
                        <div>
                            <label className="mb-1 block text-xs text-slate-400">Output name</label>
                            <input
                                type="text"
                                value={outputName}
                                title="Unique output name (4-128 chars) for the edited video"
                                onChange={(e) => setOutputName(e.target.value)}
                                placeholder="my_edit"
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs text-slate-400">
                                {t(lang, "dl.vault_label")}
                            </label>
                            <select
                                value={targetVaultId}
                                onChange={(e) => setTargetVaultId(Number(e.target.value))}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                            >
                                {vaults.map((v) => (
                                    <option key={v.id} value={v.id}>
                                        {v.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs text-slate-400">Category</label>
                            <select
                                value={categoryId}
                                onChange={(e) => setCategoryId(Number(e.target.value))}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                            >
                                {categories.map((cat) => (
                                    <option key={cat.id} value={cat.id}>
                                        {cat.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                    </div>

                    {processing && (
                        <div className="flex items-center gap-3 rounded-xl border border-indigo-500/60 bg-indigo-950/40 px-4 py-3 text-xs font-semibold text-indigo-200">
                            <Loader2 className="h-4 w-4 shrink-0 animate-spin text-indigo-400" />
                            <span>
                                Processing video with FFmpeg (trim / visual crop)... Please wait.
                            </span>
                        </div>
                    )}

                    <button
                        type="submit"
                        disabled={processing}
                        className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-3 text-sm font-semibold text-white shadow-lg transition hover:bg-indigo-500 disabled:opacity-50"
                    >
                        {processing ? (
                            <Loader2 className="h-4 w-4 animate-spin" />
                        ) : (
                            <Scissors className="h-4 w-4" />
                        )}
                        {processing ? "Processing with FFmpeg..." : t(lang, "edit.apply")}
                    </button>
                </form>

                {/* Interactive Visual Crop Preview */}
                <div className="space-y-4 xl:col-span-6">
                    <MediaPreview
                        asset={sourceMode === "vault" ? selectedAsset : null}
                        localUrl={sourceMode === "upload" ? localPreviewUrl : null}
                        localName={uploadedFile?.name}
                        localSizeBytes={uploadedFile?.size}
                        localDuration={localMeta.duration}
                        localWidth={activeWidth}
                        localHeight={activeHeight}
                        cropOverlay={cropRect}
                        interactiveCrop={true}
                        onCropChange={(next) => setCropRect(next)}
                        onMetadataLoaded={(meta) => {
                            setLocalMeta(meta);
                            if (!endTime && meta.duration > 0) {
                                setEndTime(formatDuration(meta.duration));
                            }
                        }}
                        onTimeCapture={(kind, current) => {
                            const formatted = formatDuration(current);
                            if (kind === "start") setStartTime(formatted);
                            else setEndTime(formatted);
                        }}
                    />

                    {resultAsset && (
                        <div className="space-y-3 rounded-2xl border border-emerald-500/40 bg-emerald-950/20 p-4">
                            <div className="flex items-center gap-2 text-sm font-semibold text-emerald-300">
                                <CheckCircle2 className="h-4 w-4" />
                                Saved: {resultAsset.file_name} ({formatBytes(resultAsset.size_bytes)}
                                )
                            </div>
                            <MediaPreview asset={resultAsset} />
                        </div>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
