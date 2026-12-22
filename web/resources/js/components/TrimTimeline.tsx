import React, { useRef, useState } from "react";
import { Lang, t } from "../i18n";
import { FILMSTRIP_FRAMES, TrimDrag, applyTrimDrag } from "../studio";
import { formatDuration } from "../types";

interface TrimTimelineProps {
    lang: Lang;
    duration: number;
    start: number;
    end: number;
    playhead: number;
    frames: readonly string[];
    /** `released` marks the end of a pointer drag. */
    onTrim: (start: number, end: number, kind: TrimDrag["kind"], released: boolean) => void;
}

export function TrimTimeline({
    lang,
    duration,
    start,
    end,
    playhead,
    frames,
    onTrim,
}: TrimTimelineProps): React.JSX.Element {
    const trackRef = useRef<HTMLDivElement | null>(null);
    const dragRef = useRef<TrimDrag | null>(null);
    const [focused, setFocused] = useState<"start" | "end" | null>(null);
    const ready = duration > 0.1;
    const left = ready ? Math.min(96, Math.max(0, (start / duration) * 100)) : 0;
    const right = ready ? Math.min(100, Math.max(left + 4, (end / duration) * 100)) : 100;

    const fracAt = (clientX: number): number => {
        const rect = trackRef.current?.getBoundingClientRect();
        if (!rect) return 0;
        return Math.max(0, Math.min(1, (clientX - rect.left) / Math.max(1, rect.width)));
    };

    const drag = (frac: number, released: boolean) => {
        const current = dragRef.current;
        if (!current) return;
        const [nextStart, nextEnd] = applyTrimDrag(current, frac, start, end, duration);
        onTrim(nextStart, nextEnd, current.kind, released);
    };

    const pointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
        if (!ready) return;
        e.preventDefault();
        const frac = fracAt(e.clientX);
        const startFrac = Math.max(0, Math.min(1, start / duration));
        const endFrac = Math.max(0, Math.min(1, end / duration));
        const width = e.currentTarget.getBoundingClientRect().width;
        const tolerance = Math.max(0.025, Math.min(0.075, 16 / Math.max(1, width)));
        if (Math.abs(frac - startFrac) <= tolerance) {
            dragRef.current = { kind: "start" };
        } else if (Math.abs(frac - endFrac) <= tolerance) {
            dragRef.current = { kind: "end" };
        } else if (frac > startFrac && frac < endFrac) {
            dragRef.current = {
                kind: "window",
                anchorFrac: frac,
                origStartFrac: startFrac,
                widthFrac: endFrac - startFrac,
            };
        } else {
            dragRef.current = { kind: frac < startFrac ? "start" : "end" };
        }
        e.currentTarget.setPointerCapture(e.pointerId);
        drag(frac, false);
    };

    const handle = (kind: "start" | "end") => (
        <span
            className={`flex h-full w-3 shrink-0 cursor-ew-resize items-center justify-center bg-[var(--accent)] ${
                focused === kind ? "outline-2 outline-offset-2 outline-white" : ""
            }`}
        >
            <span className="h-4 w-0.5 rounded-full bg-[var(--accent-foreground)]" />
        </span>
    );

    // Keyboard equivalent of the two handles.
    const keyboardRange = (kind: "start" | "end", value: number) => (
        <input
            type="range"
            min={0}
            max={ready ? duration : 0}
            step={duration < 100 ? 0.1 : 1}
            value={Math.min(value, duration)}
            disabled={!ready}
            onFocus={() => setFocused(kind)}
            onBlur={() => setFocused(null)}
            onChange={(e) => {
                const [nextStart, nextEnd] = applyTrimDrag(
                    { kind },
                    Number(e.target.value) / duration,
                    start,
                    end,
                    duration
                );
                onTrim(nextStart, nextEnd, kind, false);
            }}
            aria-label={t(lang, kind === "start" ? "edit.trim_start" : "edit.trim_end")}
            aria-valuetext={formatDuration(value)}
            className="sr-only"
        />
    );

    return (
        <div className="space-y-2 rounded-md border border-slate-800 bg-slate-900/70 p-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <h3 className="text-sm font-bold text-white">{t(lang, "edit.timeline")}</h3>
                <span className="text-xs text-slate-400">{t(lang, "edit.drag_hint")}</span>
            </div>
            {keyboardRange("start", start)}
            {keyboardRange("end", end)}
            <div
                ref={trackRef}
                onPointerDown={pointerDown}
                onPointerMove={(e) => drag(fracAt(e.clientX), false)}
                onPointerUp={(e) => {
                    drag(fracAt(e.clientX), true);
                    dragRef.current = null;
                }}
                className="relative h-16 w-full cursor-pointer touch-none overflow-hidden rounded select-none"
            >
                <div className="pointer-events-none absolute inset-0 flex gap-0.5">
                    {Array.from({ length: FILMSTRIP_FRAMES }, (_, index) => (
                        <div key={index} className="min-w-0 flex-1 overflow-hidden bg-slate-800">
                            {frames[index] && (
                                <img
                                    key={frames[index]}
                                    src={frames[index]}
                                    alt=""
                                    draggable={false}
                                    onError={(e) => (e.currentTarget.style.visibility = "hidden")}
                                    className="h-full w-full object-cover"
                                />
                            )}
                        </div>
                    ))}
                </div>
                <div
                    className="pointer-events-none absolute inset-y-0 left-0 bg-black/70"
                    style={{ width: `${left}%` }}
                />
                <div
                    className="pointer-events-none absolute inset-y-0 right-0 bg-black/70"
                    style={{ width: `${Math.max(0, 100 - right)}%` }}
                />
                <div
                    className="absolute inset-y-0 flex cursor-grab justify-between rounded border-2 border-[var(--accent)]"
                    style={{ left: `${left}%`, width: `${right - left}%` }}
                >
                    {handle("start")}
                    {handle("end")}
                </div>
                {ready && (
                    <div
                        className="pointer-events-none absolute inset-y-0 w-0.5 bg-red-500"
                        style={{
                            left: `${Math.max(0, Math.min(100, (playhead / duration) * 100))}%`,
                        }}
                    />
                )}
            </div>
            {ready && (
                <div className="accent-text text-center font-mono text-xs font-bold">
                    {formatDuration(start)} – {formatDuration(end)}
                </div>
            )}
            <div className="flex justify-between font-mono text-xs text-slate-400">
                <span>00:00</span>
                <span>{formatDuration(duration)}</span>
            </div>
        </div>
    );
}
