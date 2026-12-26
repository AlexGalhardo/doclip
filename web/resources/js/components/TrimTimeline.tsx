import React, { useRef, useState } from "react";
import { Lang, t } from "../i18n";
import { FILMSTRIP_FRAMES, TrimDrag, applyTrimDrag } from "../studio";
import { formatDuration } from "../types";
import { Panel } from "./ui/Panel";
import { cx } from "./ui/cx";

interface TrimTimelineProps {
    lang: Lang;
    duration: number;
    start: number;
    end: number;
    playhead: number;
    frames: readonly string[];
    /** `released` marks the end of a pointer drag. */
    onTrim: (start: number, end: number, kind: TrimDrag["kind"], released: boolean) => void;
    /** Buttons next to the title. */
    actions?: React.ReactNode;
}

export function TrimTimeline({
    lang,
    duration,
    start,
    end,
    playhead,
    frames,
    onTrim,
    actions,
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
            className={cx(
                "flex h-full w-4 shrink-0 cursor-ew-resize items-center justify-center bg-accent",
                focused === kind && "outline-2 outline-offset-2 outline-fg"
            )}
        >
            <span className="h-1/3 w-0.5 rounded-full bg-on-accent" />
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
            data-ui
        />
    );

    const selected = Math.max(0, end - start);
    return (
        <Panel className="px-5 py-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <h2 className="text-support font-semibold">{t(lang, "edit.drag_hint")}</h2>
                <span className="flex flex-wrap items-center gap-3">
                    {actions}
                    {ready && (
                        <span className="text-support font-semibold text-accent tabular-nums">
                            {t(lang, "edit.cut_duration").replace("{t}", formatDuration(selected))}
                        </span>
                    )}
                </span>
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
                className="relative mt-3 h-[5.25rem] w-full cursor-pointer touch-none rounded-control select-none"
            >
                <div className="pointer-events-none absolute inset-0 flex gap-0.5 overflow-hidden rounded-control">
                    {Array.from({ length: FILMSTRIP_FRAMES }, (_, index) => (
                        <div key={index} className="min-w-0 flex-1 overflow-hidden bg-raised">
                            {frames[index] && (
                                <img
                                    key={frames[index]}
                                    src={frames[index]}
                                    alt=""
                                    draggable={false}
                                    onError={(e) => (e.currentTarget.style.visibility = "hidden")}
                                    className="size-full object-cover"
                                />
                            )}
                        </div>
                    ))}
                </div>
                <div
                    className="pointer-events-none absolute inset-y-0 left-0 bg-[#000000b3]"
                    style={{ width: `${left}%` }}
                />
                <div
                    className="pointer-events-none absolute inset-y-0 right-0 bg-[#000000b3]"
                    style={{ width: `${Math.max(0, 100 - right)}%` }}
                />
                <div
                    className="absolute -inset-y-0.5 flex cursor-grab justify-between rounded-control border-3 border-accent"
                    style={{ left: `${left}%`, width: `${right - left}%` }}
                >
                    {handle("start")}
                    {handle("end")}
                </div>
                {ready && (
                    <div
                        className="pointer-events-none absolute -inset-y-2 w-0.5 bg-[#fff] shadow"
                        style={{
                            left: `${Math.max(0, Math.min(100, (playhead / duration) * 100))}%`,
                        }}
                    />
                )}
            </div>
            <div className="mt-2.5 flex justify-between gap-2 text-label text-muted tabular-nums">
                <span>00:00</span>
                {ready && (
                    <span className="font-semibold text-accent">
                        {formatDuration(start)} – {formatDuration(end)}
                    </span>
                )}
                <span>{formatDuration(duration)}</span>
            </div>
        </Panel>
    );
}
