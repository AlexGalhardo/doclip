import React, { useMemo, useState } from "react";
import { Link, router, usePage } from "@inertiajs/react";
import { Check, Library, Loader2, Pause, Play } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { CropOverlay, MediaPreview, SeekRequest } from "../components/MediaPreview";
import { TrimTimeline } from "../components/TrimTimeline";
import { SourceStrip } from "../components/studio/SourceStrip";
import { VideoPicker, clipFacts } from "../components/studio/VideoPicker";
import { Button, buttonClass } from "../components/ui/Button";
import { Field, Select } from "../components/ui/Field";
import { MiniRoom, Panel } from "../components/ui/Panel";
import { StatusBar } from "../components/ui/StatusBar";
import { cx } from "../components/ui/cx";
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
    MAX_ASSET_NAME_LEN,
    MIN_ASSET_NAME_LEN,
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
import { isAudioClip, categoryTitle } from "../library";

interface EditVideoProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

/** The video being edited: one of the library, or a file of this computer. */
type Source = { kind: "library"; id: number } | { kind: "file"; file: File; url: string };

/** Shape of each framing button, as a box in a 36 × 30 space. */
const SHAPES: Record<CropFormatId, { width: number; height: number }> = {
    original: { width: 34, height: 20 },
    "9:16": { width: 17, height: 30 },
    "1:1": { width: 25, height: 25 },
    "16:9": { width: 36, height: 20 },
    free: { width: 28, height: 24 },
};

export default function EditVideo({ vaults, assets, categories }: EditVideoProps) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const videoAssets = useMemo(() => assets.filter((a) => !isAudioClip(a)), [assets]);
    // The video asked for by another screen, or else the one already playing from this screen.
    const [initialAsset] = useState<MediaAsset | null>(() => {
        const requested = requestedAssetId(url);
        return (
            videoAssets.find((a) => a.id === requested) ??
            sessionAssetOn(videoAssets, pathOf(url))
        );
    });

    const [source, setSource] = useState<Source | null>(
        initialAsset ? { kind: "library", id: initialAsset.id } : null
    );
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

    const file = source?.kind === "file" ? source : null;
    const selectedAsset =
        source?.kind === "library" ? (videoAssets.find((a) => a.id === source.id) ?? null) : null;
    const activeWidth = file ? localMeta.width : (selectedAsset?.width ?? 0);
    const activeHeight = file ? localMeta.height : (selectedAsset?.height ?? 0);
    const activeDuration = file ? localMeta.duration : (selectedAsset?.duration_secs ?? 0);
    const working = file !== null || selectedAsset !== null;

    const frames = useFilmstrip(selectedAsset?.id ?? null, file?.url ?? null, activeDuration);

    const startSecs = Math.max(0, parseTimestamp(startTime) ?? 0);
    const endSecs = Math.min(
        activeDuration > 0 ? activeDuration : Math.max(startSecs, 1),
        parseTimestamp(endTime) ?? activeDuration
    );
    const format = cropFormat(cropRect, activeWidth, activeHeight);
    const times = trimFields(startTime, endTime, activeDuration);
    const trimmed = times.start_time !== "" || times.end_time !== "";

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

    const releaseFile = () => {
        if (!file) return;
        closeIfSource(file.url);
        URL.revokeObjectURL(file.url);
    };

    const selectAsset = (asset: MediaAsset) => {
        releaseFile();
        resetEdit();
        setSource({ kind: "library", id: asset.id });
        setEndTime(formatTimestamp(asset.duration_secs));
        setOutputName(`${asset.title}_edit`);
    };

    const pickFile = (picked: File) => {
        releaseFile();
        resetEdit();
        setLocalMeta({ duration: 0, width: 0, height: 0 });
        setSource({ kind: "file", file: picked, url: URL.createObjectURL(picked) });
        setEndTime("");
        setOutputName(picked.name.replace(/\.[^.]+$/, "") + "_edit");
    };

    const changeVideo = () => {
        releaseFile();
        resetEdit();
        setSource(null);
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
        if (!enableCrop && !trimmed) {
            pushToast("warning", t(lang, "edit.nothing_changed"));
            return;
        }
        const crop = {
            crop_x: cropRect?.x ?? 0,
            crop_y: cropRect?.y ?? 0,
            crop_w: cropRect?.width ?? 0,
            crop_h: cropRect?.height ?? 0,
        };
        setProcessing(true);
        try {
            let request: { path: string; init: RequestInit };
            if (file) {
                const form = new FormData();
                form.append("video", file.file);
                form.append("start_time", times.start_time);
                form.append("end_time", times.end_time);
                form.append("enable_crop", enableCrop ? "1" : "0");
                for (const [name, value] of Object.entries(crop)) form.append(name, String(value));
                form.append("output_name", outputName);
                form.append("vault_id", String(targetVaultId));
                if (categoryId) form.append("category_id", String(categoryId));
                request = {
                    path: "/api/v1/edit-video/upload",
                    init: { method: "POST", body: form },
                };
            } else {
                if (!selectedAsset) return;
                request = {
                    path: "/api/v1/edit-video",
                    init: jsonBody("POST", {
                        asset_id: selectedAsset.id,
                        ...times,
                        enable_crop: enableCrop,
                        ...crop,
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
                `${t(lang, "edit.saved").replace("{name}", () => asset.file_name)} (${formatBytes(asset.size_bytes, lang)})`
            );
            router.reload({ only: ["assets", "vaults"] });
        } catch (error) {
            showError(lang, error);
        } finally {
            setProcessing(false);
        }
    };

    const cutLength = formatDuration(Math.max(0, endSecs - startSecs));
    const saveLabel = processing
        ? t(lang, "edit.saving")
        : trimmed
          ? t(lang, "edit.save").replace("{t}", cutLength)
          : t(lang, "edit.save_clip");
    const facts = selectedAsset
        ? [formatDuration(selectedAsset.duration_secs), clipFacts(lang, selectedAsset)].join(" · ")
        : [
              t(lang, "picker.local"),
              formatDuration(localMeta.duration),
              `${localMeta.width}×${localMeta.height}`,
          ].join(" · ");

    return (
        <AppLayout
            active="edit"
            title={t(lang, "nav.edit_video")}
            subtitle={t(lang, working ? "edit.intro" : "edit.pick_intro")}
            fill={working}
        >
            {!working ? (
                <VideoPicker
                    lang={lang}
                    assets={assets}
                    vaults={vaults}
                    selectedId={initialAsset?.id ?? 0}
                    onSelect={selectAsset}
                    onUpload={pickFile}
                />
            ) : (
                <div className="@container h-full min-h-0 overflow-y-auto">
                    <div className="grid gap-4 @min-[60rem]:h-full @min-[60rem]:min-h-[34rem] @min-[60rem]:grid-cols-[minmax(0,1fr)_clamp(21rem,22cqw,32.5rem)] @min-[60rem]:grid-rows-[minmax(0,1fr)] @min-[91rem]:gap-5">
                        <div className="flex min-h-0 min-w-0 flex-col gap-4">
                            <div className="shrink-0">
                            <SourceStrip
                                lang={lang}
                                image={
                                    selectedAsset?.thumbnail_path
                                        ? `/thumb/${selectedAsset.id}`
                                        : null
                                }
                                title={selectedAsset?.title ?? file?.file.name ?? ""}
                                facts={facts}
                                onChange={changeVideo}
                            />
                            </div>

                            <div className="h-[60dvh] shrink-0 overflow-hidden rounded-panel bg-[#000] @min-[60rem]:h-auto @min-[60rem]:min-h-[14rem] @min-[60rem]:flex-1">
                                <MediaPreview
                                    asset={file ? null : selectedAsset}
                                    queue={videoAssets}
                                    localUrl={file?.url ?? null}
                                    localName={file?.file.name}
                                    localDuration={file ? localMeta.duration : undefined}
                                    localWidth={activeWidth}
                                    localHeight={activeHeight}
                                    cropOverlay={cropRect}
                                    interactiveCrop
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
                                />
                            </div>

                            <div className="shrink-0">
                            <TrimTimeline
                                lang={lang}
                                duration={activeDuration}
                                start={startSecs}
                                end={endSecs}
                                playhead={playbackTime}
                                frames={frames}
                                onTrim={trim}
                                actions={
                                    <>
                                        <Button
                                            size="sm"
                                            variant="quiet"
                                            onClick={() =>
                                                setStartTime(formatTimestamp(playbackTime))
                                            }
                                        >
                                            {t(lang, "edit.mark_start")}
                                        </Button>
                                        <Button
                                            size="sm"
                                            variant="quiet"
                                            onClick={() => setEndTime(formatTimestamp(playbackTime))}
                                        >
                                            {t(lang, "edit.mark_end")}
                                        </Button>
                                    </>
                                }
                            />
                            </div>

                        </div>

                        <Panel className="flex min-h-0 flex-col p-5" aria-label={t(lang, "edit.new_clip")}>
                            <form
                                onSubmit={(event) => {
                                    event.preventDefault();
                                    void runEdit();
                                }}
                                className="flex min-h-0 flex-1 flex-col gap-3"
                            >
                                <h2 className="text-section font-bold">{t(lang, "edit.new_clip")}</h2>
                                {/* The fields scroll on a short window; the buttons stay at the bottom. */}
                                <div className="-mx-1 flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-1 py-0.5">
                                <fieldset>
                                    <legend className="mb-2 text-label font-semibold text-muted">
                                        {t(lang, "edit.framing")}
                                    </legend>
                                    <div className="grid grid-cols-[repeat(5,minmax(max-content,1fr))] gap-1.5">
                                        {CROP_FORMATS.map((item) => {
                                            const pressed = format === item.id;
                                            const shape = SHAPES[item.id];
                                            return (
                                                <button
                                                    key={item.id}
                                                    type="button"
                                                    aria-pressed={pressed}
                                                    onClick={() => chooseFormat(item.id)}
                                                    className={cx(
                                                        "flex cursor-pointer flex-col items-center gap-2 rounded-control border px-1 py-2 text-label",
                                                        pressed
                                                            ? "border-accent bg-accent-soft font-semibold text-fg"
                                                            : "border-line bg-canvas text-muted hover:text-fg"
                                                    )}
                                                >
                                                    <span
                                                        aria-hidden="true"
                                                        className="flex h-8 items-center justify-center"
                                                    >
                                                        <span
                                                            className={cx(
                                                                "block rounded-sm border-2",
                                                                pressed ? "border-accent" : "border-current"
                                                            )}
                                                            style={{
                                                                width: `${shape.width / 16}rem`,
                                                                height: `${shape.height / 16}rem`,
                                                            }}
                                                        />
                                                    </span>
                                                    {item.ratio
                                                        ? item.id
                                                        : t(lang, `edit.format_${item.id}`)}
                                                </button>
                                            );
                                        })}
                                    </div>
                                </fieldset>
                                <div className="grid grid-cols-2 gap-3">
                                    <Field
                                        label={t(lang, "edit.start")}
                                        value={startTime}
                                        onChange={(e) => setStartTime(e.target.value)}
                                        placeholder="00:00"
                                        inputClassName="tabular-nums"
                                    />
                                    <Field
                                        label={t(lang, "edit.end")}
                                        value={endTime}
                                        onChange={(e) => setEndTime(e.target.value)}
                                        placeholder="00:30"
                                        inputClassName="tabular-nums"
                                    />
                                </div>
                                <Field
                                    label={t(lang, "form.name")}
                                    required
                                    minLength={MIN_ASSET_NAME_LEN}
                                    maxLength={MAX_ASSET_NAME_LEN}
                                    value={outputName}
                                    onChange={(e) => setOutputName(e.target.value)}
                                />
                                <Select
                                    label={t(lang, "lib.playlist")}
                                    value={targetVaultId}
                                    onChange={(e) => setTargetVaultId(Number(e.target.value))}
                                >
                                    {vaults.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            {v.name}
                                        </option>
                                    ))}
                                </Select>
                                <Select
                                    label={t(lang, "lib.category")}
                                    value={categoryId}
                                    onChange={(e) => setCategoryId(Number(e.target.value))}
                                >
                                    {categories.map((category) => (
                                        <option key={category.id} value={category.id}>
                                            {categoryTitle(category.name)}
                                        </option>
                                    ))}
                                </Select>
                                </div>
                                <Button
                                    icon={playing ? Pause : Play}
                                    disabled={activeDuration <= 0.1}
                                    onClick={() =>
                                        seek(
                                            playing
                                                ? { time: startSecs, pause: true }
                                                : { time: startSecs, autoPlay: true }
                                        )
                                    }
                                >
                                    {t(lang, playing ? "edit.pause_preview" : "edit.preview_cut")}
                                </Button>
                                <Button
                                    type="submit"
                                    variant="primary"
                                    icon={processing ? undefined : Check}
                                    disabled={processing || vaults.length === 0}
                                    className="h-14"
                                >
                                    {processing && (
                                        <Loader2
                                            aria-hidden="true"
                                            className="size-5 motion-safe:animate-spin"
                                        />
                                    )}
                                    {saveLabel}
                                </Button>
                            </form>
                            <MiniRoom />
                        </Panel>
                    </div>
                            {resultAsset && (
                                <Panel className="mt-4 flex flex-col gap-3 p-4">
                                    <StatusBar
                                        tone="ok"
                                        action={
                                            <Link
                                                href={`/biblioteca?vault_id=${resultAsset.vault_id}&asset_id=${resultAsset.id}`}
                                                className={buttonClass("quiet", "sm")}
                                            >
                                                <Library aria-hidden="true" className="size-4" />
                                                {t(lang, "dl.show_in_library")}
                                            </Link>
                                        }
                                    >
                                        {t(lang, "edit.saved").replace(
                                            "{name}",
                                            () => resultAsset.file_name
                                        )}{" "}
                                        ({formatBytes(resultAsset.size_bytes, lang)})
                                    </StatusBar>
                                    <div className="mx-auto w-full max-w-[40rem]">
                                        <MediaPreview asset={resultAsset} />
                                    </div>
                                </Panel>
                            )}
                </div>
            )}
        </AppLayout>
    );
}
