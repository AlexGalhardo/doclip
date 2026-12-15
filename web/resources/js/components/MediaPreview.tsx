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
    onTimeCapture,
    onMetadataLoaded,
}: MediaPreviewProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const videoRef = useRef<HTMLVideoElement | null>(null);
    const containerRef = useRef<HTMLDivElement | null>(null);
    const dragOriginRef = useRef<{ x: number; y: number } | null>(null);

    const [playing, setPlaying] = useState(false);
    const [speed, setSpeed] = useState<number>(1);
    const [currentTime, setCurrentTime] = useState<number>(0);
    const [mediaDuration, setMediaDuration] = useState<number>(0);
    const [extractingMp3, setExtractingMp3] = useState(false);

    const src = localUrl || (asset ? `/media/${asset.id}` : null);
    const isAudio = asset ? asset.format.toLowerCase() === "mp3" : false;
    const title = localName || asset?.title || "Video Preview";
    const sizeBytes = localSizeBytes ?? asset?.size_bytes ?? 0;
    const duration = mediaDuration || localDuration || asset?.duration_secs || 0;
    const width = localWidth ?? asset?.width ?? 0;
    const height = localHeight ?? asset?.height ?? 0;

    useEffect(() => {
        if (videoRef.current) {
            videoRef.current.playbackRate = speed;
        }
    }, [speed, src]);

    // Stage 1 remote URL preview
    if (remotePreview) {
        return (
            <div className="overflow-hidden rounded-2xl border border-indigo-500/70 bg-slate-950 shadow-xl">
                <div className="flex items-center justify-between gap-2 border-b border-slate-800 bg-slate-900/90 px-4 py-2.5">
                    <div className="min-w-0">
                        <div className="truncate text-sm font-semibold text-white">
                            {remotePreview.title}
                        </div>
                        <div className="text-xs text-slate-400">
                            Preview · {formatDuration(remotePreview.duration_secs)}
                            {remotePreview.width > 0 &&
                                ` · ${remotePreview.width}×${remotePreview.height}`}
                        </div>
                    </div>
                    <span className="shrink-0 rounded-full bg-indigo-600 px-2.5 py-0.5 text-xs font-semibold text-white">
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
                        <div className="text-xs text-slate-300">
                            Preview loaded — starting download...
                        </div>
                    )}
                </div>
            </div>
        );
    }

    if (!src) {
        return (
            <div className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-slate-700/80 bg-slate-900/50 p-10 text-center text-slate-400">
                <Film className="mb-3 h-10 w-10 text-indigo-400/70" />
                <p className="text-sm font-medium text-slate-300">Video Preview Player (up to 2x)</p>
                <p className="mt-1 text-xs text-slate-500">
                    Select any video to watch with clickable timeline, Play/Pause, 0.5x–2x speed and
                    MP3 audio extraction.
                </p>
            </div>
        );
    }

    const togglePlayPause = () => {
        const el = videoRef.current;
        if (!el) return;
        if (el.paused) void el.play();
        else el.pause();
    };

    const seekBy = (delta: number) => {
        const el = videoRef.current;
        if (!el) return;
        el.currentTime = Math.max(0, Math.min(el.duration || duration || 600, el.currentTime + delta));
    };

    const seekToStart = () => {
        const el = videoRef.current;
        if (el) el.currentTime = 0;
    };

    const handleTimelineClick = (e: React.MouseEvent<HTMLDivElement>) => {
        const el = videoRef.current;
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

    // Visual mouse-drag crop handlers (Task 9)
    const handleCropPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
        if (!interactiveCrop || !onCropChange || !containerRef.current || width <= 0 || height <= 0)
            return;
        e.preventDefault();
        const rect = containerRef.current.getBoundingClientRect();
        const nx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const ny = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
        dragOriginRef.current = { x: nx, y: ny };
        e.currentTarget.setPointerCapture(e.pointerId);
    };

    const handleCropPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
        if (
            !interactiveCrop ||
            !onCropChange ||
            !dragOriginRef.current ||
            !containerRef.current ||
            width <= 0 ||
            height <= 0
        ) {
            return;
        }
        const rect = containerRef.current.getBoundingClientRect();
        const cx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
        const cy = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
        const ox = dragOriginRef.current.x;
        const oy = dragOriginRef.current.y;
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
        dragOriginRef.current = null;
    };

    const progressPct = duration > 0 ? Math.min(100, Math.max(0, (currentTime / duration) * 100)) : 0;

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
        <div className="overflow-hidden rounded-2xl border border-slate-800 bg-slate-950 shadow-xl">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800/80 bg-slate-900/80 px-4 py-2.5">
                <div className="flex min-w-0 items-center gap-2">
                    {isAudio ? (
                        <Music className="h-4 w-4 shrink-0 text-fuchsia-400" />
                    ) : (
                        <Film className="h-4 w-4 shrink-0 text-indigo-400" />
                    )}
                    <span className="truncate text-sm font-semibold text-slate-100">{title}</span>
                </div>
                <div className="flex flex-wrap items-center gap-2 text-xs text-slate-400">
                    {asset && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-slate-800 px-2.5 py-0.5 text-slate-200">
                            <Folder className="h-3 w-3 text-indigo-400" />
                            {asset.vault_name}
                        </span>
                    )}
                    {asset?.created_at && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-slate-800 px-2 py-0.5">
                            <Calendar className="h-3 w-3" />
                            {asset.created_at}
                        </span>
                    )}
                    <span className="inline-flex items-center gap-1 rounded-full bg-slate-800 px-2 py-0.5">
                        <Clock className="h-3 w-3" />
                        {formatDuration(duration)}
                    </span>
                    <span className="inline-flex items-center gap-1 rounded-full bg-slate-800 px-2 py-0.5">
                        <HardDrive className="h-3 w-3" />
                        {formatBytes(sizeBytes)}
                    </span>
                    {width > 0 && height > 0 && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-slate-800 px-2 py-0.5">
                            <Maximize2 className="h-3 w-3" />
                            {width}×{height}
                        </span>
                    )}
                </div>
            </div>

            <div className="relative flex items-center justify-center bg-black p-2">
                {isAudio ? (
                    <div className="flex w-full flex-col items-center gap-4 px-4 py-10">
                        <div className="flex h-16 w-16 items-center justify-center rounded-2xl bg-gradient-to-br from-indigo-500 to-fuchsia-600 shadow-lg">
                            <Music className="h-8 w-8 text-white" />
                        </div>
                        <audio controls preload="metadata" src={src} className="w-full max-w-lg" />
                    </div>
                ) : (
                    <div
                        ref={containerRef}
                        onPointerDown={handleCropPointerDown}
                        onPointerMove={handleCropPointerMove}
                        onPointerUp={handleCropPointerUp}
                        className={`relative inline-block max-h-[460px] max-w-full select-none ${
                            interactiveCrop ? "cursor-crosshair" : ""
                        }`}
                    >
                        <video
                            ref={videoRef}
                            key={src}
                            controls={!interactiveCrop}
                            preload="metadata"
                            playsInline
                            src={src}
                            className="max-h-[420px] max-w-full rounded-lg bg-black"
                            onPlay={() => setPlaying(true)}
                            onPause={() => setPlaying(false)}
                            onTimeUpdate={(e) => setCurrentTime(e.currentTarget.currentTime)}
                            onLoadedMetadata={(e) => {
                                const el = e.currentTarget;
                                el.playbackRate = speed;
                                setMediaDuration(el.duration || 0);
                                onMetadataLoaded?.({
                                    duration: el.duration || 0,
                                    width: el.videoWidth || 0,
                                    height: el.videoHeight || 0,
                                });
                            }}
                        />
                        {overlayStyle && (
                            <div
                                className="pointer-events-none absolute border-2 border-amber-400 bg-amber-400/20 shadow-[0_0_0_9999px_rgba(0,0,0,0.45)]"
                                style={overlayStyle}
                            />
                        )}
                    </div>
                )}
            </div>

            {/* Clickable Timeline + Play/Pause + Speed 0.5x..2x + Save Audio (.mp3) */}
            {!isAudio && (
                <div className="space-y-2.5 border-t border-slate-800 bg-slate-900/80 px-4 py-3">
                    {/* Task 8: Clickable YouTube-style timeline scrubber */}
                    <div className="space-y-1">
                        <div
                            onClick={handleTimelineClick}
                            title="Click anywhere to jump"
                            className="group relative h-3 w-full cursor-pointer overflow-hidden rounded-full bg-slate-800"
                        >
                            <div
                                className="h-full rounded-full bg-indigo-500 transition-all duration-75"
                                style={{ width: `${progressPct}%` }}
                            />
                        </div>
                        <div className="flex items-center justify-between text-xs text-slate-400">
                            <span>
                                {formatDuration(currentTime)} / {formatDuration(duration)}
                            </span>
                            <span>
                                {t(lang, "player.speed")} {speed}x
                            </span>
                        </div>
                    </div>

                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex flex-wrap items-center gap-1.5">
                            <button
                                type="button"
                                onClick={togglePlayPause}
                                className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-indigo-500"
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
                                onClick={seekToStart}
                                className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-slate-200 hover:bg-slate-800"
                            >
                                <RotateCcw className="h-3 w-3" /> 0:00
                            </button>
                            <button
                                type="button"
                                onClick={() => seekBy(-5)}
                                className="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-slate-200 hover:bg-slate-800"
                            >
                                -5s
                            </button>
                            <button
                                type="button"
                                onClick={() => seekBy(5)}
                                className="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-slate-200 hover:bg-slate-800"
                            >
                                +5s
                            </button>
                        </div>

                        {asset && (
                            <button
                                type="button"
                                disabled={extractingMp3}
                                onClick={handleExtractMp3}
                                className="inline-flex items-center gap-1.5 rounded-lg border border-fuchsia-500/60 bg-fuchsia-600 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-fuchsia-500 disabled:opacity-50"
                            >
                                <Download className="h-3.5 w-3.5" />
                                {extractingMp3 ? "Saving .mp3..." : t(lang, "btn.extract_mp3")}
                            </button>
                        )}
                    </div>

                    <div className="flex flex-wrap items-center gap-1.5">
                        <span className="inline-flex items-center gap-1 text-xs text-slate-400">
                            <Gauge className="h-3.5 w-3.5 text-indigo-400" />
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
                                            ? "bg-indigo-600 text-white"
                                            : "border border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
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
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-slate-800 bg-slate-900/70 px-4 py-2">
                    <span className="text-xs text-slate-400">Mark exact trim timestamps:</span>
                    <div className="flex items-center gap-2">
                        <button
                            type="button"
                            onClick={() =>
                                onTimeCapture("start", videoRef.current?.currentTime ?? 0)
                            }
                            className="rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-indigo-500"
                        >
                            Mark Start
                        </button>
                        <button
                            type="button"
                            onClick={() =>
                                onTimeCapture("end", videoRef.current?.currentTime ?? 0)
                            }
                            className="rounded-lg bg-fuchsia-600 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-fuchsia-500"
                        >
                            Mark End
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}
