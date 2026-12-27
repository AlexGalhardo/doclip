import React from "react";
import { Link } from "@inertiajs/react";
import { Download, Lightbulb, type LucideIcon } from "lucide-react";
import { buttonClass } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { cx } from "../ui/cx";
import { LEARN_ICONS } from "./icons";
import type { Bar, Note } from "./types";

export function ContentIcon({
    name,
    className,
}: {
    name: string;
    className?: string;
}): React.JSX.Element | null {
    const Icon = LEARN_ICONS[name];
    return Icon ? <Icon aria-hidden="true" className={cx("shrink-0", className)} /> : null;
}

export function learnImage(name: string): string {
    return `/learn/images/${name}.jpg`;
}

export function Heading({
    id,
    title,
    children,
}: {
    id?: string;
    title: string;
    children?: React.ReactNode;
}): React.JSX.Element {
    return (
        <div className="flex flex-col gap-1.5">
            <h2 id={id} className="text-section font-bold text-balance">
                {title}
            </h2>
            {children && <p className="text-body text-muted">{children}</p>}
        </div>
    );
}

/** An icon, a title and a sentence in a box of their own, as one item of a list. */
export function NoteCard({ note, tag }: { note: Note; tag?: string }): React.JSX.Element {
    return (
        <li className="flex gap-3 rounded-panel border border-line bg-canvas p-4">
            <ContentIcon name={note.icon} className="mt-0.5 size-[1.375rem] text-accent" />
            <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <h3 className="text-body font-semibold">{note.title}</h3>
                    {tag && (
                        <span className="rounded bg-accent-soft px-2.5 py-1 text-label font-semibold text-accent">
                            {tag}
                        </span>
                    )}
                </div>
                <p className="text-support text-muted">{note.body}</p>
            </div>
        </li>
    );
}

export function Callout({
    tone,
    icon: Icon,
    title,
    children,
}: {
    tone: "warn" | "info";
    icon: LucideIcon;
    title: string;
    children: React.ReactNode;
}): React.JSX.Element {
    const soft = tone === "warn" ? "bg-warn-soft" : "bg-info-soft";
    const text = tone === "warn" ? "text-warn" : "text-info";
    return (
        <div className={cx("flex gap-3 rounded-panel p-4", soft)}>
            <Icon aria-hidden="true" className={cx("mt-0.5 size-[1.375rem] shrink-0", text)} />
            <div className="min-w-0 flex-1">
                <h3 className={cx("text-body font-bold", text)}>{title}</h3>
                <p className="text-support">{children}</p>
            </div>
        </div>
    );
}

export function Tip({ children }: { children: React.ReactNode }): React.JSX.Element {
    return (
        <Panel className="flex gap-3 p-4">
            <Lightbulb aria-hidden="true" className="size-[1.375rem] shrink-0 text-warn" />
            <p className="min-w-0 flex-1 text-support">{children}</p>
        </Panel>
    );
}

/** One accent bar per value, all on the same scale, with the value written at its end. */
export function SizeChart({ bars }: { bars: Bar[] }): React.JSX.Element {
    const largest = Math.max(1, ...bars.map((bar) => bar.mb));
    return (
        <ul className="grid grid-cols-[max-content_minmax(0,1fr)] gap-x-4 gap-y-4">
            {bars.map((bar) => (
                <li key={bar.label} className="col-span-2 grid grid-cols-subgrid items-center">
                    <span className="text-support text-muted">{bar.label}</span>
                    <span className="flex min-w-0 items-center gap-2.5">
                        {/* The 5rem left over is where the value of the longest bar goes. */}
                        <span
                            aria-hidden="true"
                            className="h-4 min-w-1.5 shrink-0 rounded-sm bg-accent"
                            style={{ width: `calc((100% - 5rem) * ${bar.mb / largest})` }}
                        />
                        <span className="text-support font-semibold whitespace-nowrap">{bar.shown}</span>
                    </span>
                </li>
            ))}
        </ul>
    );
}

export function QualityTag({
    lossless,
    children,
}: {
    lossless: boolean;
    children: React.ReactNode;
}): React.JSX.Element {
    return (
        <span
            className={cx(
                "inline-flex rounded px-2.5 py-1 text-label font-semibold whitespace-nowrap",
                lossless ? "bg-ok-soft text-ok" : "bg-info-soft text-info"
            )}
        >
            {children}
        </span>
    );
}

export function DownloadLink({ label }: { label: string }): React.JSX.Element {
    return (
        <Link href="/download" className={cx(buttonClass("primary"), "w-full")}>
            <Download aria-hidden="true" className="size-[1.2em] shrink-0" />
            {label}
        </Link>
    );
}
