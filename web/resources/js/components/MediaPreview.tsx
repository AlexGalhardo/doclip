import React, { useEffect, useMemo, useRef, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    Film,
    Music,
    HardDrive,
    Clock,
    Maximize2,
    Folder,
    Play,
    Pause,
    RotateCcw,
    Gauge,
    Calendar,
    Download,
    SkipBack,
    SkipForward,
} from "lucide-react";
import {
    MAX_DURATION_SECS,
    MediaAsset,
    PLAYBACK_SPEEDS,
    RemotePreviewInfo,
    SharedProps,
    formatBytes,
    formatDuration,
    pushToast,
} from "../types";
import { normalizeLang, t } from "../i18n";
import { PlayerTrack, pathOf, trackFromAsset } from "../playerQueue";
import { setSpeed, useElementState, usePreviewMedia } from "../playerSession";
import { applyVolume, usePlayerVolume } from "../playerVolume";
import { MediaSlot } from "./MediaSlot";
import { FullscreenButton, SeekBar, VolumeControl, useIsFullscreen } from "./PlayerControls";
import { AssetReply, apiJson, showError } from "../api";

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
    remotePreview?: RemotePreviewInfo | null;
    localUrl?: string | null;
    localName?: string;
    localSizeBytes?: number;
    localDuration?: number;
    localWidth?: number;
    localHeight?: number;
    cropOverlay?: CropOverlay | null;
    interactiveCrop?: boolean;
    onCropChange?: (crop: CropOverlay) => void;
    trimRange?: TrimWindow | null;
    seekRequest?: SeekRequest | null;
    onPlaybackTime?: (currentTime: number, playing: boolean) => void;
    onTimeCapture?: (kind: "start" | "end", currentTime: number) => void;
    onMetadataLoaded?: (meta: { duration: number; width: number; height: number }) => void;
    onUserSeek?: () => void;
    /** Lets the video grow with the window, for the editor screens. */
    tall?: boolean;
    /** Only the player: no card or title line, and no MP3 button, for a panel that has its own. */
    bare?: boolean;
    /** Goes on to the next of `queue` when the media ends. */
    autoAdvance?: boolean;
    /** Shows previous and next buttons. */
    onStep?: (delta: 1 | -1) => void;
}

export function MediaPreview({
    asset,
    queue,
    remotePreview,
    localUrl,
    localName,
    localSizeBytes,
    localDuration,
    localWidth,
    localHeight,
    cropOverlay,
    interactiveCrop = false,
    onCropChange,
    trimRange,
    seekRequest,
    onPlaybackTime,
    onTimeCapture,
    onMetadataLoaded,
    onUserSeek,
    tall = false,
    bare = false,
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
    const [extractingMp3, setExtractingMp3] = useState(false);

    const src = localUrl || (asset ? `/media/${asset.id}` : null);
    const isAudio = asset ? asset.format.toLowerCase() === "mp3" : false;
    const title = localName || asset?.title || "DoClip Player";
    const originUrl = pathOf(url);

    let track: PlayerTrack | null = null;
    if (!remotePreview && localUrl) {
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
    } else if (!remotePreview && asset) {
        track = trackFromAsset(asset, originUrl);
    }
    const queueTracks = useMemo(
        () => (queue ?? []).map((item) => trackFromAsset(item, originUrl)),
        [queue, originUrl]
    );
    const element = usePreviewMedia(track, queueTracks, autoAdvance);
    const { playing, currentTime, duration: mediaDuration, speed } = useElementState(element);

    const sizeBytes = localSizeBytes ?? asset?.size_bytes ?? 0;
    const duration = mediaDuration || localDuration || asset?.duration_secs || 0;
    const width = localWidth ?? asset?.width ?? 0;
    const height = localHeight ?? asset?.height ?? 0;

    useEffect(() => {
        if (element) applyVolume(element, volume);
    }, [element, volume]);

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

    // Stage 1 remote URL preview
    if (remotePreview) {
        return (
            <div className="overflow-hidden rounded-2xl border border-neutral-300 bg-white text-black shadow-xl dark:border-neutral-800 dark:bg-black dark:text-white">
                <div className="flex items-center justify-between gap-2 border-b border-neutral-200 px-4 py-2.5 dark:border-neutral-800">
                    <div className="min-w-0">
                        <div className="truncate text-sm font-semibold">{remotePreview.title}</div>
                        <div className="text-xs opacity-70">
                            Preview · {formatDuration(remotePreview.duration_secs)}
                            {remotePreview.width > 0 &&
                                ` · ${remotePreview.width}×${remotePreview.height}`}
                        </div>
                    </div>
                    <span className="shrink-0 rounded-full bg-black px-2.5 py-0.5 text-xs font-semibold text-white dark:bg-white dark:text-black">
                        1/2 OK
                    </span>
                </div>
                <div className="flex min-h-[260px] items-center justify-center bg-black p-3">
                    {remotePreview.thumbnail_url ? (
                        <img
                            src={remotePreview.thumbnail_url}
                            alt={remotePreview.title}
                            className="max-h-[340px] max-w-full rounded-lg object-contain"
                        />
                    ) : (
                        <div className="text-xs text-white">
                            Preview loaded — starting download...
                        </div>
                    )}
                </div>
            </div>
        );
    }

    if (!src) {
        return (
            <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-neutral-300 bg-white p-10 text-center text-black dark:border-neutral-800 dark:bg-neutral-950 dark:text-white">
                <Film className="mb-3 h-10 w-10 opacity-70" />
                <p className="text-sm font-semibold">DoClip Video &amp; Audio Player</p>
                <p className="mt-1 text-xs opacity-70">
                    Select any video or MP3 to play with YouTube-style overlay controls, live audio,
                    0.5x–2x speed, and MP3 extraction.
                </p>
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

    const stageHeight = tall ? "max-h-[min(62vh,48rem)]" : "max-h-[440px]";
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

    const handleExtractMp3 = async () => {
        if (!asset || extractingMp3) return;
        setExtractingMp3(true);
        try {
            const data = await apiJson<AssetReply>(`/api/v1/assets/${asset.id}/extract-mp3`, {
                method: "POST",
            });
            pushToast("success", `MP3 saved to audio/: ${data.asset?.file_name || "audio.mp3"}`);
            router.reload({ only: ["assets", "vaults"] });
        } catch (error) {
            showError(lang, error);
        } finally {
            setExtractingMp3(false);
        }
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
            className={
                bare
                    ? "on-video bg-[#000] text-[#fff]"
                    : "overflow-hidden rounded-2xl border border-neutral-300 bg-white text-black shadow-xl dark:border-neutral-800 dark:bg-black dark:text-white"
            }
        >
            {/* Compact Header */}
            {!bare && (
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-neutral-200 bg-white px-4 py-2.5 dark:border-neutral-800 dark:bg-neutral-950">
                <div className="flex min-w-0 items-center gap-2">
                    {isAudio ? (
                        <Music className="h-4 w-4 shrink-0" />
                    ) : (
                        <Film className="h-4 w-4 shrink-0" />
                    )}
                    <span className="truncate text-sm font-semibold">{title}</span>
                </div>
                <div className="flex flex-wrap items-center gap-1.5 text-xs opacity-80">
                    {asset && (
                        <span className="inline-flex items-center gap-1 rounded-full border border-neutral-300 px-2 py-0.5 dark:border-neutral-700">
                            <Folder className="h-3 w-3" />
                            {asset.vault_name}
                        </span>
                    )}
                    {asset?.created_at && (
                        <span className="inline-flex items-center gap-1 rounded-full border border-neutral-300 px-2 py-0.5 dark:border-neutral-700">
                            <Calendar className="h-3 w-3" />
                            {asset.created_at}
                        </span>
                    )}
                    <span className="inline-flex items-center gap-1 rounded-full border border-neutral-300 px-2 py-0.5 dark:border-neutral-700">
                        <Clock className="h-3 w-3" />
                        {formatDuration(duration)}
                    </span>
                    <span className="inline-flex items-center gap-1 rounded-full border border-neutral-300 px-2 py-0.5 dark:border-neutral-700">
                        <HardDrive className="h-3 w-3" />
                        {formatBytes(sizeBytes, lang)}
                    </span>
                    {width > 0 && height > 0 && (
                        <span className="inline-flex items-center gap-1 rounded-full border border-neutral-300 px-2 py-0.5 dark:border-neutral-700">
                            <Maximize2 className="h-3 w-3" />
                            {width}×{height}
                        </span>
                    )}
                </div>
            </div>
            )}

            {/* Stage */}
            <div
                ref={stageRef}
                className={`group relative flex items-center justify-center bg-[#000] ${
                    bare && !isAudio && !isFullscreen ? "aspect-video w-full" : ""
                }`}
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
                                {t(lang, playing ? "player.playing" : "player.paused")} · MP3
                            </div>
                        </div>
                        <MediaSlot element={element} className="hidden" />
                    </div>
                ) : (
                    /* YouTube-style Video Stage with ALL controls directly overlaid inside the video! */
                    <div
                        className={`relative flex w-full items-center justify-center bg-[#000] ${
                            isFullscreen || bare ? "h-full" : ""
                        }`}
                    >
                        <div
                            ref={containerRef}
                            onPointerDown={handleCropPointerDown}
                            onPointerMove={handleCropPointerMove}
                            onPointerUp={handleCropPointerUp}
                            onClick={() => {
                                if (!interactiveCrop || isFullscreen) togglePlayPause();
                            }}
                            className={`relative select-none ${
                                isFullscreen || bare
                                    ? "h-full w-full cursor-pointer"
                                    : `inline-block ${stageHeight} max-w-full ${
                                          interactiveCrop ? "cursor-crosshair" : "cursor-pointer"
                                      }`
                            }`}
                        >
                            <MediaSlot
                                element={element}
                                poster={bare && asset ? `/thumb/${asset.id}` : undefined}
                                className={`bg-[#000] ${
                                    isFullscreen || bare
                                        ? "h-full w-full object-contain"
                                        : `${stageHeight} max-w-full`
                                }`}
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
                                    <span className="pointer-events-none rounded bg-black/85 px-2 py-0.5 font-mono text-[10px] font-semibold text-[#fff]">
                                        {cropOverlay.width}×{cropOverlay.height} · ({cropOverlay.x},
                                        {cropOverlay.y})
                                        {interactiveCrop ? " · Drag to move" : ""}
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

                        {/* Center Play Overlay when Paused */}
                        {!playing && (!interactiveCrop || isFullscreen) && (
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
                            className={`@container absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/95 via-black/75 to-transparent px-3 pt-6 pb-2.5 text-[#fff] ${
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
                                    <VolumeControl lang={lang} volume={volume} compact={bare} />
                                    <span className="ml-1 font-mono text-xs text-[#fff]/90">
                                        {formatDuration(currentTime)} / {formatDuration(duration)}
                                    </span>
                                </div>

                                <div className="flex items-center gap-1">
                                    <button
                                        type="button"
                                        onClick={cycleSpeed}
                                        title={t(lang, "player.speed_cycle")}
                                        className="rounded-md px-2 py-1 text-xs font-bold transition hover:bg-white/20"
                                    >
                                        {speed}x
                                    </button>
                                    {asset && !bare && (
                                        <button
                                            type="button"
                                            disabled={extractingMp3}
                                            onClick={handleExtractMp3}
                                            title={t(lang, "btn.extract_mp3")}
                                            className="inline-flex items-center gap-1 rounded-md bg-white/15 px-2 py-1 text-xs font-semibold text-[#fff] transition hover:bg-white/30 disabled:opacity-50"
                                        >
                                            <Download className="h-3.5 w-3.5" />
                                            {extractingMp3 ? "..." : "MP3"}
                                        </button>
                                    )}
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

            {onTimeCapture && !isAudio && (
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-neutral-200 bg-white px-4 py-2 text-black dark:border-neutral-800 dark:bg-neutral-950 dark:text-white">
                    <span className="text-xs opacity-75">Mark exact trim timestamps:</span>
                    <div className="flex items-center gap-2">
                        <button
                            type="button"
                            onClick={() =>
                                onTimeCapture("start", element?.currentTime ?? 0)
                            }
                            className="rounded-lg bg-black px-3 py-1.5 text-xs font-semibold text-white transition hover:opacity-85 dark:bg-white dark:text-black"
                        >
                            Mark Start
                        </button>
                        <button
                            type="button"
                            onClick={() => onTimeCapture("end", element?.currentTime ?? 0)}
                            className="rounded-lg border border-black px-3 py-1.5 text-xs font-semibold text-black transition hover:bg-neutral-100 dark:border-white dark:text-white dark:hover:bg-neutral-900"
                        >
                            Mark End
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}
