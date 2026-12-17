import React, { useMemo, useRef, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { Scissors, Upload, Crop, CheckCircle2, Loader2, RotateCcw, Play } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { CropOverlay, MediaPreview, SeekRequest } from "../components/MediaPreview";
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

function parseTimestamp(raw: string): number | null {
    const trimmed = raw.trim();
    if (!trimmed) return null;
    if (/^\d+(\.\d+)?$/.test(trimmed)) return Number(trimmed);
    const parts = trimmed.split(":").map((p) => Number(p));
    if (parts.some((n) => Number.isNaN(n))) return null;
    if (parts.length === 2) return parts[0] * 60 + parts[1];
    if (parts.length === 3) return parts[0] * 3600 + parts[1] * 60 + parts[2];
    return null;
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
    const [selectedAssetId, setSelectedAssetId] = useState<number>(0);
    const [uploadedFile, setUploadedFile] = useState<File | null>(null);
    const [localPreviewUrl, setLocalPreviewUrl] = useState<string | null>(null);
    const [localMeta, setLocalMeta] = useState({ duration: 0, width: 0, height: 0 });

    const [startTime, setStartTime] = useState("00:00");
    const [endTime, setEndTime] = useState("");
    const [cropRect, setCropRect] = useState<CropOverlay | null>(null);
    const [playbackTime, setPlaybackTime] = useState(0);
    const [seekRequest, setSeekRequest] = useState<SeekRequest | null>(null);
    const trimTrackRef = useRef<HTMLDivElement | null>(null);
    const trimDragRef = useRef<
        | { kind: "start" }
        | { kind: "end" }
        | { kind: "window"; anchorFrac: number; origStartFrac: number; widthFrac: number }
        | null
    >(null);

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
    const activeDuration =
        sourceMode === "upload" ? localMeta.duration : selectedAsset?.duration_secs ?? 0;

    const filterGraph = cropRect
        ? `crop=${cropRect.width}:${cropRect.height}:${cropRect.x}:${cropRect.y}`
        : "Full frame (no crop filter)";

    const trimVisual = useMemo(() => {
        const s = Math.max(0, parseTimestamp(startTime) ?? 0);
        const e = Math.min(
            activeDuration > 0 ? activeDuration : Math.max(s, 1),
            parseTimestamp(endTime) ?? activeDuration
        );
        const selectedSecs = Math.max(0, e - s);
        if (activeDuration <= 0.1) {
            return { leftPct: 0, widthPct: 100, startSecs: s, endSecs: e, selectedSecs };
        }
        const leftPct = Math.min(96, Math.max(0, (s / activeDuration) * 100));
        const rightPct = Math.min(100, Math.max(leftPct + 4, (e / activeDuration) * 100));
        return {
            leftPct,
            widthPct: Math.max(4, rightPct - leftPct),
            startSecs: s,
            endSecs: e,
            selectedSecs,
        };
    }, [startTime, endTime, activeDuration]);

    const applyTrimFrac = (frac: number, autoPlay: boolean) => {
        const drag = trimDragRef.current;
        if (!drag || activeDuration <= 0.1) return;
        const minGap = Math.max(0.1, Math.min(0.5, activeDuration * 0.25));
        const f = Math.max(0, Math.min(1, frac));
        let nextStart = trimVisual.startSecs;
        let nextEnd = trimVisual.endSecs;

        if (drag.kind === "start") {
            const maxStart = Math.max(0, nextEnd - minGap);
            nextStart = Math.max(0, Math.min(maxStart, f * activeDuration));
        } else if (drag.kind === "end") {
            const minEnd = Math.min(activeDuration, nextStart + minGap);
            nextEnd = Math.max(minEnd, Math.min(activeDuration, f * activeDuration));
        } else {
            const w = Math.max(minGap / activeDuration, Math.min(1, drag.widthFrac));
            const maxStartFrac = Math.max(0, 1 - w);
            const nextStartFrac = Math.max(
                0,
                Math.min(maxStartFrac, drag.origStartFrac + (f - drag.anchorFrac))
            );
            nextStart = nextStartFrac * activeDuration;
            nextEnd = Math.min(activeDuration, (nextStartFrac + w) * activeDuration);
        }

        setStartTime(formatDuration(nextStart));
        setEndTime(formatDuration(nextEnd));
        const scrubTarget =
            drag.kind === "end"
                ? autoPlay
                    ? Math.max(nextStart, nextEnd - 2)
                    : nextEnd
                : nextStart;
        setSeekRequest({ time: scrubTarget, autoPlay, nonce: Date.now() + Math.random() });
    };

    const handleTrimPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
        if (activeDuration <= 0.1 || !trimTrackRef.current) return;
        e.preventDefault();
        const rect = trimTrackRef.current.getBoundingClientRect();
        const frac = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const sFrac = Math.max(0, Math.min(1, trimVisual.startSecs / activeDuration));
        const eFrac = Math.max(0, Math.min(1, trimVisual.endSecs / activeDuration));
        const handleTol = Math.max(0.025, Math.min(0.075, 16 / Math.max(1, rect.width)));

        if (Math.abs(frac - sFrac) <= handleTol) {
            trimDragRef.current = { kind: "start" };
        } else if (Math.abs(frac - eFrac) <= handleTol) {
            trimDragRef.current = { kind: "end" };
        } else if (frac > sFrac && frac < eFrac) {
            trimDragRef.current = {
                kind: "window",
                anchorFrac: frac,
                origStartFrac: sFrac,
                widthFrac: eFrac - sFrac,
            };
        } else if (frac < sFrac) {
            trimDragRef.current = { kind: "start" };
        } else {
            trimDragRef.current = { kind: "end" };
        }
        e.currentTarget.setPointerCapture(e.pointerId);
        applyTrimFrac(frac, false);
    };

    const handleTrimPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
        if (!trimDragRef.current || !trimTrackRef.current) return;
        const rect = trimTrackRef.current.getBoundingClientRect();
        const frac = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        applyTrimFrac(frac, false);
    };

    const handleTrimPointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
        if (!trimDragRef.current || !trimTrackRef.current) return;
        const rect = trimTrackRef.current.getBoundingClientRect();
        const frac = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        applyTrimFrac(frac, true);
        trimDragRef.current = null;
    };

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

    const runEdit = async () => {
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
                pushToast(
                    "success",
                    `Saved: ${data.asset.file_name} (${formatBytes(data.asset.size_bytes)})`
                );
                router.reload({ only: ["assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            pushToast("error", "Network error while editing video.");
        } finally {
            setProcessing(false);
        }
    };

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        await runEdit();
    };

    const headerActions = (
        <>
            <button
                type="button"
                onClick={() => setCropRect(null)}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-100 transition hover:bg-slate-800"
            >
                <RotateCcw className="h-3.5 w-3.5" />
                {t(lang, "edit.clear_crop")}
            </button>
            <button
                type="button"
                disabled={processing}
                onClick={() => void runEdit()}
                className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white shadow-md transition hover:bg-indigo-500 disabled:opacity-50"
            >
                {processing ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                    <Scissors className="h-3.5 w-3.5" />
                )}
                {processing ? "Rendering..." : "Render Edited Clip"}
            </button>
        </>
    );

    return (
        <AppLayout
            active="edit"
            title="Edit Video: Trim & Visual Crop"
            subtitle={t(lang, "sub.edit_video")}
            headerActions={headerActions}
        >
            <div className="grid gap-5 xl:grid-cols-12">
                {/* Left Workbench: Interactive Visual Crop Stage + Trim Range Bar + Presets */}
                <div className="space-y-5 xl:col-span-8">
                    <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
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
                            trimRange={
                                activeDuration > 0.1
                                    ? { start: trimVisual.startSecs, end: trimVisual.endSecs }
                                    : null
                            }
                            seekRequest={seekRequest}
                            onPlaybackTime={(time) => setPlaybackTime(time)}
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

                        {/* Interactive Visual Trim Range Bar (drag handles or whole window; loops live preview!) */}
                        <div className="space-y-2 border-t border-slate-800 pt-4">
                            <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
                                <div className="flex items-center gap-2">
                                    <span className="font-bold text-white">Trim Range</span>
                                    {activeDuration > 0.1 && (
                                        <button
                                            type="button"
                                            onClick={() =>
                                                setSeekRequest({
                                                    time: trimVisual.startSecs,
                                                    autoPlay: true,
                                                    nonce: Date.now() + Math.random(),
                                                })
                                            }
                                            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-[11px] font-semibold text-slate-200 transition hover:bg-slate-800"
                                        >
                                            <Play className="h-3 w-3" />
                                            Preview Trim
                                        </button>
                                    )}
                                </div>
                                <span className="font-mono text-slate-300">
                                    {activeDuration > 0
                                        ? `${formatDuration(trimVisual.startSecs)} -> ${formatDuration(trimVisual.endSecs)} (${trimVisual.selectedSecs.toFixed(1)}s · drag handles or window)`
                                        : "Select a clip to drag and preview trim range"}
                                </span>
                            </div>
                            <div
                                ref={trimTrackRef}
                                onPointerDown={handleTrimPointerDown}
                                onPointerMove={handleTrimPointerMove}
                                onPointerUp={handleTrimPointerUp}
                                className="relative h-12 w-full cursor-pointer touch-none select-none overflow-hidden rounded-xl border border-slate-800 bg-slate-950"
                            >
                                {/* Dimmed outside regions */}
                                <div
                                    className="pointer-events-none absolute inset-y-0 left-0 bg-black/45"
                                    style={{ width: `${trimVisual.leftPct}%` }}
                                />
                                <div
                                    className="pointer-events-none absolute inset-y-0 right-0 bg-black/45"
                                    style={{
                                        width: `${Math.max(0, 100 - (trimVisual.leftPct + trimVisual.widthPct))}%`,
                                    }}
                                />
                                {/* Active Draggable Window + Start/End Handles */}
                                <div
                                    className="absolute inset-y-0 flex cursor-grab items-center justify-between border-y-2 border-white bg-white/15 font-mono text-xs font-semibold text-white"
                                    style={{
                                        left: `${trimVisual.leftPct}%`,
                                        width: `${trimVisual.widthPct}%`,
                                    }}
                                >
                                    <div className="flex h-full w-3 shrink-0 cursor-ew-resize items-center justify-center bg-white">
                                        <span className="h-4 w-0.5 rounded-full bg-black" />
                                    </div>
                                    <span className="truncate px-1">
                                        {activeDuration > 0
                                            ? `${trimVisual.selectedSecs.toFixed(1)}s window`
                                            : "Full duration"}
                                    </span>
                                    <div className="flex h-full w-3 shrink-0 cursor-ew-resize items-center justify-center bg-white">
                                        <span className="h-4 w-0.5 rounded-full bg-black" />
                                    </div>
                                </div>
                                {/* Live Playhead */}
                                {activeDuration > 0.1 && (
                                    <div
                                        className="pointer-events-none absolute inset-y-0 w-0.5 bg-red-500"
                                        style={{
                                            left: `${Math.max(0, Math.min(100, (playbackTime / activeDuration) * 100))}%`,
                                        }}
                                    />
                                )}
                            </div>
                        </div>

                        {/* Aspect Presets Row */}
                        <div className="flex flex-wrap items-center justify-between gap-2 pt-1">
                            <div className="flex flex-wrap items-center gap-2">
                                <button
                                    type="button"
                                    onClick={() => applyPreset(16, 9)}
                                    className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 transition hover:bg-slate-800"
                                >
                                    16:9 Full
                                </button>
                                <button
                                    type="button"
                                    onClick={() => applyPreset(9, 16)}
                                    className="rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-indigo-500"
                                >
                                    9:16 Vertical
                                </button>
                                <button
                                    type="button"
                                    onClick={() => applyPreset(1, 1)}
                                    className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 transition hover:bg-slate-800"
                                >
                                    1:1 Square
                                </button>
                                {cropRect && (
                                    <button
                                        type="button"
                                        onClick={() => setCropRect(null)}
                                        className="rounded-lg border border-slate-700 px-3 py-1.5 text-xs font-medium text-slate-300 transition hover:bg-slate-800"
                                    >
                                        {t(lang, "edit.clear_crop")}
                                    </button>
                                )}
                            </div>
                            <span className="inline-flex items-center gap-1.5 text-xs text-slate-400">
                                <Crop className="h-3.5 w-3.5" />
                                Drag directly on preview frame to crop
                            </span>
                        </div>
                    </div>

                    {resultAsset && (
                        <div className="space-y-3 rounded-2xl border border-slate-700 bg-slate-900/70 p-4">
                            <div className="flex items-center gap-2 text-sm font-semibold text-white">
                                <CheckCircle2 className="h-4 w-4" />
                                Saved: {resultAsset.file_name} ({formatBytes(resultAsset.size_bytes)}
                                )
                            </div>
                            <MediaPreview asset={resultAsset} />
                        </div>
                    )}
                </div>

                {/* Right Sticky Inspector */}
                <div className="xl:col-span-4">
                    <form
                        onSubmit={handleSubmit}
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
                                Local Upload
                            </button>
                        </div>

                        {sourceMode === "vault" ? (
                            <div className="border-b border-slate-800 pb-4">
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    Source Asset
                                </label>
                                <select
                                    value={selectedAssetId}
                                    onChange={(e) => {
                                        const nextId = Number(e.target.value);
                                        setSelectedAssetId(nextId);
                                        setResultAsset(null);
                                        setCropRect(null);
                                        setStartTime("00:00");
                                        const found = videoAssets.find((a) => a.id === nextId);
                                        setEndTime(
                                            found ? formatDuration(found.duration_secs) : ""
                                        );
                                        setPlaybackTime(0);
                                    }}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 font-mono text-xs text-white"
                                >
                                    <option value={0}>
                                        {videoAssets.length === 0
                                            ? "No videos yet"
                                            : "Select a video..."}
                                    </option>
                                    {videoAssets.map((a) => (
                                        <option key={a.id} value={a.id}>
                                            {a.file_name} ({formatDuration(a.duration_secs)})
                                        </option>
                                    ))}
                                </select>
                            </div>
                        ) : (
                            <div className="border-b border-slate-800 pb-4">
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    Local Video File (max 10 min)
                                </label>
                                <input
                                    type="file"
                                    accept="video/*"
                                    onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
                                    className="block w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-200 file:mr-3 file:rounded-lg file:border-0 file:bg-indigo-600 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-white"
                                />
                            </div>
                        )}

                        <div>
                            <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                Output Name
                            </label>
                            <input
                                type="text"
                                value={outputName}
                                title="Unique output name (4-128 chars) for the edited video"
                                onChange={(e) => setOutputName(e.target.value)}
                                placeholder="gta6_trailer_vertical_cut"
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 font-mono text-xs text-white"
                            />
                        </div>

                        <div>
                            <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                Trim Timestamps (MM:SS)
                            </label>
                            <div className="grid grid-cols-2 gap-2.5">
                                <input
                                    type="text"
                                    value={startTime}
                                    title="Start timestamp in MM:SS or seconds"
                                    onChange={(e) => setStartTime(e.target.value)}
                                    placeholder="00:00"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-xs text-white"
                                />
                                <input
                                    type="text"
                                    value={endTime}
                                    title="End timestamp in MM:SS or seconds"
                                    onChange={(e) => setEndTime(e.target.value)}
                                    placeholder="00:30"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-xs text-white"
                                />
                            </div>
                        </div>

                        <div>
                            <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                FFmpeg Filter Graph
                            </label>
                            <div className="rounded-xl border border-slate-800 bg-slate-950 px-3 py-2.5 font-mono text-xs text-slate-300">
                                {filterGraph}
                            </div>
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

                        {processing && (
                            <div className="flex items-center gap-2.5 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-xs font-semibold text-white">
                                <Loader2 className="h-4 w-4 shrink-0 animate-spin" />
                                <span>Processing video with FFmpeg...</span>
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
                </div>
            </div>
        </AppLayout>
    );
}
