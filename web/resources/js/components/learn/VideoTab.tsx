import React from "react";
import { AlertTriangle, Check, MonitorSmartphone, Scissors } from "lucide-react";
import { Panel } from "../ui/Panel";
import { Tag } from "../ui/StatusBar";
import { cx } from "../ui/cx";
import { Callout, Heading, SizeChart, Tip } from "./parts";
import type { Video, VideoFormatInfo } from "./types";

function FormatCard({ format, video }: { format: VideoFormatInfo; video: Video }): React.JSX.Element {
    return (
        <li
            className={cx(
                "flex flex-col gap-4 rounded-panel bg-surface p-5",
                format.recommended ? "border-2 border-accent" : "border border-line"
            )}
        >
            <div className="flex flex-wrap items-center justify-between gap-2">
                <h2 className={cx("text-title font-bold", format.recommended && "text-accent")}>
                    .{format.ext}
                </h2>
                {format.recommended && <Tag tone="ok">{video.recommended}</Tag>}
            </div>
            <div className="flex flex-col gap-2">
                <h3 className="text-body font-semibold">{format.headline}</h3>
                <p className="text-support text-muted">{format.body}</p>
            </div>
            <div className="flex flex-col gap-2">
                <p className="text-label font-semibold text-muted">{video.use_for}</p>
                <ul className="flex flex-col gap-1.5">
                    {format.uses.map((use) => (
                        <li key={use} className="flex gap-2.5 text-support">
                            <Check aria-hidden="true" className="mt-0.5 size-5 shrink-0 text-accent" />
                            {use}
                        </li>
                    ))}
                </ul>
            </div>
            <p className="mt-auto flex gap-2.5 border-t border-line pt-4 text-support text-muted">
                <AlertTriangle aria-hidden="true" className="mt-0.5 size-5 shrink-0 text-warn" />
                {format.caution}
            </p>
            <p className="flex items-center gap-3 rounded-control border border-line bg-canvas px-4 py-3 text-support font-semibold">
                <MonitorSmartphone aria-hidden="true" className="size-[1.375rem] shrink-0 text-muted" />
                {format.opens}
            </p>
        </li>
    );
}

export function VideoTab({ video }: { video: Video }): React.JSX.Element {
    return (
        <div className="flex flex-col gap-4">
            <ul className="grid grid-cols-1 gap-4 @xl:grid-cols-2 @6xl:grid-cols-4">
                {video.formats.map((format) => (
                    <FormatCard key={format.ext} format={format} video={video} />
                ))}
            </ul>
            <div className="grid grid-cols-1 gap-4 @5xl:grid-cols-[minmax(0,1.45fr)_minmax(0,1fr)]">
                <Panel className="flex flex-col gap-5 p-5">
                    <Heading title={video.chart_title}>{video.chart_note}</Heading>
                    <SizeChart bars={video.sizes} />
                </Panel>
                <div className="flex flex-col gap-4">
                    <Callout tone="info" icon={Scissors} title={video.cut_title}>
                        {video.cut_body}
                    </Callout>
                    <Tip>{video.rename_tip}</Tip>
                </div>
            </div>
        </div>
    );
}
