import React, { useEffect, useMemo, useRef, useState } from "react";
import { usePage } from "@inertiajs/react";
import {
    Captions,
    Download,
    Film,
    Gauge,
    Music,
    Pause,
    Play,
    RotateCcw,
    SkipBack,
    SkipForward,
} from "lucide-react";
import {
    MAX_DURATION_SECS,
    MediaAsset,
    PLAYBACK_SPEEDS,
    SharedProps,
    SubtitleFile,
    formatDuration,
} from "../types";
import { apiJson } from "../api";
import { normalizeLang, t } from "../i18n";
import { isAudioFormat } from "../library";
import { PlayerTrack, pathOf, trackFromAsset } from "../playerQueue";
import { applyRepeat, usePlayerRepeat } from "../playerRepeat";
import { setSpeed, useElementState, usePreviewMedia } from "../playerSession";
import { applyVolume, usePlayerVolume } from "../playerVolume";
import { MediaSlot } from "./MediaSlot";
import {
    FullscreenButton,
    RepeatButton,
    SeekBar,
    VolumeControl,
    useIsFullscreen,
} from "./PlayerControls";

export interface CropOverlay {
    x: number;
    y: number;
    width: number;
    height: number;
}

export interface TrimWindow {
    start: number;
    end: number;
}

export interface SeekRequest {
    time: number;
    autoPlay?: boolean;
    pause?: boolean;
    /** Media the request is for, when the preview is about to change to it. */
    src?: string;
    nonce: number;
}

const CORNER_PX = 12;

type CropDragState =
    | { kind: "create"; originX: number; originY: number }
    | { kind: "move"; offsetX: number; offsetY: number; boxW: number; boxH: number };

interface MediaPreviewProps {
    asset?: MediaAsset | null;
    /** The list `asset` belongs to, used by previous/next in the mini player. */
    queue?: readonly MediaAsset[];
    localUrl?: string | null;
    localName?: string;
    localDuration?: number;
    localWidth?: number;
    localHeight?: number;
    cropOverlay?: CropOverlay | null;
    interactiveCrop?: boolean;
    onCropChange?: (crop: CropOverlay) => void;
    trimRange?: TrimWindow | null;
    seekRequest?: SeekRequest | null;
    onPlaybackTime?: (currentTime: number, playing: boolean) => void;
    onMetadataLoaded?: (meta: { duration: number; width: number; height: number }) => void;
    onUserSeek?: () => void;
    /** Goes on to the next of `queue` when the media ends. */
    autoAdvance?: boolean;
    /** Shows previous and next buttons. */
    onStep?: (delta: 1 | -1) => void;
}

export function MediaPreview({
    asset,
    queue,
    localUrl,
    localName,
    localDuration,
    localWidth,
    localHeight,
    cropOverlay,
    interactiveCrop = false,
    onCropChange,
    trimRange,
    seekRequest,
    onPlaybackTime,
    onMetadataLoaded,
    onUserSeek,
    autoAdvance = false,
    onStep,
}: MediaPreviewProps) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const containerRef = useRef<HTMLDivElement | null>(null);
    const stageRef = useRef<HTMLDivElement | null>(null);
    const cropDragRef = useRef<CropDragState | null>(null);
    const [movingCrop, setMovingCrop] = useState(false);

    const volume = usePlayerVolume(shared.prefs?.volume_pct);
    const isFullscreen = useIsFullscreen(stageRef);

    const src = localUrl || (asset ? `/media/${asset.id}` : null);
    const isAudio = asset ? isAudioFormat(asset.format) : false;
    const formatLabel = (asset?.format || "mp3").toUpperCase();
    const title = localName || asset?.title || "DoClip Player";
    const originUrl = pathOf(url);
    const [fetchedSubtitles, setFetchedSubtitles] = useState<SubtitleFile[]>([]);
    const [playbackError, setPlaybackError] = useState(false);
    const subtitles = useMemo(
        () => (isAudio ? [] : (asset?.subtitles ?? fetchedSubtitles)),
        [isAudio, asset?.subtitles, fetchedSubtitles]
    );

    let track: PlayerTrack | null = null;
    if (localUrl) {
        track = {
            src: localUrl,
            assetId: null,
            vaultId: null,
            kind: "video",
            title,
            folder: "Local",
            posterUrl: null,
            durationSecs: localDuration ?? 0,
            originUrl,
        };
    } else if (asset) {
        track = trackFromAsset(asset, originUrl);
    }
    const queueTracks = useMemo(
        () => (queue ?? []).map((item) => trackFromAsset(item, originUrl)),
        [queue, originUrl]
    );
    const element = usePreviewMedia(track, queueTracks, autoAdvance);
    const { playing, currentTime, duration: mediaDuration, speed } = useElementState(element);

    const duration = mediaDuration || localDuration || asset?.duration_secs || 0;
    const width = localWidth ?? asset?.width ?? 0;
    const height = localHeight ?? asset?.height ?? 0;

    useEffect(() => {
        if (element) applyVolume(element, volume);
    }, [element, volume]);

    // A preview with a trim range loops that range itself, so it offers no repeat button. The
    // element gets the choice back when the preview goes and it plays on in the mini player.
    const repeat = usePlayerRepeat(shared.prefs?.repeat);
    const trimmed = Boolean(trimRange);
    useEffect(() => {
        if (!element) return;
        if (trimmed) element.dataset.trimLoop = "";
        applyRepeat(element, repeat);
        return () => {
            delete element.dataset.trimLoop;
            applyRepeat(element);
        };
    }, [element, repeat, trimmed]);

    useEffect(() => {
        if (!asset || isAudio || asset.subtitles !== undefined) {
            setFetchedSubtitles([]);
            return;
        }
        let cancelled = false;
        void apiJson<{ subtitles?: SubtitleFile[] }>(`/api/v1/assets/${asset.id}/subtitles`)
            .then((reply) => {
                if (!cancelled) setFetchedSubtitles(reply.subtitles ?? []);
            })
            .catch(() => {
                if (!cancelled) setFetchedSubtitles([]);
            });
        return () => {
            cancelled = true;
        };
    }, [asset?.id, asset?.subtitles, isAudio]);

    useEffect(() => {
        if (!element || !asset || isAudio) return;
        const removeOwnedTracks = () => {
            element.querySelectorAll("track[data-doclip-sub='1']").forEach((node) => node.remove());
        };
        removeOwnedTracks();
        for (const sub of subtitles) {
            if (sub.format !== "vtt") continue;
            const trackEl = document.createElement("track");
            trackEl.kind = "subtitles";
            trackEl.src = `/media/${asset.id}/subtitles/${encodeURIComponent(sub.file_name)}`;
            trackEl.srclang = sub.lang;
            trackEl.label = sub.lang;
            trackEl.dataset.doclipSub = "1";
            element.appendChild(trackEl);
        }
        return removeOwnedTracks;
    }, [element, asset?.id, isAudio, subtitles]);

    useEffect(() => {
        setPlaybackError(false);
        if (!element || isAudio) return;
        if (element.error) setPlaybackError(true);
        const onError = () => setPlaybackError(true);
        const onReady = () => setPlaybackError(false);
        element.addEventListener("error", onError);
        element.addEventListener("loadedmetadata", onReady);
        element.addEventListener("canplay", onReady);
        return () => {
            element.removeEventListener("error", onError);
            element.removeEventListener("loadedmetadata", onReady);
            element.removeEventListener("canplay", onReady);
        };
    }, [element, src, isAudio]);

    // Handled once: a new element must not replay an old request and take over the session.
    const handledSeek = useRef(0);
    useEffect(() => {
        if (!seekRequest || !element || handledSeek.current === seekRequest.nonce) return;
        const { src: target } = seekRequest;
        if (target && element.src !== new URL(target, window.location.href).href) return;
        handledSeek.current = seekRequest.nonce;
        if (seekRequest.pause) {
            element.pause();
            return;
        }
        const maxDur = element.duration || duration || MAX_DURATION_SECS;
        element.currentTime = Math.max(0, Math.min(maxDur, seekRequest.time));
        if (seekRequest.autoPlay) {
            void element.play().catch(() => {});
        }
    }, [seekRequest, element]);

    const handlers = useRef({ trimRange, onPlaybackTime, onMetadataLoaded });
    handlers.current = { trimRange, onPlaybackTime, onMetadataLoaded };

    useEffect(() => {
        if (!element || isAudio) return;
        const loop = (): TrimWindow | null => {
            const range = handlers.current.trimRange;
            return range && range.end > range.start + 0.1 ? range : null;
        };
        const report = () =>
            handlers.current.onPlaybackTime?.(element.currentTime, !element.paused);
        const onTimeUpdate = () => {
            const range = loop();
            if (range && !element.paused && element.currentTime >= range.end) {
                element.currentTime = range.start;
            }
            report();
        };
        const onEnded = () => {
            const range = loop();
            if (range) {
                element.currentTime = range.start;
                void element.play().catch(() => {});
                return;
            }
            report();
        };
        const onMetadata = () =>
            handlers.current.onMetadataLoaded?.({
                duration: element.duration || 0,
                width: element.videoWidth || 0,
                height: element.videoHeight || 0,
            });
        const events = [
            ["play", report],
            ["pause", report],
            ["timeupdate", onTimeUpdate],
            ["ended", onEnded],
            ["loadedmetadata", onMetadata],
        ] as const;
        events.forEach(([name, listener]) => element.addEventListener(name, listener));
        if (element.readyState >= HTMLMediaElement.HAVE_METADATA) onMetadata();
        return () => {
            events.forEach(([name, listener]) => element.removeEventListener(name, listener));
        };
    }, [element, isAudio]);

    if (!src) {
        return (
            <div className="flex aspect-video w-full items-center justify-center bg-[#000] text-[#fff]">
                <Film aria-hidden="true" className="size-10 opacity-70" />
            </div>
        );
    }

    const togglePlayPause = () => {
        const el = element;
        if (!el) return;
        if (el.paused) {
            if (trimRange && trimRange.end > trimRange.start + 0.1) {
                if (el.currentTime < trimRange.start || el.currentTime >= trimRange.end - 0.05) {
                    el.currentTime = trimRange.start;
                }
            }
            void el.play().catch(() => {});
        } else {
            el.pause();
        }
    };

    const seekTo = (time: number) => {
        onUserSeek?.();
        if (element) element.currentTime = time;
    };

    /** The player takes a 16:9 box; an editor fills the box its screen gives it. */
    const fill = !interactiveCrop;
    const editing = interactiveCrop && !isFullscreen;
    // The crop is drawn on a box of the video's own shape, as large as fits.
    const ratio = width > 0 && height > 0 ? width / height : 16 / 9;
    const playLabel = t(lang, playing ? "btn.pause" : "btn.play");
    const stepButton = (delta: 1 | -1, className: string) =>
        onStep && (
            <button
                type="button"
                onClick={() => onStep(delta)}
                aria-label={t(lang, delta < 0 ? "player.previous" : "player.next")}
                title={t(lang, delta < 0 ? "player.previous" : "player.next")}
                className={className}
            >
                {delta < 0 ? (
                    <SkipBack aria-hidden="true" className="h-4 w-4" />
                ) : (
                    <SkipForward aria-hidden="true" className="h-4 w-4" />
                )}
            </button>
        );

    const applySpeed = (nextSpeed: number) => {
        if (element) setSpeed(element, nextSpeed);
    };

    const cycleSpeed = () => {
        const idx = PLAYBACK_SPEEDS.findIndex((s) => Math.abs(s - speed) < 0.05);
        const next = PLAYBACK_SPEEDS[(idx + 1) % PLAYBACK_SPEEDS.length];
        applySpeed(next);
    };

    // Visual mouse-drag crop handlers (click inside existing box to move, outside to draw new)
    const handleCropPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
        // The overlay is laid out on the inline video box, which fullscreen letterboxes.
        if (isFullscreen) return;
        if (!interactiveCrop || !onCropChange || !containerRef.current || width <= 0 || height <= 0)
            return;
        e.preventDefault();
        const rect = containerRef.current.getBoundingClientRect();
        const nx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const ny = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
        const px = nx * width;
        const py = ny * height;

        // A press on a corner resizes the box from the opposite one.
        const opposite = (at: number, start: number, size: number, tolerance: number) => {
            if (Math.abs(at - start) <= tolerance) return start + size;
            return Math.abs(at - start - size) <= tolerance ? start : null;
        };
        const originX = cropOverlay
            ? opposite(px, cropOverlay.x, cropOverlay.width, (CORNER_PX * width) / rect.width)
            : null;
        const originY = cropOverlay
            ? opposite(py, cropOverlay.y, cropOverlay.height, (CORNER_PX * height) / rect.height)
            : null;

        if (originX !== null && originY !== null) {
            cropDragRef.current = {
                kind: "create",
                originX: originX / width,
                originY: originY / height,
            };
            setMovingCrop(false);
        } else if (
            cropOverlay &&
            cropOverlay.width >= 16 &&
            cropOverlay.height >= 16 &&
            px >= cropOverlay.x &&
            px <= cropOverlay.x + cropOverlay.width &&
            py >= cropOverlay.y &&
            py <= cropOverlay.y + cropOverlay.height
        ) {
            cropDragRef.current = {
                kind: "move",
                offsetX: px - cropOverlay.x,
                offsetY: py - cropOverlay.y,
                boxW: cropOverlay.width,
                boxH: cropOverlay.height,
            };
            setMovingCrop(true);
        } else {
            cropDragRef.current = { kind: "create", originX: nx, originY: ny };
            setMovingCrop(false);
        }
        e.currentTarget.setPointerCapture(e.pointerId);
    };

    const handleCropPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
        if (
            !interactiveCrop ||
            !onCropChange ||
            !cropDragRef.current ||
            !containerRef.current ||
            width <= 0 ||
            height <= 0
        ) {
            return;
        }
        const rect = containerRef.current.getBoundingClientRect();
        const cx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const cy = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
        const drag = cropDragRef.current;

        if (drag.kind === "move") {
            const boxW = Math.min(width, drag.boxW);
            const boxH = Math.min(height, drag.boxH);
            const nextX = Math.max(0, Math.min(width - boxW, Math.round(cx * width - drag.offsetX)));
            const nextY = Math.max(0, Math.min(height - boxH, Math.round(cy * height - drag.offsetY)));
            onCropChange({ x: nextX, y: nextY, width: boxW, height: boxH });
            return;
        }

        const ox = drag.originX;
        const oy = drag.originY;
        const x = Math.round(Math.min(ox, cx) * width);
        const y = Math.round(Math.min(oy, cy) * height);
        let w = Math.max(16, Math.round(Math.abs(cx - ox) * width));
        let h = Math.max(16, Math.round(Math.abs(cy - oy) * height));
        w = Math.min(width - x, w - (w % 2));
        h = Math.min(height - y, h - (h % 2));
        if (w >= 16 && h >= 16) {
            onCropChange({ x, y, width: w, height: h });
        }
    };

    const handleCropPointerUp = () => {
        cropDragRef.current = null;
        setMovingCrop(false);
    };

    const showOverlay =
        !isAudio &&
        !isFullscreen &&
        cropOverlay &&
        width > 0 &&
        height > 0 &&
        cropOverlay.width > 0 &&
        cropOverlay.height > 0;

    const overlayStyle: React.CSSProperties | undefined = showOverlay
        ? {
              left: `${Math.min(100, (cropOverlay.x / width) * 100)}%`,
              top: `${Math.min(100, (cropOverlay.y / height) * 100)}%`,
              width: `${Math.min(100, (cropOverlay.width / width) * 100)}%`,
              height: `${Math.min(100, (cropOverlay.height / height) * 100)}%`,
          }
        : undefined;

    return (
        <div
            className={`on-video bg-[#000] text-[#fff] ${
                interactiveCrop ? "flex h-full min-h-0 flex-col" : ""
            }`}
        >
            {/* Stage */}
            <div
                ref={stageRef}
                className={`group relative flex items-center justify-center overflow-hidden bg-[#000] ${
                    fill && !isAudio && !isFullscreen ? "aspect-video w-full" : ""
                } ${editing ? "min-h-0 flex-1" : ""}`}
            >
                {isAudio ? (
                    <div className="flex w-full flex-col items-center gap-4 bg-[#000] px-5 py-7 text-[#fff]">
                        <div
                            onClick={togglePlayPause}
                            title={playLabel}
                            className={`flex h-24 w-24 cursor-pointer items-center justify-center rounded-2xl bg-white text-black shadow-2xl transition hover:scale-105 ${
                                playing ? "ring-4 ring-white/30" : ""
                            }`}
                        >
                            <Music className={`h-11 w-11 ${playing ? "animate-pulse" : ""}`} />
                        </div>
                        <div className="max-w-full text-center">
                            <div className="truncate text-sm font-bold text-[#fff]">{title}</div>
                            <div className="mt-0.5 text-xs text-neutral-300">
                                {t(lang, playing ? "player.playing" : "player.paused")} · {formatLabel}
                            </div>
                        </div>
                        <MediaSlot element={element} className="hidden" />
                    </div>
                ) : (
                    /* YouTube-style Video Stage with ALL controls directly overlaid inside the video! */
                    <div
                        className={`relative flex w-full items-center justify-center bg-[#000] ${
                            isFullscreen || fill ? "h-full" : ""
                        } ${editing ? "h-full flex-col" : ""}`}
                    >
                        {/* A size container, so the box below can be measured against it. */}
                        <div
                            className={
                                editing
                                    ? "flex min-h-0 w-full flex-1 items-center justify-center [container-type:size]"
                                    : "contents"
                            }
                        >
                            <div
                                ref={containerRef}
                                onPointerDown={handleCropPointerDown}
                                onPointerMove={handleCropPointerMove}
                                onPointerUp={handleCropPointerUp}
                                onClick={() => {
                                    if (!interactiveCrop || isFullscreen) togglePlayPause();
                                }}
                                style={
                                    editing
                                        ? { width: `min(100cqw, 100cqh * ${ratio})`, aspectRatio: ratio }
                                        : undefined
                                }
                                className={`relative overflow-hidden select-none ${
                                    interactiveCrop && !isFullscreen
                                        ? "cursor-crosshair"
                                        : "h-full w-full cursor-pointer"
                                }`}
                            >
                                <MediaSlot
                                    element={element}
                                    poster={asset ? `/thumb/${asset.id}` : undefined}
                                    className="h-full w-full bg-[#000] object-contain"
                                />
                                {overlayStyle && cropOverlay && (
                                    <div
                                        className={`absolute flex items-start justify-center border-2 border-[var(--accent-on-dark)] bg-white/10 pt-1 shadow-[0_0_0_9999px_rgba(0,0,0,0.55)] ${
                                            interactiveCrop
                                                ? movingCrop
                                                    ? "cursor-grabbing"
                                                    : "cursor-grab"
                                                : "pointer-events-none"
                                        }`}
                                        style={overlayStyle}
                                    >
                                        <span className="pointer-events-none rounded bg-[#000000d9] px-2 py-0.5 text-label font-semibold text-[#fff]">
                                            {cropOverlay.width}×{cropOverlay.height}
                                            {interactiveCrop ? ` · ${t(lang, "edit.drag_to_move")}` : ""}
                                        </span>
                                        {interactiveCrop &&
                                            [
                                                "-top-1.5 -left-1.5 cursor-nwse-resize",
                                                "-top-1.5 -right-1.5 cursor-nesw-resize",
                                                "-bottom-1.5 -left-1.5 cursor-nesw-resize",
                                                "-right-1.5 -bottom-1.5 cursor-nwse-resize",
                                            ].map((corner) => (
                                                <span
                                                    key={corner}
                                                    className={`absolute h-3 w-3 rounded-sm bg-[var(--accent-on-dark)] ${corner}`}
                                                />
                                            ))}
                                    </div>
                                )}
                            </div>
                        </div>

                        {/* Non-breaking fallback when browser cannot decode container inline (e.g., MKV/MOV) */}
                        {playbackError && asset && (
                            <div
                                role="status"
                                onClick={(e) => e.stopPropagation()}
                                className="absolute inset-0 z-10 flex flex-col items-center justify-center gap-3 bg-black/85 px-6 text-center text-[#fff]"
                            >
                                <Film aria-hidden="true" className="size-9 opacity-75" />
                                <p className="max-w-md text-support text-neutral-200">
                                    {t(lang, "player.browser_preview_unsupported").replace(
                                        "{format}",
                                        asset.format.toLowerCase()
                                    )}
                                </p>
                                <a
                                    href={`/media/${asset.id}`}
                                    download={asset.file_name}
                                    className="inline-flex items-center gap-2 rounded-control border border-white/40 bg-white/10 px-4 py-2 text-support font-semibold text-[#fff] transition hover:bg-white/20"
                                >
                                    <Download aria-hidden="true" className="size-4" />
                                    {t(lang, "player.download_clip")}
                                </a>
                            </div>
                        )}

                        {/* Center Play Overlay when Paused */}
                        {!playing && !playbackError && (!interactiveCrop || isFullscreen) && (
                            <button
                                type="button"
                                onClick={togglePlayPause}
                                title={t(lang, "btn.play")}
                                className="absolute flex h-14 w-14 items-center justify-center rounded-full border border-white/60 bg-black/75 text-[#fff] transition hover:scale-105 hover:bg-black"
                            >
                                <Play className="ml-0.5 h-6 w-6 fill-white" />
                            </button>
                        )}

                        {/* YouTube-style Bottom Overlay Control Bar */}
                        <div
                            onClick={(e) => e.stopPropagation()}
                            onPointerDown={(e) => e.stopPropagation()}
                            className={`@container px-3 pb-2.5 text-[#fff] ${
                                editing
                                    ? "relative w-full pt-2"
                                    : "absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/95 via-black/75 to-transparent pt-6"
                            } ${
                                isFullscreen && playing
                                    ? "opacity-0 transition-opacity hover:opacity-100 has-[:focus-visible]:opacity-100"
                                    : ""
                            }`}
                        >
                            <SeekBar
                                lang={lang}
                                currentTime={currentTime}
                                duration={duration}
                                onSeek={seekTo}
                                className="mb-2"
                            />

                            {/* Direct Controls Row */}
                            <div className="flex flex-wrap items-center justify-between gap-2">
                                <div className="flex items-center gap-1.5">
                                    {stepButton(-1, "rounded-md p-1.5 transition hover:bg-white/20")}
                                    <button
                                        type="button"
                                        onClick={togglePlayPause}
                                        aria-label={playLabel}
                                        title={playLabel}
                                        className="rounded-md p-1.5 transition hover:bg-white/20"
                                    >
                                        {playing ? (
                                            <Pause className="h-4 w-4 fill-current" />
                                        ) : (
                                            <Play className="h-4 w-4 fill-current" />
                                        )}
                                    </button>
                                    {stepButton(1, "rounded-md p-1.5 transition hover:bg-white/20")}
                                    <VolumeControl lang={lang} volume={volume} compact />
                                    <span className="ml-1 font-mono text-xs text-[#fff]/90">
                                        {formatDuration(currentTime)} / {formatDuration(duration)}
                                    </span>
                                </div>

                                <div className="flex items-center gap-1">
                                    {!trimmed && <RepeatButton lang={lang} onVideo />}
                                    <button
                                        type="button"
                                        onClick={cycleSpeed}
                                        title={t(lang, "player.speed_cycle")}
                                        className="rounded-md px-2 py-1 text-xs font-bold transition hover:bg-white/20"
                                    >
                                        {speed}x
                                    </button>
                                    <FullscreenButton
                                        lang={lang}
                                        targetRef={stageRef}
                                        active={isFullscreen}
                                    />
                                </div>
                            </div>
                        </div>
                    </div>
                )}
            </div>

            {/* Monochrome Spotify-style MP3 Audio Controls */}
            {isAudio && (
                <div className="space-y-3 border-t border-neutral-800 bg-[#000] px-4 py-3.5 text-[#fff]">
                    <div className="space-y-1">
                        <SeekBar
                            lang={lang}
                            currentTime={currentTime}
                            duration={duration}
                            onSeek={seekTo}
                        />
                        <div className="flex items-center justify-between text-xs text-neutral-300">
                            <span>
                                {formatDuration(currentTime)} / {formatDuration(duration)}
                            </span>
                            <span>
                                {t(lang, "player.speed")} {speed}x
                            </span>
                        </div>
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex items-center gap-1.5">
                            {stepButton(-1, "rounded-full border border-neutral-700 p-1.5 hover:bg-neutral-900")}
                            <button
                                type="button"
                                onClick={() => seekTo(0)}
                                aria-label={t(lang, "player.restart")}
                                title={t(lang, "player.restart")}
                                className="inline-flex items-center gap-1 rounded-full border border-neutral-700 bg-[#000] px-2.5 py-1.5 text-xs text-[#fff] hover:bg-neutral-900"
                            >
                                <RotateCcw className="h-3.5 w-3.5" />
                            </button>
                            <button
                                type="button"
                                onClick={togglePlayPause}
                                title={playing ? "Pause" : "Play"}
                                className="inline-flex items-center gap-1.5 rounded-full bg-white px-4 py-1.5 text-xs font-bold text-black transition hover:bg-neutral-200"
                            >
                                {playing ? (
                                    <>
                                        <Pause className="h-3.5 w-3.5" /> {t(lang, "btn.pause")}
                                    </>
                                ) : (
                                    <>
                                        <Play className="h-3.5 w-3.5" /> {t(lang, "btn.play")}
                                    </>
                                )}
                            </button>
                            {stepButton(1, "rounded-full border border-neutral-700 p-1.5 hover:bg-neutral-900")}
                            {!trimmed && <RepeatButton lang={lang} onVideo />}
                        </div>

                        <VolumeControl lang={lang} volume={volume} />
                    </div>

                    <div className="flex flex-wrap items-center gap-1.5">
                        <span className="inline-flex items-center gap-1 text-xs text-neutral-300">
                            <Gauge className="h-3.5 w-3.5" />
                            {t(lang, "player.speed")}
                        </span>
                        {PLAYBACK_SPEEDS.map((spd) => {
                            const active = Math.abs(speed - spd) < 0.01;
                            return (
                                <button
                                    key={spd}
                                    type="button"
                                    onClick={() => applySpeed(spd)}
                                    className={`rounded-lg px-2.5 py-1 text-xs font-semibold transition ${
                                        active
                                            ? "accent-chip"
                                            : "border border-neutral-700 bg-[#000] text-[#fff] hover:bg-neutral-900"
                                    }`}
                                >
                                    {spd}x
                                </button>
                            );
                        })}
                    </div>
                </div>
            )}

            {/* Companion Subtitle Download Links */}
            {!isAudio && asset && subtitles.length > 0 && (
                <div className="flex flex-wrap items-center gap-2 border-t border-neutral-800 bg-[#0a0a0a] px-3 py-2 text-xs text-neutral-200">
                    <span className="inline-flex items-center gap-1.5 font-semibold text-neutral-300">
                        <Captions aria-hidden="true" className="size-4" />
                        {t(lang, "clip.subtitles")}
                    </span>
                    {subtitles.map((sub) => (
                        <a
                            key={sub.file_name}
                            href={`/media/${asset.id}/subtitles/${encodeURIComponent(sub.file_name)}`}
                            download={sub.file_name}
                            className="inline-flex items-center gap-1 rounded-md border border-neutral-700 px-2 py-0.5 font-mono text-xs text-[#fff] transition hover:bg-neutral-800"
                        >
                            <Download aria-hidden="true" className="size-3" />
                            {sub.lang.toUpperCase()}.{sub.format}
                        </a>
                    ))}
                </div>
            )}

        </div>
    );
}
