import React from "react";
import { AlertTriangle, Package } from "lucide-react";
import { Panel } from "../ui/Panel";
import { cx } from "../ui/cx";
import { Callout, ContentIcon, Heading, NoteCard, learnImage } from "./parts";
import type { Basics, Kind } from "./types";

const FRAMES = ["frame_1", "frame_2", "frame_3"];
/** The original, then the 1st, 3rd and 10th new compression: the order of `basics.copies`. */
const COPIES = ["frame_1", "copy_1", "copy_3", "copy_10"];
/** What is drawn under each of the two examples: the tracks inside that file. */
const EXAMPLE_TRACKS = [["audio-lines"], ["film", "audio-lines", "audio-lines", "captions"]];
/** Heights of the drawn sound wave, in percent. */
const WAVE = [
    30, 50, 80, 55, 35, 65, 100, 70, 40, 25, 60, 90, 75, 45, 30, 50, 85, 60, 35, 55,
];

function Track({ label, children }: { label: string; children: React.ReactNode }): React.JSX.Element {
    return (
        <div className="grid grid-cols-[5rem_minmax(0,1fr)] items-center gap-3 rounded-control bg-surface p-3">
            <span className="text-label font-semibold break-words text-muted">{label}</span>
            {children}
        </div>
    );
}

/** The drawing of a file as a box holding pictures, sound and subtitles. */
function FileBox({ basics }: { basics: Basics }): React.JSX.Element {
    return (
        <div className="flex flex-col gap-2.5 rounded-panel border-2 border-accent bg-canvas p-3">
            <p className="flex items-center gap-2.5 px-1 py-1 text-body font-bold">
                <Package aria-hidden="true" className="size-6 shrink-0 text-accent" />
                <span className="min-w-0 break-all">{basics.file_name}</span>
            </p>
            <Track label={basics.track_picture}>
                <div className="flex gap-2">
                    {FRAMES.map((frame, index) => (
                        <img
                            key={frame}
                            src={learnImage(frame)}
                            alt={`${basics.track_picture} ${index + 1}`}
                            className="aspect-video w-full max-w-40 min-w-0 flex-1 rounded object-cover"
                        />
                    ))}
                </div>
            </Track>
            <Track label={basics.track_sound}>
                <div aria-hidden="true" className="flex h-16 items-center gap-1.5 overflow-hidden">
                    {[...WAVE, ...WAVE, ...WAVE].map((height, index) => (
                        <span
                            key={index}
                            className="w-1 shrink-0 rounded-full bg-accent"
                            style={{ height: `${height}%` }}
                        />
                    ))}
                </div>
            </Track>
            <Track label={basics.track_subtitle}>
                <p className="rounded bg-raised px-3 py-3 text-support">{basics.subtitle_sample}</p>
            </Track>
        </div>
    );
}

function KindCard({ kind, lossless }: { kind: Kind; lossless: boolean }): React.JSX.Element {
    return (
        <div
            className={cx(
                "flex flex-col gap-2 rounded-panel p-4",
                lossless ? "bg-ok-soft" : "bg-info-soft"
            )}
        >
            <h3 className={cx("text-body font-bold", lossless ? "text-ok" : "text-info")}>
                {kind.title}
            </h3>
            <p className="text-support">{kind.formats}</p>
            <p className="mt-auto text-label text-muted">{kind.note}</p>
        </div>
    );
}

export function BasicsTab({ basics }: { basics: Basics }): React.JSX.Element {
    return (
        <div className="flex flex-col gap-3">
            <div className="grid grid-cols-1 gap-4 @6xl:grid-cols-[minmax(0,1.45fr)_minmax(0,1fr)]">
                <Panel className="@container flex flex-col gap-5 p-5">
                    <Heading title={basics.heading}>{basics.intro}</Heading>
                    <div className="grid grid-cols-1 items-start gap-4 @3xl:grid-cols-[minmax(0,1.8fr)_minmax(0,1fr)]">
                        <FileBox basics={basics} />
                        <ul className="flex flex-col gap-3">
                            {basics.notes.map((note) => (
                                <NoteCard key={note.title} note={note} />
                            ))}
                        </ul>
                    </div>
                    <div className="flex flex-col gap-2.5">
                        <h3 className="text-body font-semibold">{basics.examples_heading}</h3>
                        <ul className="grid grid-cols-1 gap-4 @xl:grid-cols-2">
                            {basics.examples.map((example, index) => (
                                <li
                                    key={example.title}
                                    className="flex flex-col gap-2 rounded-panel border border-line bg-canvas p-4"
                                >
                                    <p className="text-body font-bold break-all">{example.title}</p>
                                    <p className="text-support text-muted">{example.body}</p>
                                    <div className="mt-auto flex gap-3 pt-1">
                                        {(EXAMPLE_TRACKS[index] ?? [example.icon]).map((icon, at) => (
                                            <ContentIcon key={at} name={icon} className="size-6 text-accent" />
                                        ))}
                                    </div>
                                </li>
                            ))}
                        </ul>
                    </div>
                </Panel>

                <Panel className="@container flex flex-col gap-5 p-5">
                    <Heading title={basics.loss_heading}>{basics.loss_intro}</Heading>
                    <div className="flex flex-col gap-2.5">
                        <h3 className="text-body font-semibold">{basics.copies_heading}</h3>
                        <ul className="grid grid-cols-2 gap-3 @lg:grid-cols-4">
                            {COPIES.map((picture, index) => (
                                <li key={picture}>
                                    <figure className="flex flex-col gap-1.5">
                                        <img
                                            src={learnImage(picture)}
                                            alt={`${basics.copies_heading}: ${basics.copies[index]}`}
                                            className="aspect-video w-full rounded object-cover"
                                        />
                                        <figcaption className="text-center text-label text-muted">
                                            {basics.copies[index]}
                                        </figcaption>
                                    </figure>
                                </li>
                            ))}
                        </ul>
                        <p className="text-label text-dim">{basics.copies_note}</p>
                    </div>
                    <div className="grid grid-cols-1 gap-4 @md:grid-cols-2">
                        <KindCard kind={basics.lossy} lossless={false} />
                        <KindCard kind={basics.lossless} lossless />
                    </div>
                    <Callout tone="warn" icon={AlertTriangle} title={basics.warning_title}>
                        {basics.warning_body}
                    </Callout>
                </Panel>
            </div>
            <p className="text-floor text-dim">{basics.credit}</p>
        </div>
    );
}
