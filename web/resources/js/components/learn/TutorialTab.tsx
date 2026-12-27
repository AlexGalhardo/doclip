import React from "react";
import { AlertTriangle } from "lucide-react";
import { Panel } from "../ui/Panel";
import { Callout, ContentIcon, DownloadLink, Heading, NoteCard } from "./parts";
import type { Tutorial } from "./types";

export function TutorialTab({ tutorial }: { tutorial: Tutorial }): React.JSX.Element {
    return (
        <div className="grid grid-cols-1 gap-4 @5xl:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]">
            <Panel className="flex flex-col gap-5 p-5">
                <Heading title={tutorial.heading} />
                <ol className="flex flex-col gap-3">
                    {tutorial.steps.map((step, index) => (
                        <li
                            key={step.title}
                            className="flex gap-4 rounded-panel border border-line bg-canvas p-4"
                        >
                            {/* The list already numbers its items for screen readers. */}
                            <span
                                aria-hidden="true"
                                className="flex size-9 shrink-0 items-center justify-center rounded-full bg-accent text-body font-bold text-on-accent"
                            >
                                {index + 1}
                            </span>
                            <div className="min-w-0 flex-1">
                                <h3 className="flex items-center gap-2 text-body font-semibold">
                                    <ContentIcon name={step.icon} className="size-5 text-accent" />
                                    {step.title}
                                </h3>
                                <p className="text-support text-muted">{step.body}</p>
                            </div>
                        </li>
                    ))}
                </ol>
                <DownloadLink label={tutorial.button} />
            </Panel>
            <Panel className="flex flex-col gap-4 p-5">
                <Heading title={tutorial.watch_heading} />
                <ul className="flex flex-col gap-3">
                    {tutorial.watch.map((note) => (
                        <NoteCard key={note.title} note={note} />
                    ))}
                </ul>
                <Callout tone="warn" icon={AlertTriangle} title={tutorial.limit_title}>
                    {tutorial.limit_body}
                </Callout>
            </Panel>
        </div>
    );
}
