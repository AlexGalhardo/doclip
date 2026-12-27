import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { Loader2, Play, Timer } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview, SeekRequest } from "../components/MediaPreview";
import { SourceStrip } from "../components/studio/SourceStrip";
import { VideoPicker, clipFacts } from "../components/studio/VideoPicker";
import { Button } from "../components/ui/Button";
import { Dialog } from "../components/ui/Dialog";
import { Field, Select } from "../components/ui/Field";
import { MiniRoom, Panel } from "../components/ui/Panel";
import { StatusBar } from "../components/ui/StatusBar";
import { cx } from "../components/ui/cx";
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
import { normalizeLang, t } from "../i18n";
import { apiJson, jsonBody, showError } from "../api";
import { isAudioClip, categoryTitle } from "../library";

interface Split60Props {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

/** The video being split: one of the library, or a file of this computer. */
type Source = { kind: "library"; id: number } | { kind: "file"; file: File; url: string };

/** What the player dialog shows. */
type Watching =
    | { kind: "part"; part: SplitPart }
    | { kind: "video" }
    | { kind: "clip"; clip: MediaAsset };

export default function Split60({ vaults, assets, categories }: Split60Props) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const videoAssets = useMemo(() => assets.filter((a) => !isAudioClip(a)), [assets]);
    // The video asked for by another screen, or else the long one already playing from this screen.
    const [initialAsset] = useState<MediaAsset | null>(() => {
        const requested = requestedAssetId(url);
        const playing = sessionAssetOn(videoAssets, pathOf(url));
        return (
            videoAssets.find((a) => a.id === requested) ??
            (playing && playing.duration_secs > SPLIT_CHUNK_SECS ? playing : null)
        );
    });

    const [source, setSource] = useState<Source | null>(
        initialAsset ? { kind: "library", id: initialAsset.id } : null
    );
    const [localMeta, setLocalMeta] = useState({ duration: 0, width: 0, height: 0 });
    const [baseName, setBaseName] = useState(initialAsset?.title ?? "");
    const [targetVaultId, setTargetVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);
    const [excluded, setExcluded] = useState<ReadonlySet<number>>(new Set());
    const [watching, setWatching] = useState<Watching | null>(null);
    const [seekRequest, setSeekRequest] = useState<SeekRequest | null>(null);
    const [splitting, setSplitting] = useState(false);
    const [generatedClips, setGeneratedClips] = useState<MediaAsset[]>([]);

    const file = source?.kind === "file" ? source : null;
    const selectedAsset =
        source?.kind === "library" ? (videoAssets.find((a) => a.id === source.id) ?? null) : null;
    const working = file !== null || selectedAsset !== null;
    const activeDuration = file ? localMeta.duration : (selectedAsset?.duration_secs ?? 0);
    const sourceUrl = file ? file.url : selectedAsset ? `/media/${selectedAsset.id}` : null;
    const parts = useMemo(() => planSplitParts(activeDuration), [activeDuration]);
    const chosen = parts.filter((part) => !excluded.has(part.index)).map((part) => part.index);
    const prefix = sanitizeFilename(
        baseName.trim() || selectedAsset?.title || "reels_clip",
        "reels_clip"
    );
    const frames = useFilmstrip(selectedAsset?.id ?? null, file?.url ?? null, activeDuration);

    const resetSplit = () => {
        setExcluded(new Set());
        setWatching(null);
        setSeekRequest(null);
        setGeneratedClips([]);
    };

    const releaseFile = () => {
        if (!file) return;
        closeIfSource(file.url);
        URL.revokeObjectURL(file.url);
    };

    const selectAsset = (asset: MediaAsset) => {
        releaseFile();
        resetSplit();
        setSource({ kind: "library", id: asset.id });
        setBaseName(asset.title);
    };

    const pickFile = (picked: File) => {
        releaseFile();
        resetSplit();
        setLocalMeta({ duration: 0, width: 0, height: 0 });
        setSource({ kind: "file", file: picked, url: URL.createObjectURL(picked) });
        setBaseName(picked.name.replace(/\.[^.]+$/, ""));
    };

    const changeVideo = () => {
        releaseFile();
        resetSplit();
        setSource(null);
    };

    const watch = (next: Watching) => {
        setWatching(next);
        setSeekRequest(
            next.kind === "clip" || !sourceUrl
                ? null
                : {
                      time: next.kind === "part" ? next.part.start : 0,
                      autoPlay: true,
                      src: sourceUrl,
                      nonce: Date.now() + Math.random(),
                  }
        );
    };

    const stopWatching = () => {
        const shown = watching?.kind === "clip" ? `/media/${watching.clip.id}` : sourceUrl;
        closeIfSource(shown);
        setWatching(null);
    };

    const setIncluded = (index: number, included: boolean) => {
        const next = new Set(excluded);
        if (included) next.delete(index);
        else next.add(index);
        setExcluded(next);
    };

    const runSplit = async () => {
        setSplitting(true);
        setGeneratedClips([]);
        // Omitted when nothing is unchecked, so the server stays the authority on the plan.
        const subset = excluded.size > 0 ? chosen : undefined;

        try {
            let request: { path: string; init: RequestInit };
            if (file) {
                const form = new FormData();
                form.append("video", file.file);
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
            setGeneratedClips(clips);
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

    const submitLabel = splitting
        ? t(lang, "split.splitting")
        : chosen.length === 1
          ? t(lang, "split.generate_one")
          : t(lang, "split.generate").replace("{n}", String(chosen.length));
    const gives = t(lang, "split.gives").replace("{n}", String(parts.length));
    const facts = [
        selectedAsset ? formatDuration(selectedAsset.duration_secs) : t(lang, "picker.local"),
        selectedAsset ? clipFacts(lang, selectedAsset) : formatDuration(localMeta.duration),
        parts.length > 0 ? gives : "",
    ]
        .filter(Boolean)
        .join(" · ");
    const last = parts.at(-1);

    return (
        <AppLayout
            active="split60"
            title={t(lang, "nav.split60")}
            subtitle={t(lang, working ? "split.intro" : "split.pick_hint")}
            fill={working}
        >
            {!working ? (
                <VideoPicker
                    lang={lang}
                    assets={assets}
                    vaults={vaults}
                    selectedId={initialAsset?.id ?? 0}
                    longerThan={SPLIT_CHUNK_SECS}
                    onSelect={selectAsset}
                    onUpload={pickFile}
                />
            ) : (
                <div className="@container h-full min-h-0 overflow-y-auto">
                    {/* A file says its own length only once the browser has opened it. */}
                    {file && localMeta.duration === 0 && (
                        <div className="hidden">
                            <MediaPreview
                                localUrl={file.url}
                                localName={file.file.name}
                                onMetadataLoaded={setLocalMeta}
                            />
                        </div>
                    )}
                    <div className="grid gap-4 @min-[60rem]:h-full @min-[60rem]:min-h-[34rem] @min-[60rem]:grid-cols-[minmax(0,1fr)_clamp(21rem,21cqw,30rem)] @min-[60rem]:grid-rows-[minmax(0,1fr)] @min-[91rem]:gap-5">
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
                            >
                                <Button
                                    variant="quiet"
                                    icon={Play}
                                    onClick={() => watch({ kind: "video" })}
                                >
                                    {t(lang, "split.full_video")}
                                </Button>
                            </SourceStrip>
                            </div>

                            <Panel className="@container/parts flex min-h-[18rem] flex-1 flex-col p-5">
                                <div className="flex flex-wrap items-center gap-x-5 gap-y-2">
                                    <h2 className="text-body font-semibold">
                                        {t(lang, "split.parts_title")}
                                    </h2>
                                    {parts.length > 0 && (
                                        <>
                                            <p role="status" className="text-support text-muted">
                                                {t(lang, "split.marked")
                                                    .replace("{n}", String(chosen.length))
                                                    .replace("{total}", String(parts.length))}
                                            </p>
                                            <Button
                                                variant="quiet"
                                                size="sm"
                                                className="ml-auto"
                                                onClick={() =>
                                                    setExcluded(
                                                        chosen.length === 0
                                                            ? new Set()
                                                            : new Set(parts.map((p) => p.index))
                                                    )
                                                }
                                            >
                                                {t(
                                                    lang,
                                                    chosen.length === 0 ? "split.all" : "split.none"
                                                )}
                                            </Button>
                                        </>
                                    )}
                                </div>

                                {parts.length === 0 ? (
                                    <p className="py-8 text-center text-support text-muted">
                                        {t(
                                            lang,
                                            activeDuration > MAX_DURATION_SECS
                                                ? "split.too_long"
                                                : "split.pick_hint"
                                        )}
                                    </p>
                                ) : (
                                    <ol className="-mx-1 mt-3 grid min-h-0 flex-1 grid-cols-[repeat(auto-fill,minmax(12rem,1fr))] content-start gap-x-3.5 gap-y-4 overflow-y-auto p-1">
                                        {parts.map((part) => {
                                            const included = !excluded.has(part.index);
                                            const frame =
                                                frames[
                                                    filmstripIndexAt(
                                                        activeDuration,
                                                        part.start + part.duration / 2
                                                    )
                                                ];
                                            const stem = splitPartStem(
                                                prefix,
                                                part.index,
                                                parts.length
                                            );
                                            return (
                                                <li key={part.index} className="min-w-0">
                                                    <div
                                                        className={cx(
                                                            "relative aspect-video overflow-hidden rounded-control border-2",
                                                            included ? "border-accent" : "border-transparent"
                                                        )}
                                                    >
                                                        <button
                                                            type="button"
                                                            onClick={() => watch({ kind: "part", part })}
                                                            aria-label={t(lang, "split.preview").replace(
                                                                "{n}",
                                                                String(part.index)
                                                            )}
                                                            title={stem}
                                                            className="block size-full cursor-pointer bg-raised"
                                                        >
                                                            {frame && (
                                                                <img
                                                                    key={frame}
                                                                    src={frame}
                                                                    alt=""
                                                                    className={cx(
                                                                        "size-full object-cover",
                                                                        !included && "opacity-30"
                                                                    )}
                                                                />
                                                            )}
                                                        </button>
                                                        <input
                                                            type="checkbox"
                                                            checked={included}
                                                            onChange={(e) =>
                                                                setIncluded(part.index, e.target.checked)
                                                            }
                                                            aria-label={t(lang, "split.include").replace(
                                                                "{n}",
                                                                String(part.index)
                                                            )}
                                                            className="absolute top-2 left-2 size-6 cursor-pointer accent-(--accent)"
                                                        />
                                                        <span className="pointer-events-none absolute right-1.5 bottom-1.5 rounded bg-[#000000cc] px-1.5 text-label font-semibold text-[#fff]">
                                                            {Math.round(part.duration)} s
                                                        </span>
                                                    </div>
                                                    <p className="mt-1.5 flex justify-between gap-2 text-support">
                                                        <span
                                                            className={cx(
                                                                "font-semibold",
                                                                !included && "text-dim"
                                                            )}
                                                        >
                                                            {t(lang, "split.part").replace(
                                                                "{n}",
                                                                String(part.index)
                                                            )}
                                                        </span>
                                                        <span className="text-muted tabular-nums">
                                                            {formatDuration(part.start)}
                                                        </span>
                                                    </p>
                                                </li>
                                            );
                                        })}
                                    </ol>
                                )}
                            </Panel>

                            {generatedClips.length > 0 && (
                                <Panel className="max-h-[30%] shrink-0 overflow-y-auto p-4">
                                    <h2 className="px-1 pb-2 text-body font-semibold">
                                        {t(lang, "split.new_list")}
                                    </h2>
                                    <ul className="flex flex-col gap-1">
                                        {generatedClips.map((clip) => (
                                            <li key={clip.id}>
                                                <button
                                                    type="button"
                                                    onClick={() => watch({ kind: "clip", clip })}
                                                    className="flex w-full cursor-pointer items-center justify-between gap-3 rounded-control px-3 py-2 text-left text-support hover:bg-raised"
                                                >
                                                    <span className="min-w-0 truncate font-semibold">
                                                        {clip.file_name}
                                                    </span>
                                                    <span className="flex shrink-0 items-center gap-2 text-muted">
                                                        {formatDuration(clip.duration_secs)} ·{" "}
                                                        {formatBytes(clip.size_bytes, lang)}
                                                        <Play aria-hidden="true" className="size-4" />
                                                    </span>
                                                </button>
                                            </li>
                                        ))}
                                    </ul>
                                </Panel>
                            )}
                        </div>

                        <Panel className="flex min-h-0 flex-col p-5" aria-label={t(lang, "split.new_clips")}>
                            <form
                                onSubmit={(event) => {
                                    event.preventDefault();
                                    void runSplit();
                                }}
                                className="flex min-h-0 flex-1 flex-col gap-3"
                            >
                                <h2 className="text-section font-bold">{t(lang, "split.new_clips")}</h2>
                                <div className="-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1 py-0.5">
                                <Field
                                    label={t(lang, "split.base_name")}
                                    hint={
                                        parts.length > 1
                                            ? `${splitPartStem(prefix, 1, parts.length)}, ${splitPartStem(prefix, 2, parts.length)}…`
                                            : undefined
                                    }
                                    value={baseName}
                                    onChange={(e) => setBaseName(e.target.value)}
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
                                {last && isShortPart(last) && (
                                    <StatusBar tone="info">
                                        {t(lang, "split.last_short").replace(
                                            "{n}",
                                            String(Math.round(last.duration))
                                        )}
                                    </StatusBar>
                                )}
                                </div>
                                <Button
                                    type="submit"
                                    variant="primary"
                                    icon={splitting ? undefined : Timer}
                                    disabled={splitting || chosen.length === 0 || vaults.length === 0}
                                    className="h-14"
                                >
                                    {splitting && (
                                        <Loader2
                                            aria-hidden="true"
                                            className="size-5 motion-safe:animate-spin"
                                        />
                                    )}
                                    {submitLabel}
                                </Button>
                            </form>
                            <MiniRoom />
                        </Panel>
                    </div>
                </div>
            )}

            {watching && sourceUrl && (
                <Dialog
                    size="lg"
                    title={
                        watching.kind === "clip"
                            ? watching.clip.title
                            : watching.kind === "part"
                              ? t(lang, "split.part").replace("{n}", String(watching.part.index))
                              : t(lang, "split.full_video")
                    }
                    closeLabel={t(lang, "btn.close")}
                    onClose={stopWatching}
                >
                    {watching.kind === "clip" ? (
                        <MediaPreview key={watching.clip.id} asset={watching.clip} queue={generatedClips} />
                    ) : (
                        <MediaPreview
                            asset={file ? null : selectedAsset}
                            localUrl={file?.url ?? null}
                            localName={file?.file.name}
                            localDuration={file ? localMeta.duration : undefined}
                            trimRange={
                                watching.kind === "part"
                                    ? { start: watching.part.start, end: watching.part.end }
                                    : null
                            }
                            seekRequest={seekRequest}
                        />
                    )}
                </Dialog>
            )}
        </AppLayout>
    );
}
