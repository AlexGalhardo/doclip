import React, { useRef } from "react";
import { router } from "@inertiajs/react";
import { Music, Pause, Play, SkipBack, SkipForward, X } from "lucide-react";
import { Lang, t } from "../i18n";
import { PlayerTrack } from "../playerQueue";
import {
    closeSession,
    miniKind,
    stepSession,
    togglePlay,
    useElementState,
    usePlayerSession,
} from "../playerSession";
import { PlayerVolume } from "../playerVolume";
import { formatDuration } from "../types";
import { MediaSlot } from "./MediaSlot";
import {
    FullscreenButton,
    RepeatButton,
    SeekBar,
    VolumeControl,
    useIsFullscreen,
} from "./PlayerControls";

interface MiniProps {
    lang: Lang;
    track: PlayerTrack;
    element: HTMLVideoElement;
}

const BUTTON = "rounded-md p-1.5 transition hover:bg-current/20";

function AudioBar({
    lang,
    track,
    element,
    volume,
}: MiniProps & { volume: PlayerVolume }): React.JSX.Element {
    const state = useElementState(element);
    const duration = state.duration || track.durationSecs;
    const playLabel = t(lang, state.playing ? "btn.pause" : "btn.play");

    return (
        <div
            role="region"
            aria-label={t(lang, "player.mini")}
            className="fixed right-0 bottom-0 left-0 z-10 flex items-center gap-2 border-t border-line bg-surface px-3 py-2.5 text-fg sm:gap-4 sm:px-4 lg:left-[var(--app-sidebar-w,0px)]"
        >
            <div
                className="flex h-14 w-14 shrink-0 items-center justify-center overflow-hidden rounded-md"
                style={{ background: "var(--accent)", color: "var(--accent-foreground)" }}
            >
                {track.posterUrl ? (
                    <img src={track.posterUrl} alt="" className="h-full w-full object-cover" />
                ) : (
                    <Music className="h-6 w-6" />
                )}
            </div>
            <div className="w-20 min-w-0 shrink-0 sm:w-52">
                <div className="truncate text-sm font-bold">{track.title}</div>
                <div className="truncate text-xs opacity-70">
                    {track.folder} · {(track.format ?? "mp3").toUpperCase()}
                </div>
            </div>

            <div className="flex min-w-0 flex-1 flex-col items-center gap-1">
                <div className="flex items-center gap-3">
                    <button
                        type="button"
                        onClick={() => stepSession(-1)}
                        aria-label={t(lang, "player.previous")}
                        title={t(lang, "player.previous")}
                        className={BUTTON}
                    >
                        <SkipBack className="h-4 w-4" />
                    </button>
                    <button
                        type="button"
                        onClick={() => togglePlay(element)}
                        aria-label={playLabel}
                        title={playLabel}
                        className="flex h-9 w-9 items-center justify-center rounded-full transition hover:scale-105"
                        style={{ background: "var(--accent)", color: "var(--accent-foreground)" }}
                    >
                        {state.playing ? (
                            <Pause className="h-4 w-4 fill-current" />
                        ) : (
                            <Play className="ml-0.5 h-4 w-4 fill-current" />
                        )}
                    </button>
                    <button
                        type="button"
                        onClick={() => stepSession(1)}
                        aria-label={t(lang, "player.next")}
                        title={t(lang, "player.next")}
                        className={BUTTON}
                    >
                        <SkipForward className="h-4 w-4" />
                    </button>
                    <RepeatButton lang={lang} />
                </div>
                <div className="flex w-full max-w-3xl items-center gap-2 font-mono text-xs">
                    <span>{formatDuration(state.currentTime)}</span>
                    <SeekBar
                        lang={lang}
                        currentTime={state.currentTime}
                        duration={duration}
                        onSeek={(time) => {
                            element.currentTime = time;
                        }}
                    />
                    <span>{formatDuration(duration)}</span>
                </div>
            </div>

            <div className="hidden sm:block">
                <VolumeControl lang={lang} volume={volume} />
            </div>
            <button
                type="button"
                onClick={closeSession}
                aria-label={t(lang, "btn.close")}
                title={t(lang, "btn.close")}
                className={BUTTON}
            >
                <X className="h-4 w-4" />
            </button>
        </div>
    );
}

function VideoWindow({ lang, track, element }: MiniProps): React.JSX.Element {
    const windowRef = useRef<HTMLDivElement | null>(null);
    const isFullscreen = useIsFullscreen(windowRef);
    const state = useElementState(element);
    const playLabel = t(lang, state.playing ? "btn.pause" : "btn.play");

    return (
        <div
            ref={windowRef}
            role="region"
            aria-label={t(lang, "player.mini")}
            className="fixed right-4 bottom-4 z-10 flex w-[min(26rem,90vw)] flex-col overflow-hidden rounded-panel border bg-[#000] text-[#fff] shadow-2xl on-video"
            style={{ borderColor: "var(--accent-on-dark)" }}
        >
            <div
                onClick={() => togglePlay(element)}
                className={`relative cursor-pointer ${isFullscreen ? "min-h-0 flex-1" : "aspect-video"}`}
            >
                <MediaSlot
                    element={element}
                    className="h-full w-full bg-[#000] object-contain"
                    poster={track.posterUrl ?? undefined}
                    pageView={false}
                />
                <button
                    type="button"
                    onClick={(e) => {
                        e.stopPropagation();
                        closeSession();
                    }}
                    aria-label={t(lang, "btn.close")}
                    title={t(lang, "btn.close")}
                    className="absolute top-2 right-2 rounded-md bg-black/70 p-1 hover:bg-[#000]"
                >
                    <X className="h-4 w-4" />
                </button>
            </div>
            <div className="flex items-center gap-2 px-2 py-1.5">
                <button
                    type="button"
                    onClick={() => togglePlay(element)}
                    aria-label={playLabel}
                    title={playLabel}
                    className={BUTTON}
                >
                    {state.playing ? (
                        <Pause className="h-4 w-4 fill-current" />
                    ) : (
                        <Play className="h-4 w-4 fill-current" />
                    )}
                </button>
                <span className="min-w-0 flex-1 truncate text-sm font-semibold">{track.title}</span>
                {track.assetId !== null && (
                    <button
                        type="button"
                        onClick={() => router.visit(track.originUrl)}
                        className="accent-chip rounded-md px-2 py-1 text-xs font-bold"
                    >
                        {t(lang, "player.open")}
                    </button>
                )}
                <RepeatButton lang={lang} onVideo />
                <FullscreenButton lang={lang} targetRef={windowRef} active={isFullscreen} />
            </div>
            <div className="px-2 pb-2">
                <SeekBar
                    lang={lang}
                    currentTime={state.currentTime}
                    duration={state.duration || track.durationSecs}
                    onSeek={(time) => {
                        element.currentTime = time;
                    }}
                />
            </div>
        </div>
    );
}

/** Keeps the session reachable on screens that do not show its media. */
export function MiniPlayer({
    lang,
    volume,
}: {
    lang: Lang;
    volume: PlayerVolume;
}): React.JSX.Element | null {
    const session = usePlayerSession();
    const kind = miniKind(session);
    const { track, element } = session;
    if (!kind || !track || !element) return null;
    return kind === "audio" ? (
        <AudioBar lang={lang} track={track} element={element} volume={volume} />
    ) : (
        <VideoWindow lang={lang} track={track} element={element} />
    );
}
