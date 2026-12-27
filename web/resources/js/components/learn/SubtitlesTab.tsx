import React from "react";
import { Check } from "lucide-react";
import { Panel } from "../ui/Panel";
import { Tag } from "../ui/StatusBar";
import { cx } from "../ui/cx";
import { Heading, NoteCard } from "./parts";
import type { Subtitles } from "./types";

export function SubtitlesTab({ subtitles }: { subtitles: Subtitles }): React.JSX.Element {
    return (
        <div className="grid grid-cols-1 gap-4 @5xl:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]">
            <Panel className="@container flex flex-col gap-5 p-5">
                <Heading title={subtitles.heading}>{subtitles.intro}</Heading>
                <figure className="flex flex-col gap-2">
                    <figcaption className="text-label font-semibold text-muted">
                        {subtitles.sample_title}
                    </figcaption>
                    <pre className="overflow-x-auto rounded-control border border-line bg-canvas p-4 font-mono text-support">
                        {subtitles.sample.join("\n")}
                    </pre>
                </figure>
                <div className="flex flex-col gap-2.5">
                    <h3 className="text-body font-semibold">{subtitles.formats_heading}</h3>
                    <ul className="grid grid-cols-1 gap-3 @xl:grid-cols-2">
                        {subtitles.formats.map((format) => (
                            <li
                                key={format.ext}
                                className={cx(
                                    "flex flex-col gap-2 rounded-panel bg-canvas p-4",
                                    format.recommended ? "border-2 border-accent" : "border border-line"
                                )}
                            >
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <h4
                                        className={cx(
                                            "text-section font-bold",
                                            format.recommended && "text-accent"
                                        )}
                                    >
                                        .{format.ext}
                                    </h4>
                                    {format.recommended && <Tag tone="ok">{subtitles.recommended}</Tag>}
                                </div>
                                <p className="text-label font-semibold text-muted">{format.name}</p>
                                <p className="text-support">{format.what}</p>
                                <p className="mt-auto flex gap-2.5 text-support text-muted">
                                    <Check aria-hidden="true" className="mt-0.5 size-5 shrink-0 text-accent" />
                                    {format.when}
                                </p>
                            </li>
                        ))}
                    </ul>
                </div>
            </Panel>
            <Panel className="flex flex-col gap-4 p-5">
                <Heading title={subtitles.ways_heading} />
                <ul className="flex flex-col gap-3">
                    {subtitles.ways.map((way, index) => (
                        // The first way, a separate file, is the one DoClip saves.
                        <NoteCard
                            key={way.title}
                            note={way}
                            tag={index === 0 ? subtitles.doclip_saves : undefined}
                        />
                    ))}
                </ul>
                <Heading title={subtitles.origins_heading} />
                <ul className="flex flex-col gap-3">
                    {subtitles.origins.map((origin) => (
                        <NoteCard key={origin.title} note={origin} />
                    ))}
                </ul>
            </Panel>
        </div>
    );
}
