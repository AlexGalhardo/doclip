import React, { useEffect, useRef, useState } from "react";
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
    Volume2,
    VolumeX,
    SkipBack,
    SkipForward,
    Maximize,
} from "lucide-react";
import {
    MediaAsset,
    PLAYBACK_SPEEDS,
    RemotePreviewInfo,
    SharedProps,
    formatBytes,
    formatDuration,
    pushToast,
} from "../types";
import { normalizeLang, t } from "../i18n";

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
    nonce: number;
}

type CropDragState =
    | { kind: "create"; originX: number; originY: number }
    | { kind: "move"; offsetX: number; offsetY: number; boxW: number; boxH: number };

interface MediaPreviewProps {
    asset?: MediaAsset | null;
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
}

export function MediaPreview({
    asset,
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
}: MediaPreviewProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const videoRef = useRef<HTMLVideoElement | null>(null);
    const audioRef = useRef<HTMLAudioElement | null>(null);
    const containerRef = useRef<HTMLDivElement | null>(null);
    const stageRef = useRef<HTMLDivElement | null>(null);
    const cropDragRef = useRef<CropDragState | null>(null);
    const [movingCrop, setMovingCrop] = useState(false);

    const [playing, setPlaying] = useState(false);
    const [speed, setSpeed] = useState<number>(1);
    const [volume, setVolume] = useState<number>(0.85);
    const [muted, setMuted] = useState<boolean>(false);
    const [currentTime, setCurrentTime] = useState<number>(0);
    const [mediaDuration, setMediaDuration] = useState<number>(0);
    const [extractingMp3, setExtractingMp3] = useState(false);

    const src = localUrl || (asset ? `/media/${asset.id}` : null);
    const isAudio = asset ? asset.format.toLowerCase() === "mp3" : false;
    const title = localName || asset?.title || "DoClip Player";
    const sizeBytes = localSizeBytes ?? asset?.size_bytes ?? 0;
    const duration = mediaDuration || localDuration || asset?.duration_secs || 0;
    const width = localWidth ?? asset?.width ?? 0;
    const height = localHeight ?? asset?.height ?? 0;

    useEffect(() => {
        setPlaying(false);
        setCurrentTime(0);
        setMediaDuration(0);
    }, [src]);

    useEffect(() => {
        if (videoRef.current) videoRef.current.playbackRate = speed;
        if (audioRef.current) audioRef.current.playbackRate = speed;
    }, [speed, src]);

    useEffect(() => {
        const vol = muted ? 0 : volume;
        if (videoRef.current) {
            videoRef.current.volume = vol;
            videoRef.current.muted = muted;
        }
        if (audioRef.current) {
            audioRef.current.volume = vol;
            audioRef.current.muted = muted;
        }
    }, [volume, muted, src]);

    useEffect(() => {
        if (!seekRequest) return;
        const el = isAudio ? audioRef.current : videoRef.current;
        if (!el) return;
        const maxDur = el.duration || duration || 600;
        const clamped = Math.max(0, Math.min(maxDur, seekRequest.time));
        el.currentTime = clamped;
        setCurrentTime(clamped);
        if (seekRequest.autoPlay) {
            void el.play().catch(() => {});
        }
    }, [seekRequest, isAudio, duration]);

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

    const activeMediaEl = (): HTMLMediaElement | null =>
        isAudio ? audioRef.current : videoRef.current;

    const togglePlayPause = () => {
        const el = activeMediaEl();
        if (!el) return;
        if (el.paused) {
            if (trimRange && trimRange.end > trimRange.start + 0.1) {
                if (el.currentTime < trimRange.start || el.currentTime >= trimRange.end - 0.05) {
                    el.currentTime = trimRange.start;
                }
            }
            void el.play();
        } else {
            el.pause();
        }
    };

    const seekBy = (delta: number) => {
        const el = activeMediaEl();
        if (!el) return;
        el.currentTime = Math.max(
            0,
            Math.min(el.duration || duration || 600, el.currentTime + delta)
        );
    };

    const seekToStart = () => {
        const el = activeMediaEl();
        if (el) el.currentTime = 0;
    };

    const handleTimelineClick = (e: React.MouseEvent<HTMLDivElement>) => {
        e.stopPropagation();
        const el = activeMediaEl();
        const dur = el?.duration || duration;
        if (!el || !dur || dur <= 0) return;
        const rect = e.currentTarget.getBoundingClientRect();
        const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        el.currentTime = ratio * dur;
        setCurrentTime(el.currentTime);
    };

    const applySpeed = (nextSpeed: number) => {
        setSpeed(nextSpeed);
        if (videoRef.current) videoRef.current.playbackRate = nextSpeed;
        if (audioRef.current) audioRef.current.playbackRate = nextSpeed;
    };

    const cycleSpeed = () => {
        const idx = PLAYBACK_SPEEDS.findIndex((s) => Math.abs(s - speed) < 0.05);
        const next = PLAYBACK_SPEEDS[(idx + 1) % PLAYBACK_SPEEDS.length];
        applySpeed(next);
    };

    const toggleFullscreen = () => {
        const target = stageRef.current || videoRef.current;
        if (!target) return;
        if (!document.fullscreenElement) {
            void target.requestFullscreen?.();
        } else {
            void document.exitFullscreen?.();
        }
    };

    const handleExtractMp3 = async () => {
        if (!asset || extractingMp3) return;
        setExtractingMp3(true);
        try {
            const resp = await fetch(`/api/v1/assets/${asset.id}/extract-mp3`, { method: "POST" });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Failed to extract MP3 audio.");
            } else {
                pushToast("success", `MP3 saved to audio/: ${data.asset?.file_name || "audio.mp3"}`);
                router.reload({ only: ["assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            pushToast("error", "Network error extracting MP3.");
        } finally {
            setExtractingMp3(false);
        }
    };

    // Visual mouse-drag crop handlers (click inside existing box to move, outside to draw new)
    const handleCropPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
        if (!interactiveCrop || !onCropChange || !containerRef.current || width <= 0 || height <= 0)
            return;
        e.preventDefault();
        const rect = containerRef.current.getBoundingClientRect();
        const nx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const ny = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
        const px = nx * width;
        const py = ny * height;

        if (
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

    const progressPct =
        duration > 0 ? Math.min(100, Math.max(0, (currentTime / duration) * 100)) : 0;

    const showOverlay =
        !isAudio &&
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
        <div className="overflow-hidden rounded-2xl border border-neutral-300 bg-white text-black shadow-xl dark:border-neutral-800 dark:bg-black dark:text-white">
            {/* Compact Header */}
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
                        {formatBytes(sizeBytes)}
                    </span>
                    {width > 0 && height > 0 && (
                        <span className="inline-flex items-center gap-1 rounded-full border border-neutral-300 px-2 py-0.5 dark:border-neutral-700">
                            <Maximize2 className="h-3 w-3" />
                            {width}×{height}
                        </span>
                    )}
                </div>
            </div>

            {/* Stage */}
            <div ref={stageRef} className="group relative flex items-center justify-center bg-black">
                {isAudio ? (
                    <div className="flex w-full flex-col items-center gap-4 bg-black px-5 py-7 text-white">
                        <div
                            onClick={togglePlayPause}
                            title={playing ? "Pause audio" : "Play audio"}
                            className={`flex h-24 w-24 cursor-pointer items-center justify-center rounded-2xl bg-white text-black shadow-2xl transition hover:scale-105 ${
                                playing ? "ring-4 ring-white/30" : ""
                            }`}
                        >
                            <Music className={`h-11 w-11 ${playing ? "animate-pulse" : ""}`} />
                        </div>
                        <div className="max-w-full text-center">
                            <div className="truncate text-sm font-bold text-white">{title}</div>
                            <div className="mt-0.5 text-xs text-neutral-300">
                                {playing ? "Now Playing" : "Paused"} · MP3 Audio ·{" "}
                                {muted ? "Muted" : `${Math.round(volume * 100)}%`}
                            </div>
                        </div>
                        <audio
                            ref={audioRef}
                            key={src}
                            preload="metadata"
                            src={src}
                            className="hidden"
                            onPlay={() => setPlaying(true)}
                            onPause={() => setPlaying(false)}
                            onEnded={() => setPlaying(false)}
                            onTimeUpdate={(e) => setCurrentTime(e.currentTarget.currentTime)}
                            onLoadedMetadata={(e) => {
                                const el = e.currentTarget;
                                el.playbackRate = speed;
                                el.volume = muted ? 0 : volume;
                                setMediaDuration(el.duration || 0);
                            }}
                        />
                    </div>
                ) : (
                    /* YouTube-style Video Stage with ALL controls directly overlaid inside the video! */
                    <div className="relative flex w-full items-center justify-center bg-black">
                        <div
                            ref={containerRef}
                            onPointerDown={handleCropPointerDown}
                            onPointerMove={handleCropPointerMove}
                            onPointerUp={handleCropPointerUp}
                            onClick={() => {
                                if (!interactiveCrop) togglePlayPause();
                            }}
                            className={`relative inline-block max-h-[440px] max-w-full select-none ${
                                interactiveCrop ? "cursor-crosshair" : "cursor-pointer"
                            }`}
                        >
                            <video
                                ref={videoRef}
                                key={src}
                                preload="metadata"
                                playsInline
                                src={src}
                                className="max-h-[440px] max-w-full bg-black"
                                onPlay={() => {
                                    setPlaying(true);
                                    onPlaybackTime?.(videoRef.current?.currentTime ?? currentTime, true);
                                }}
                                onPause={() => {
                                    setPlaying(false);
                                    onPlaybackTime?.(videoRef.current?.currentTime ?? currentTime, false);
                                }}
                                onEnded={(e) => {
                                    const el = e.currentTarget;
                                    if (trimRange && trimRange.end > trimRange.start + 0.1) {
                                        el.currentTime = trimRange.start;
                                        void el.play().catch(() => {});
                                        return;
                                    }
                                    setPlaying(false);
                                    onPlaybackTime?.(el.currentTime, false);
                                }}
                                onTimeUpdate={(e) => {
                                    const el = e.currentTarget;
                                    let t = el.currentTime;
                                    if (
                                        trimRange &&
                                        trimRange.end > trimRange.start + 0.1 &&
                                        !el.paused &&
                                        t >= trimRange.end
                                    ) {
                                        el.currentTime = trimRange.start;
                                        t = trimRange.start;
                                    }
                                    setCurrentTime(t);
                                    onPlaybackTime?.(t, !el.paused);
                                }}
                                onLoadedMetadata={(e) => {
                                    const el = e.currentTarget;
                                    el.playbackRate = speed;
                                    el.volume = muted ? 0 : volume;
                                    el.muted = muted;
                                    setMediaDuration(el.duration || 0);
                                    onMetadataLoaded?.({
                                        duration: el.duration || 0,
                                        width: el.videoWidth || 0,
                                        height: el.videoHeight || 0,
                                    });
                                }}
                            />
                            {overlayStyle && cropOverlay && (
                                <div
                                    className={`absolute flex items-start justify-center border-2 border-white bg-white/15 pt-1 shadow-[0_0_0_9999px_rgba(0,0,0,0.45)] ${
                                        interactiveCrop
                                            ? movingCrop
                                                ? "cursor-grabbing"
                                                : "cursor-grab"
                                            : "pointer-events-none"
                                    }`}
                                    style={overlayStyle}
                                >
                                    <span className="pointer-events-none rounded bg-black/85 px-2 py-0.5 font-mono text-[10px] font-semibold text-white">
                                        {cropOverlay.width}×{cropOverlay.height} · ({cropOverlay.x},
                                        {cropOverlay.y})
                                        {interactiveCrop ? " · Drag to move" : ""}
                                    </span>
                                </div>
                            )}
                        </div>

                        {/* Center Play Overlay when Paused */}
                        {!playing && !interactiveCrop && (
                            <button
                                type="button"
                                onClick={togglePlayPause}
                                title={t(lang, "btn.play")}
                                className="absolute flex h-14 w-14 items-center justify-center rounded-full border border-white/60 bg-black/75 text-white transition hover:scale-105 hover:bg-black"
                            >
                                <Play className="ml-0.5 h-6 w-6 fill-white" />
                            </button>
                        )}

                        {/* YouTube-style Bottom Overlay Control Bar */}
                        <div
                            onClick={(e) => e.stopPropagation()}
                            onPointerDown={(e) => e.stopPropagation()}
                            className="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/95 via-black/75 to-transparent px-3 pt-6 pb-2.5 text-white"
                        >
                            {/* Clickable YouTube Timeline Scrubber */}
                            <div
                                onClick={handleTimelineClick}
                                title="Click anywhere on the timeline to seek"
                                className="group/bar relative mb-2 h-2 w-full cursor-pointer rounded-full bg-white/30 transition-all hover:h-2.5"
                            >
                                <div
                                    className="relative h-full rounded-full bg-white transition-all duration-75"
                                    style={{ width: `${progressPct}%` }}
                                >
                                    <span className="absolute top-1/2 -right-1.5 h-3 w-3 -translate-y-1/2 rounded-full bg-white shadow" />
                                </div>
                            </div>

                            {/* Direct Controls Row */}
                            <div className="flex flex-wrap items-center justify-between gap-2">
                                <div className="flex items-center gap-1.5">
                                    <button
                                        type="button"
                                        onClick={togglePlayPause}
                                        title={playing ? t(lang, "btn.pause") : t(lang, "btn.play")}
                                        className="rounded-md p-1.5 text-white transition hover:bg-white/20"
                                    >
                                        {playing ? (
                                            <Pause className="h-4 w-4 fill-white" />
                                        ) : (
                                            <Play className="h-4 w-4 fill-white" />
                                        )}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => seekBy(-5)}
                                        title="Back 5 seconds"
                                        className="rounded-md px-1.5 py-1 text-xs font-semibold text-white transition hover:bg-white/20"
                                    >
                                        -5s
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => seekBy(5)}
                                        title="Forward 5 seconds"
                                        className="rounded-md px-1.5 py-1 text-xs font-semibold text-white transition hover:bg-white/20"
                                    >
                                        +5s
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setMuted((m) => !m)}
                                        title={muted ? "Unmute" : "Mute"}
                                        className="rounded-md p-1.5 text-white transition hover:bg-white/20"
                                    >
                                        {muted || volume === 0 ? (
                                            <VolumeX className="h-4 w-4" />
                                        ) : (
                                            <Volume2 className="h-4 w-4" />
                                        )}
                                    </button>
                                    <input
                                        type="range"
                                        min={0}
                                        max={100}
                                        value={muted ? 0 : Math.round(volume * 100)}
                                        onChange={(e) => {
                                            const v = Number(e.target.value) / 100;
                                            setVolume(v);
                                            if (v > 0 && muted) setMuted(false);
                                        }}
                                        title="Volume"
                                        className="h-1 w-16 cursor-pointer accent-white"
                                    />
                                    <span className="ml-1 font-mono text-xs text-white/90">
                                        {formatDuration(currentTime)} / {formatDuration(duration)}
                                    </span>
                                </div>

                                <div className="flex items-center gap-1">
                                    <button
                                        type="button"
                                        onClick={cycleSpeed}
                                        title="Cycle playback speed (0.5x – 2x)"
                                        className="rounded-md px-2 py-1 text-xs font-bold text-white transition hover:bg-white/20"
                                    >
                                        {speed}x
                                    </button>
                                    {asset && (
                                        <button
                                            type="button"
                                            disabled={extractingMp3}
                                            onClick={handleExtractMp3}
                                            title={t(lang, "btn.extract_mp3")}
                                            className="inline-flex items-center gap-1 rounded-md bg-white/15 px-2 py-1 text-xs font-semibold text-white transition hover:bg-white/30 disabled:opacity-50"
                                        >
                                            <Download className="h-3.5 w-3.5" />
                                            {extractingMp3 ? "..." : "MP3"}
                                        </button>
                                    )}
                                    <button
                                        type="button"
                                        onClick={toggleFullscreen}
                                        title="Fullscreen"
                                        className="rounded-md p-1.5 text-white transition hover:bg-white/20"
                                    >
                                        <Maximize className="h-4 w-4" />
                                    </button>
                                </div>
                            </div>
                        </div>
                    </div>
                )}
            </div>

            {/* Monochrome Spotify-style MP3 Audio Controls */}
            {isAudio && (
                <div className="space-y-3 border-t border-neutral-800 bg-black px-4 py-3.5 text-white">
                    <div className="space-y-1">
                        <div
                            onClick={handleTimelineClick}
                            title="Click anywhere on the timeline to jump"
                            className="group relative h-2 w-full cursor-pointer overflow-hidden rounded-full bg-white/25"
                        >
                            <div
                                className="h-full rounded-full bg-white transition-all duration-75"
                                style={{ width: `${progressPct}%` }}
                            />
                        </div>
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
                            <button
                                type="button"
                                onClick={seekToStart}
                                title="Restart from 0:00"
                                className="inline-flex items-center gap-1 rounded-full border border-neutral-700 bg-black px-2.5 py-1.5 text-xs text-white hover:bg-neutral-900"
                            >
                                <RotateCcw className="h-3.5 w-3.5" />
                            </button>
                            <button
                                type="button"
                                onClick={() => seekBy(-10)}
                                title="Rewind 10 seconds"
                                className="inline-flex items-center gap-1 rounded-full border border-neutral-700 bg-black px-2.5 py-1.5 text-xs text-white hover:bg-neutral-900"
                            >
                                <SkipBack className="h-3.5 w-3.5" /> -10s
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
                            <button
                                type="button"
                                onClick={() => seekBy(10)}
                                title="Forward 10 seconds"
                                className="inline-flex items-center gap-1 rounded-full border border-neutral-700 bg-black px-2.5 py-1.5 text-xs text-white hover:bg-neutral-900"
                            >
                                +10s <SkipForward className="h-3.5 w-3.5" />
                            </button>
                        </div>

                        <div className="flex items-center gap-2">
                            <button
                                type="button"
                                onClick={() => setMuted((m) => !m)}
                                title={muted ? "Unmute" : "Mute"}
                                className="rounded-lg border border-neutral-700 bg-black p-1.5 text-white hover:bg-neutral-900"
                            >
                                {muted || volume === 0 ? (
                                    <VolumeX className="h-4 w-4" />
                                ) : (
                                    <Volume2 className="h-4 w-4" />
                                )}
                            </button>
                            <input
                                type="range"
                                min={0}
                                max={100}
                                value={muted ? 0 : Math.round(volume * 100)}
                                onChange={(e) => {
                                    const v = Number(e.target.value) / 100;
                                    setVolume(v);
                                    if (v > 0 && muted) setMuted(false);
                                }}
                                title="Volume"
                                className="h-1.5 w-24 cursor-pointer accent-white"
                            />
                        </div>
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
                                            ? "bg-white text-black"
                                            : "border border-neutral-700 bg-black text-white hover:bg-neutral-900"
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
                                onTimeCapture("start", videoRef.current?.currentTime ?? 0)
                            }
                            className="rounded-lg bg-black px-3 py-1.5 text-xs font-semibold text-white transition hover:opacity-85 dark:bg-white dark:text-black"
                        >
                            Mark Start
                        </button>
                        <button
                            type="button"
                            onClick={() => onTimeCapture("end", videoRef.current?.currentTime ?? 0)}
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
