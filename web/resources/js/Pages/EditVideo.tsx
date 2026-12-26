import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { CheckCircle2, Loader2, Play, Pause, Scissors } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { LibraryPicker } from "../components/LibraryPicker";
import { CropOverlay, MediaPreview, SeekRequest } from "../components/MediaPreview";
import { TrimTimeline } from "../components/TrimTimeline";
import { useFilmstrip } from "../filmstrip";
import { pathOf } from "../playerQueue";
import { closeIfSource, sessionAssetOn } from "../playerSession";
import {
    CROP_FORMATS,
    CropFormatId,
    TrimDrag,
    cropFormat,
    parseTimestamp,
    presetCrop,
    requestedAssetId,
    trimFields,
} from "../studio";
import {
    Category,
    MediaAsset,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    formatTimestamp,
    pushToast,
} from "../types";
import { normalizeLang, t } from "../i18n";
import { apiJson, jsonBody, showError } from "../api";

interface EditVideoProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

const FIELD = "w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white";
const LABEL = "block text-xs font-semibold text-slate-400";

export default function EditVideo({ vaults, assets, categories }: EditVideoProps) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const videoAssets = useMemo(
        () => assets.filter((a) => a.format.toLowerCase() === "mp4"),
        [assets]
    );
    // The video asked for by History, or else the one already playing from this screen.
    const [initialAsset] = useState<MediaAsset | null>(() => {
        const requested = requestedAssetId(url);
        return (
            videoAssets.find((a) => a.id === requested) ??
            sessionAssetOn(videoAssets, pathOf(url))
        );
    });

    const [sourceMode, setSourceMode] = useState<"vault" | "upload">("vault");
    const [selectedAssetId, setSelectedAssetId] = useState<number>(initialAsset?.id ?? 0);
    const [uploadedFile, setUploadedFile] = useState<File | null>(null);
    const [localPreviewUrl, setLocalPreviewUrl] = useState<string | null>(null);
    const [localMeta, setLocalMeta] = useState({ duration: 0, width: 0, height: 0 });

    const [startTime, setStartTime] = useState("00:00");
    const [endTime, setEndTime] = useState(
        initialAsset ? formatTimestamp(initialAsset.duration_secs) : ""
    );
    const [cropRect, setCropRect] = useState<CropOverlay | null>(null);
    const [playbackTime, setPlaybackTime] = useState(0);
    const [playing, setPlaying] = useState(false);
    const [seekRequest, setSeekRequest] = useState<SeekRequest | null>(null);

    const [outputName, setOutputName] = useState(
        initialAsset ? `${initialAsset.title}_edit` : ""
    );
    const [targetVaultId, setTargetVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);
    const [processing, setProcessing] = useState(false);
    const [resultAsset, setResultAsset] = useState<MediaAsset | null>(null);

    const selectedAsset = useMemo(
        () => videoAssets.find((a) => a.id === selectedAssetId) ?? null,
        [videoAssets, selectedAssetId]
    );

    const uploading = sourceMode === "upload";
    const activeWidth = uploading ? localMeta.width : (selectedAsset?.width ?? 0);
    const activeHeight = uploading ? localMeta.height : (selectedAsset?.height ?? 0);
    const activeDuration = uploading ? localMeta.duration : (selectedAsset?.duration_secs ?? 0);
    const hasSource = uploading ? localPreviewUrl !== null : selectedAsset !== null;

    const frames = useFilmstrip(
        uploading ? null : (selectedAsset?.id ?? null),
        uploading ? localPreviewUrl : null,
        activeDuration
    );

    const startSecs = Math.max(0, parseTimestamp(startTime) ?? 0);
    const endSecs = Math.min(
        activeDuration > 0 ? activeDuration : Math.max(startSecs, 1),
        parseTimestamp(endTime) ?? activeDuration
    );
    const format = cropFormat(cropRect, activeWidth, activeHeight);
    const filterGraph = cropRect
        ? `crop=${cropRect.width}:${cropRect.height}:${cropRect.x}:${cropRect.y}`
        : null;

    const seek = (request: Omit<SeekRequest, "nonce">) =>
        setSeekRequest({ ...request, nonce: Date.now() + Math.random() });

    const resetEdit = () => {
        setResultAsset(null);
        setCropRect(null);
        setStartTime("00:00");
        setPlaybackTime(0);
        setPlaying(false);
        setSeekRequest(null);
    };

    const selectAsset = (asset: MediaAsset) => {
        resetEdit();
        setSourceMode("vault");
        setSelectedAssetId(asset.id);
        setEndTime(formatTimestamp(asset.duration_secs));
        setOutputName(`${asset.title}_edit`);
    };

    const pickFile = (file: File) => {
        closeIfSource(localPreviewUrl);
        if (localPreviewUrl) URL.revokeObjectURL(localPreviewUrl);
        resetEdit();
        setSourceMode("upload");
        setUploadedFile(file);
        setLocalMeta({ duration: 0, width: 0, height: 0 });
        setLocalPreviewUrl(URL.createObjectURL(file));
        setEndTime("");
        setOutputName(file.name.replace(/\.[^.]+$/, "") + "_edit");
    };

    const trim = (start: number, end: number, kind: TrimDrag["kind"], released: boolean) => {
        setStartTime(formatTimestamp(start));
        setEndTime(formatTimestamp(end));
        const endTarget = released ? Math.max(start, end - 2) : end;
        seek({ time: kind === "end" ? endTarget : start, autoPlay: released });
    };

    const chooseFormat = (id: CropFormatId) => {
        if (id === "original") {
            setCropRect(null);
            return;
        }
        if (activeWidth <= 0 || activeHeight <= 0) {
            pushToast("warning", t(lang, "edit.pick_hint"));
            return;
        }
        const ratio = CROP_FORMATS.find((item) => item.id === id)?.ratio;
        if (ratio) {
            setCropRect(presetCrop(activeWidth, activeHeight, ratio[0], ratio[1]));
        } else if (!cropRect) {
            const width = Math.floor((activeWidth * 0.8) / 2) * 2;
            const height = Math.floor((activeHeight * 0.8) / 2) * 2;
            setCropRect({
                x: Math.floor((activeWidth - width) / 2),
                y: Math.floor((activeHeight - height) / 2),
                width,
                height,
            });
        }
    };

    const runEdit = async () => {
        const enableCrop = cropRect !== null && cropRect.width >= 16 && cropRect.height >= 16;
        const times = trimFields(startTime, endTime, activeDuration);
        if (!enableCrop && !times.start_time && !times.end_time) {
            pushToast("warning", t(lang, "edit.nothing_changed"));
            return;
        }
        setProcessing(true);
        try {
            let request: { path: string; init: RequestInit };
            if (uploading) {
                if (!uploadedFile) {
                    pushToast("warning", t(lang, "edit.pick_hint"));
                    return;
                }
                const form = new FormData();
                form.append("video", uploadedFile);
                form.append("start_time", times.start_time);
                form.append("end_time", times.end_time);
                form.append("enable_crop", enableCrop ? "1" : "0");
                form.append("crop_x", String(cropRect?.x ?? 0));
                form.append("crop_y", String(cropRect?.y ?? 0));
                form.append("crop_w", String(cropRect?.width ?? 0));
                form.append("crop_h", String(cropRect?.height ?? 0));
                form.append("output_name", outputName);
                form.append("vault_id", String(targetVaultId));
                if (categoryId) form.append("category_id", String(categoryId));
                request = {
                    path: "/api/v1/edit-video/upload",
                    init: { method: "POST", body: form },
                };
            } else {
                if (!selectedAsset) {
                    pushToast("warning", t(lang, "edit.pick_hint"));
                    return;
                }
                request = {
                    path: "/api/v1/edit-video",
                    init: jsonBody("POST", {
                        asset_id: selectedAsset.id,
                        ...times,
                        enable_crop: enableCrop,
                        crop_x: cropRect?.x ?? 0,
                        crop_y: cropRect?.y ?? 0,
                        crop_w: cropRect?.width ?? 0,
                        crop_h: cropRect?.height ?? 0,
                        output_name: outputName,
                        vault_id: targetVaultId,
                        category_id: categoryId || null,
                    }),
                };
            }

            const { asset } = await apiJson<{ asset: MediaAsset }>(request.path, request.init);
            setResultAsset(asset);
            pushToast(
                "success",
                `${t(lang, "edit.saved").replace("{name}", asset.file_name)} (${formatBytes(asset.size_bytes, lang)})`
            );
            router.reload({ only: ["assets", "vaults"] });
        } catch (error) {
            showError(lang, error);
        } finally {
            setProcessing(false);
        }
    };

    return (
        <AppLayout active="edit" title={t(lang, "nav.edit_video")} subtitle={t(lang, "edit.steps")}>
            <div className="studio @container">
                <div className="grid items-start gap-4 @2xl:grid-cols-[minmax(13rem,1fr)_minmax(0,2.4fr)] @6xl:grid-cols-[minmax(15rem,1fr)_minmax(0,2.35fr)_minmax(17rem,1.1fr)]">
                    <LibraryPicker
                        lang={lang}
                        assets={assets}
                        vaults={vaults}
                        selectedId={selectedAssetId}
                        upload={
                            uploading && uploadedFile
                                ? {
                                      name: uploadedFile.name,
                                      meta: `${t(lang, "picker.local")} · ${formatDuration(localMeta.duration)} · ${localMeta.width}×${localMeta.height}`,
                                  }
                                : null
                        }
                        onSelect={selectAsset}
                        onUpload={pickFile}
                    />

                    <div className="min-w-0 space-y-4">
                        {hasSource ? (
                            <MediaPreview
                                tall
                                asset={uploading ? null : selectedAsset}
                                queue={videoAssets}
                                localUrl={uploading ? localPreviewUrl : null}
                                localName={uploadedFile?.name}
                                localSizeBytes={uploading ? uploadedFile?.size : undefined}
                                localDuration={uploading ? localMeta.duration : undefined}
                                localWidth={activeWidth}
                                localHeight={activeHeight}
                                cropOverlay={cropRect}
                                interactiveCrop={true}
                                onCropChange={setCropRect}
                                trimRange={
                                    activeDuration > 0.1
                                        ? { start: startSecs, end: endSecs }
                                        : null
                                }
                                seekRequest={seekRequest}
                                onPlaybackTime={(time, isPlaying) => {
                                    setPlaybackTime(time);
                                    setPlaying(isPlaying);
                                }}
                                onMetadataLoaded={(meta) => {
                                    setLocalMeta(meta);
                                    if (!endTime && meta.duration > 0) {
                                        setEndTime(formatTimestamp(meta.duration));
                                    }
                                }}
                                onTimeCapture={(kind, current) => {
                                    const formatted = formatTimestamp(current);
                                    if (kind === "start") setStartTime(formatted);
                                    else setEndTime(formatted);
                                }}
                            />
                        ) : (
                            <div className="flex aspect-video items-center justify-center rounded-md bg-black p-6 text-center text-sm text-white">
                                {t(lang, "edit.pick_hint")}
                            </div>
                        )}

                        <TrimTimeline
                            lang={lang}
                            duration={activeDuration}
                            start={startSecs}
                            end={endSecs}
                            playhead={playbackTime}
                            frames={frames}
                            onTrim={trim}
                        />

                        {resultAsset && (
                            <div className="space-y-3 rounded-md border border-slate-700 bg-slate-900/70 p-3">
                                <div className="flex items-center gap-2 text-sm font-semibold text-white">
                                    <CheckCircle2 className="h-4 w-4" />
                                    {t(lang, "edit.saved").replace(
                                        "{name}",
                                        resultAsset.file_name
                                    )}{" "}
                                    ({formatBytes(resultAsset.size_bytes, lang)})
                                </div>
                                <MediaPreview asset={resultAsset} />
                            </div>
                        )}
                    </div>

                    <form
                        onSubmit={(e) => {
                            e.preventDefault();
                            void runEdit();
                        }}
                        className="space-y-3 rounded-md border border-slate-800 bg-slate-900/70 p-4 @2xl:col-start-2 @6xl:col-start-3"
                    >
                        <h2 className="text-base font-bold text-white">
                            {t(lang, "edit.export_title")}
                        </h2>

                        <fieldset>
                            <legend className={`${LABEL} mb-1.5`}>{t(lang, "edit.format")}</legend>
                            <div className="flex flex-wrap gap-1.5">
                                {CROP_FORMATS.map((item) => (
                                    <button
                                        key={item.id}
                                        type="button"
                                        aria-pressed={format === item.id}
                                        onClick={() => chooseFormat(item.id)}
                                        className={`rounded-full border px-3 py-1 text-xs font-semibold ${
                                            format === item.id
                                                ? "accent-soft accent-text"
                                                : "border-slate-700 text-slate-400 hover:bg-slate-800"
                                        }`}
                                    >
                                        {item.ratio ? item.id : t(lang, `edit.format_${item.id}`)}
                                    </button>
                                ))}
                            </div>
                        </fieldset>
                        {filterGraph && (
                            <p className="font-mono text-xs text-slate-400">{filterGraph}</p>
                        )}

                        <div className="grid grid-cols-2 gap-2.5">
                            <label className={LABEL}>
                                {t(lang, "edit.start")}
                                <input
                                    type="text"
                                    value={startTime}
                                    onChange={(e) => setStartTime(e.target.value)}
                                    placeholder="00:00"
                                    className={`${FIELD} mt-1 font-mono`}
                                />
                            </label>
                            <label className={LABEL}>
                                {t(lang, "edit.end")}
                                <input
                                    type="text"
                                    value={endTime}
                                    onChange={(e) => setEndTime(e.target.value)}
                                    placeholder="00:30"
                                    className={`${FIELD} mt-1 font-mono`}
                                />
                            </label>
                        </div>
                        <output className="accent-soft accent-text block rounded-md border p-3 text-sm font-bold">
                            {t(lang, "edit.cut_duration").replace(
                                "{t}",
                                formatDuration(Math.max(0, endSecs - startSecs))
                            )}
                        </output>

                        <label className={LABEL}>
                            {t(lang, "edit.name")}
                            <input
                                type="text"
                                value={outputName}
                                minLength={4}
                                maxLength={128}
                                onChange={(e) => setOutputName(e.target.value)}
                                className={`${FIELD} mt-1`}
                            />
                        </label>
                        <label className={LABEL}>
                            {t(lang, "edit.folder")}
                            <select
                                value={targetVaultId}
                                onChange={(e) => setTargetVaultId(Number(e.target.value))}
                                className={`${FIELD} mt-1`}
                            >
                                {vaults.map((v) => (
                                    <option key={v.id} value={v.id}>
                                        {v.name} / video
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label className={LABEL}>
                            {t(lang, "edit.category")}
                            <select
                                value={categoryId}
                                onChange={(e) => setCategoryId(Number(e.target.value))}
                                className={`${FIELD} mt-1`}
                            >
                                {categories.map((cat) => (
                                    <option key={cat.id} value={cat.id}>
                                        {cat.name}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <p className="text-xs text-slate-400">{t(lang, "edit.original_kept")}</p>

                        <button
                            type="button"
                            disabled={activeDuration <= 0.1}
                            onClick={() =>
                                seek(
                                    playing
                                        ? { time: startSecs, pause: true }
                                        : { time: startSecs, autoPlay: true }
                                )
                            }
                            className="flex w-full items-center justify-center gap-2 rounded-md border border-slate-700 bg-slate-950 px-4 py-2.5 text-sm font-semibold text-slate-200 hover:bg-slate-800 disabled:opacity-50"
                        >
                            {playing ? <Pause className="h-4 w-4" /> : <Play className="h-4 w-4" />}
                            {t(lang, playing ? "edit.pause_preview" : "edit.preview_cut")}
                        </button>
                        <button
                            type="submit"
                            disabled={processing}
                            className="accent-solid flex w-full items-center justify-center gap-2 rounded-md px-4 py-3 text-sm font-bold disabled:opacity-50"
                        >
                            {processing ? (
                                <Loader2 className="h-4 w-4 animate-spin" />
                            ) : (
                                <Scissors className="h-4 w-4" />
                            )}
                            {processing ? "Processing with FFmpeg..." : t(lang, "edit.export_title")}
                        </button>
                    </form>
                </div>
            </div>
        </AppLayout>
    );
}
