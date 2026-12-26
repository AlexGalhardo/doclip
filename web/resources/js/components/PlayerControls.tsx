import React, { useEffect, useState } from "react";
import { Maximize, Minimize, Pause, Play, Volume2, VolumeX } from "lucide-react";
import { formatDuration, pushToast } from "../types";
import { Lang, t } from "../i18n";
import { PlayerVolume, setVolumePct, toggleMute } from "../playerVolume";

export function useIsFullscreen(ref: React.RefObject<HTMLElement | null>): boolean {
    const [active, setActive] = useState(false);
    useEffect(() => {
        const sync = () =>
            setActive(ref.current !== null && document.fullscreenElement === ref.current);
        document.addEventListener("fullscreenchange", sync);
        return () => document.removeEventListener("fullscreenchange", sync);
    }, [ref]);
    return active;
}

interface SeekBarProps {
    lang: Lang;
    currentTime: number;
    duration: number;
    onSeek: (time: number) => void;
    className?: string;
}

export function SeekBar({
    lang,
    currentTime,
    duration,
    onSeek,
    className = "",
}: SeekBarProps): React.JSX.Element {
    return (
        <input
            type="range"
            min={0}
            max={duration > 0 ? duration : 0}
            step="any"
            value={Math.min(currentTime, duration)}
            disabled={duration <= 0}
            onChange={(e) => onSeek(Number(e.target.value))}
            aria-label={t(lang, "player.timeline_hint")}
            aria-valuetext={`${formatDuration(currentTime)} / ${formatDuration(duration)}`}
            title={t(lang, "player.timeline_hint")}
            className={`player-range block h-2 w-full cursor-pointer ${className}`}
        />
    );
}

interface VolumeControlProps {
    lang: Lang;
    volume: PlayerVolume;
    /** A shorter slider without the number, for a narrow player. */
    compact?: boolean;
}

export function VolumeControl({
    lang,
    volume,
    compact = false,
}: VolumeControlProps): React.JSX.Element {
    const shown = volume.muted ? 0 : volume.pct;
    const muteLabel = t(lang, shown === 0 ? "player.unmute" : "player.mute");
    return (
        <div className="flex items-center gap-1.5">
            <button
                type="button"
                onClick={toggleMute}
                aria-label={muteLabel}
                title={muteLabel}
                className="rounded-md p-1.5 transition hover:bg-current/20"
            >
                {shown === 0 ? <VolumeX className="h-4 w-4" /> : <Volume2 className="h-4 w-4" />}
            </button>
            <input
                type="range"
                min={0}
                max={100}
                value={shown}
                onChange={(e) => setVolumePct(Number(e.target.value))}
                aria-label={t(lang, "player.volume")}
                title={t(lang, "player.volume")}
                // In a narrow player the slider leaves and the mute button stays.
                className={`player-range h-1 cursor-pointer ${compact ? "w-14 @max-[26rem]:hidden" : "w-20"}`}
            />
            {!compact && (
                <span className="w-7 text-right font-mono text-xs tabular-nums">{shown}</span>
            )}
        </div>
    );
}

interface FullscreenButtonProps {
    lang: Lang;
    targetRef: React.RefObject<HTMLElement | null>;
    active: boolean;
}

export function FullscreenButton({
    lang,
    targetRef,
    active,
}: FullscreenButtonProps): React.JSX.Element {
    const label = t(lang, active ? "player.exit_fullscreen" : "player.fullscreen");
    const toggle = () => {
        const target = targetRef.current;
        if (!target) return;
        // Compare with the target: the whole document may already be fullscreen from Settings.
        const request =
            document.fullscreenElement === target
                ? document.exitFullscreen()
                : target.requestFullscreen?.();
        request?.catch(() => pushToast("warning", t(lang, "player.fullscreen_blocked")));
    };
    return (
        <button
            type="button"
            onClick={toggle}
            aria-label={label}
            title={label}
            className="rounded-md p-1.5 transition hover:bg-current/20"
        >
            {active ? <Minimize className="h-4 w-4" /> : <Maximize className="h-4 w-4" />}
        </button>
    );
}

interface PlayerBarProps {
    lang: Lang;
    volume: PlayerVolume;
    playing: boolean;
    currentTime: number;
    duration: number;
    onTogglePlay: () => void;
    onSeek: (time: number) => void;
    fullscreen?: Omit<FullscreenButtonProps, "lang">;
}

/** Complete transport row for players without their own overlay. */
export function PlayerBar({
    lang,
    volume,
    playing,
    currentTime,
    duration,
    onTogglePlay,
    onSeek,
    fullscreen,
}: PlayerBarProps): React.JSX.Element {
    const playLabel = t(lang, playing ? "btn.pause" : "btn.play");
    return (
        <div className="space-y-1.5 px-3 py-2">
            <SeekBar lang={lang} currentTime={currentTime} duration={duration} onSeek={onSeek} />
            <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-1.5">
                    <button
                        type="button"
                        onClick={onTogglePlay}
                        aria-label={playLabel}
                        title={playLabel}
                        className="rounded-md p-1.5 transition hover:bg-current/20"
                    >
                        {playing ? (
                            <Pause className="h-4 w-4 fill-current" />
                        ) : (
                            <Play className="h-4 w-4 fill-current" />
                        )}
                    </button>
                    <span className="font-mono text-xs">
                        {formatDuration(currentTime)} / {formatDuration(duration)}
                    </span>
                </div>
                <div className="flex items-center gap-1.5">
                    <VolumeControl lang={lang} volume={volume} />
                    {fullscreen && <FullscreenButton lang={lang} {...fullscreen} />}
                </div>
            </div>
        </div>
    );
}
