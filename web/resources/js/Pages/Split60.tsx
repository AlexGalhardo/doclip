import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { Loader2, Play, Timer } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { LibraryPicker } from "../components/LibraryPicker";
import { MediaPreview, SeekRequest } from "../components/MediaPreview";
import { useFilmstrip } from "../filmstrip";
import { pathOf } from "../playerQueue";
import { closeIfSource, sessionAssetOn } from "../playerSession";
import {
    SPLIT_CHUNK_SECS,
    SplitPart,
    filmstripIndexAt,
    isShortPart,
    planSplitParts,
    requestedAssetId,
} from "../studio";
import {
    Category,
    MAX_DURATION_SECS,
    MediaAsset,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    pushToast,
    sanitizeFilename,
    splitPartStem,
} from "../types";
import { Lang, normalizeLang, t } from "../i18n";
import { apiJson, jsonBody, showError } from "../api";

interface Split60Props {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

const FIELD = "w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white";
const LABEL = "block text-xs font-semibold text-slate-400";

function splitSummary(lang: Lang, parts: readonly SplitPart[]): string {
    const last = parts[parts.length - 1];
    const total = String(parts.length);
    if (!last || !isShortPart(last)) {
        return t(lang, "split.summary_even").replace("{n}", total);
    }
    return t(lang, "split.summary")
        .replace("{n}", total)
        .replace("{full}", String(parts.length - 1))
        .replace("{last}", String(Math.round(last.duration)));
}

export default function Split60({ vaults, assets, categories }: Split60Props) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const videoAssets = useMemo(
        () => assets.filter((a) => a.format.toLowerCase() === "mp4"),
        [assets]
    );
    // The video asked for by History, or else the long one already playing from this screen.
    const [initialAsset] = useState<MediaAsset | null>(() => {
        const requested = requestedAssetId(url);
        const playing = sessionAssetOn(videoAssets, pathOf(url));
        return (
            videoAssets.find((a) => a.id === requested) ??
            (playing && playing.duration_secs > SPLIT_CHUNK_SECS ? playing : null)
        );
    });

    const [sourceMode, setSourceMode] = useState<"vault" | "upload">("vault");
    const [selectedAssetId, setSelectedAssetId] = useState<number>(initialAsset?.id ?? 0);
    const [uploadedFile, setUploadedFile] = useState<File | null>(null);
    const [localPreviewUrl, setLocalPreviewUrl] = useState<string | null>(null);
    const [localMeta, setLocalMeta] = useState({ duration: 0, width: 0, height: 0 });

    const [baseName, setBaseName] = useState(initialAsset?.title ?? "");
    const [targetVaultId, setTargetVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);

    const [excluded, setExcluded] = useState<ReadonlySet<number>>(new Set());
    const [viewingPart, setViewingPart] = useState<number | null>(null);
    const [seekRequest, setSeekRequest] = useState<SeekRequest | null>(null);
    const [splitting, setSplitting] = useState(false);
    const [generatedClips, setGeneratedClips] = useState<MediaAsset[]>([]);
    const [activeClip, setActiveClip] = useState<MediaAsset | null>(null);

    const selectedAsset = useMemo(
        () => videoAssets.find((a) => a.id === selectedAssetId) ?? null,
        [videoAssets, selectedAssetId]
    );

    const uploading = sourceMode === "upload";
    const activeDuration = uploading ? localMeta.duration : (selectedAsset?.duration_secs ?? 0);
    const sourceUrl = uploading
        ? localPreviewUrl
        : selectedAsset
          ? `/media/${selectedAsset.id}`
          : null;
    const parts = useMemo(() => planSplitParts(activeDuration), [activeDuration]);
    const chosen = parts.filter((part) => !excluded.has(part.index)).map((part) => part.index);
    const viewed = parts.find((part) => part.index === viewingPart) ?? null;
    const prefix = sanitizeFilename(
        baseName.trim() || selectedAsset?.title || "reels_clip",
        "reels_clip"
    );
    const frames = useFilmstrip(
        uploading ? null : (selectedAsset?.id ?? null),
        uploading ? localPreviewUrl : null,
        activeDuration
    );

    const resetSplit = () => {
        setExcluded(new Set());
        setViewingPart(null);
        setSeekRequest(null);
        setGeneratedClips([]);
        setActiveClip(null);
    };

    const selectAsset = (asset: MediaAsset) => {
        resetSplit();
        setSourceMode("vault");
        setSelectedAssetId(asset.id);
        setBaseName(asset.title);
    };

    const pickFile = (file: File) => {
        closeIfSource(localPreviewUrl);
        if (localPreviewUrl) URL.revokeObjectURL(localPreviewUrl);
        resetSplit();
        setSourceMode("upload");
        setUploadedFile(file);
        setLocalMeta({ duration: 0, width: 0, height: 0 });
        setLocalPreviewUrl(URL.createObjectURL(file));
        setBaseName(file.name.replace(/\.[^.]+$/, ""));
    };

    const viewPart = (part: SplitPart) => {
        if (!sourceUrl) return;
        setActiveClip(null);
        setViewingPart(part.index);
        setSeekRequest({
            time: part.start,
            autoPlay: true,
            src: sourceUrl,
            nonce: Date.now() + Math.random(),
        });
    };

    const playFullVideo = () => {
        setViewingPart(null);
        setSeekRequest({ time: 0, autoPlay: true, nonce: Date.now() + Math.random() });
    };

    const toggleChecked = (index: number, checked: boolean) => {
        const next = new Set(excluded);
        if (checked) next.delete(index);
        else next.add(index);
        setExcluded(next);
    };

    const runSplit = async () => {
        setSplitting(true);
        setGeneratedClips([]);
        setActiveClip(null);
        // Omitted when nothing is unchecked, so the server stays the authority on the plan.
        const subset = excluded.size > 0 ? chosen : undefined;

        try {
            let request: { path: string; init: RequestInit };
            if (uploading) {
                if (!uploadedFile) {
                    pushToast("warning", t(lang, "split.pick_hint"));
                    return;
                }
                const form = new FormData();
                form.append("video", uploadedFile);
                form.append("base_name", baseName);
                form.append("vault_id", String(targetVaultId));
                if (categoryId) form.append("category_id", String(categoryId));
                if (subset) form.append("parts", subset.join(","));
                request = {
                    path: "/api/v1/split-60s/upload",
                    init: { method: "POST", body: form },
                };
            } else {
                if (!selectedAsset) {
                    pushToast("warning", t(lang, "split.pick_hint"));
                    return;
                }
                request = {
                    path: "/api/v1/split-60s",
                    init: jsonBody("POST", {
                        asset_id: selectedAsset.id,
                        base_name: baseName || selectedAsset.title,
                        vault_id: targetVaultId,
                        category_id: categoryId || null,
                        parts: subset,
                    }),
                };
            }

            const { assets: clips, failed } = await apiJson<{
                assets: MediaAsset[];
                failed: number;
            }>(request.path, request.init);
            setViewingPart(null);
            setGeneratedClips(clips);
            setActiveClip(clips[0] ?? null);
            pushToast("success", t(lang, "split.saved").replace("{n}", String(clips.length)));
            if (failed > 0) {
                pushToast("error", t(lang, "split.failed").replace("{n}", String(failed)));
            }
            router.reload({ only: ["assets", "vaults"] });
        } catch (error) {
            showError(lang, error);
        } finally {
            setSplitting(false);
        }
    };

    const generateLabel =
        chosen.length === 1
            ? t(lang, "split.generate_one")
            : t(lang, "split.generate").replace("{n}", String(chosen.length));

    return (
        <AppLayout active="split60" title={t(lang, "nav.split60")} subtitle={t(lang, "split.intro")}>
            <div className="studio @container">
                <div className="grid items-start gap-4 @2xl:grid-cols-[minmax(13rem,1fr)_minmax(0,2.4fr)] @6xl:grid-cols-[minmax(15rem,1fr)_minmax(0,2.35fr)_minmax(17rem,1.1fr)]">
                    <LibraryPicker
                        lang={lang}
                        assets={assets}
                        vaults={vaults}
                        selectedId={selectedAssetId}
                        longerThan={SPLIT_CHUNK_SECS}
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
                        {activeClip ? (
                            <MediaPreview tall asset={activeClip} queue={generatedClips} />
                        ) : sourceUrl ? (
                            <MediaPreview
                                tall
                                asset={uploading ? null : selectedAsset}
                                queue={videoAssets}
                                localUrl={uploading ? localPreviewUrl : null}
                                localName={uploadedFile?.name}
                                localSizeBytes={uploading ? uploadedFile?.size : undefined}
                                localDuration={uploading ? localMeta.duration : undefined}
                                localWidth={uploading ? localMeta.width : undefined}
                                localHeight={uploading ? localMeta.height : undefined}
                                trimRange={viewed ? { start: viewed.start, end: viewed.end } : null}
                                seekRequest={seekRequest}
                                onUserSeek={() => setViewingPart(null)}
                                onMetadataLoaded={setLocalMeta}
                            />
                        ) : (
                            <div className="flex aspect-video items-center justify-center rounded-md bg-black p-6 text-center text-sm text-white">
                                {t(lang, "split.pick_hint")}
                            </div>
                        )}

                        {viewed && !activeClip && (
                            <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
                                <span className="font-semibold text-white">
                                    {t(lang, "split.viewing").replace(
                                        "{n}",
                                        String(viewed.index).padStart(2, "0")
                                    )}
                                </span>
                                <button
                                    type="button"
                                    onClick={playFullVideo}
                                    className="rounded-md border border-slate-700 bg-slate-950 px-3 py-1.5 font-semibold text-slate-200 hover:bg-slate-800"
                                >
                                    {t(lang, "split.full_video")}
                                </button>
                            </div>
                        )}

                        <div className="space-y-2 rounded-md border border-slate-800 bg-slate-900/70 p-3">
                            <h3 className="text-sm font-bold text-white">
                                {t(lang, "split.strip_title")}
                            </h3>
                            {parts.length === 0 ? (
                                <p className="text-xs text-slate-400">
                                    {activeDuration > MAX_DURATION_SECS
                                        ? "This video exceeds the strict 2-hour (7200s) ceiling."
                                        : t(lang, "split.pick_hint")}
                                </p>
                            ) : (
                                <>
                                    <ol className="flex max-h-48 flex-wrap gap-1 overflow-y-auto p-1">
                                        {parts.map((part) => {
                                            const checked = !excluded.has(part.index);
                                            const frame =
                                                frames[
                                                    filmstripIndexAt(
                                                        activeDuration,
                                                        part.start + part.duration / 2
                                                    )
                                                ];
                                            const number = String(part.index).padStart(2, "0");
                                            return (
                                                <li
                                                    key={part.index}
                                                    className="max-w-24 min-w-10 flex-1"
                                                >
                                                    <button
                                                        type="button"
                                                        onClick={() => viewPart(part)}
                                                        aria-label={`${t(lang, "split.view")} ${number}`}
                                                        className="block w-full space-y-1 rounded text-left"
                                                    >
                                                        <span
                                                            className={`block h-14 overflow-hidden rounded bg-slate-800 ${
                                                                checked ? "" : "opacity-35"
                                                            }`}
                                                        >
                                                            {frame && (
                                                                <img
                                                                    key={frame}
                                                                    src={frame}
                                                                    alt=""
                                                                    className="h-full w-full object-cover"
                                                                />
                                                            )}
                                                        </span>
                                                        <span
                                                            className={`block h-1.5 rounded-full ${
                                                                !checked
                                                                    ? "bg-neutral-500/40"
                                                                    : isShortPart(part)
                                                                      ? "bg-[#f5b942]"
                                                                      : "bg-[var(--accent)]"
                                                            }`}
                                                        />
                                                        <span className="block text-xs font-semibold text-slate-400">
                                                            {number}
                                                        </span>
                                                    </button>
                                                </li>
                                            );
                                        })}
                                    </ol>
                                    <p className="text-xs text-slate-400">
                                        {splitSummary(lang, parts)}
                                    </p>
                                </>
                            )}
                        </div>

                        {generatedClips.length > 0 && (
                            <div className="space-y-2 rounded-md border border-slate-700 bg-slate-900/70 p-3">
                                <div className="text-sm font-bold text-white">
                                    {t(lang, "split.saved").replace(
                                        "{n}",
                                        String(generatedClips.length)
                                    )}
                                </div>
                                <div className="max-h-56 space-y-1.5 overflow-y-auto">
                                    {generatedClips.map((clip) => (
                                        <button
                                            key={clip.id}
                                            type="button"
                                            aria-pressed={activeClip?.id === clip.id}
                                            onClick={() => setActiveClip(clip)}
                                            className={`flex w-full items-center justify-between gap-3 rounded-md border px-3 py-2 text-left text-xs ${
                                                activeClip?.id === clip.id
                                                    ? "accent-soft"
                                                    : "border-slate-800 bg-slate-950 hover:border-slate-700"
                                            }`}
                                        >
                                            <span className="truncate font-semibold">
                                                {clip.file_name}
                                            </span>
                                            <span className="flex shrink-0 items-center gap-2 text-slate-400">
                                                {formatDuration(clip.duration_secs)} ·{" "}
                                                {formatBytes(clip.size_bytes, lang)} · {clip.created_at}
                                                <Play className="h-3.5 w-3.5" />
                                            </span>
                                        </button>
                                    ))}
                                </div>
                            </div>
                        )}
                    </div>

                    <form
                        onSubmit={(e) => {
                            e.preventDefault();
                            void runSplit();
                        }}
                        className="space-y-3 rounded-md border border-slate-800 bg-slate-900/70 p-4 @2xl:col-start-2 @6xl:col-start-3"
                    >
                        <div>
                            <h2 className="text-base font-bold text-white">
                                {t(lang, "split.parts_title")}
                            </h2>
                            <p className="text-xs text-slate-400">
                                {t(lang, "split.uncheck_hint")}
                            </p>
                        </div>
                        <ul className="max-h-[min(24rem,50vh)] overflow-y-auto">
                            {parts.map((part) => {
                                const checked = !excluded.has(part.index);
                                return (
                                    <li
                                        key={part.index}
                                        className="flex items-center gap-3 border-b border-slate-800 px-1 py-2"
                                    >
                                        <input
                                            type="checkbox"
                                            checked={checked}
                                            onChange={(e) =>
                                                toggleChecked(part.index, e.target.checked)
                                            }
                                            aria-label={t(lang, "split.include").replace(
                                                "{n}",
                                                String(part.index)
                                            )}
                                            className="h-4 w-4 shrink-0"
                                        />
                                        <div className="min-w-0 flex-1">
                                            <div
                                                className={`truncate text-sm font-semibold ${
                                                    checked ? "text-white" : "text-slate-500"
                                                }`}
                                            >
                                                {splitPartStem(prefix, part.index, parts.length)}
                                            </div>
                                            <div className="font-mono text-xs text-slate-400">
                                                {formatDuration(part.start)} –{" "}
                                                {formatDuration(part.end)}
                                            </div>
                                        </div>
                                        <button
                                            type="button"
                                            onClick={() => viewPart(part)}
                                            className="shrink-0 rounded-md border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-800"
                                        >
                                            {t(lang, "split.view")}
                                        </button>
                                    </li>
                                );
                            })}
                        </ul>

                        <label className={LABEL}>
                            {t(lang, "split.base_name")}
                            <input
                                type="text"
                                value={baseName}
                                onChange={(e) => setBaseName(e.target.value)}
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

                        <button
                            type="submit"
                            disabled={splitting || chosen.length === 0}
                            className="accent-solid flex w-full items-center justify-center gap-2 rounded-md px-4 py-3 text-sm font-bold disabled:opacity-50"
                        >
                            {splitting ? (
                                <Loader2 className="h-4 w-4 animate-spin" />
                            ) : (
                                <Timer className="h-4 w-4" />
                            )}
                            {splitting ? "Splitting into 60s clips..." : generateLabel}
                        </button>
                    </form>
                </div>
            </div>
        </AppLayout>
    );
}
