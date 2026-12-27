import React from "react";
import { AlertTriangle } from "lucide-react";
import { Panel } from "../ui/Panel";
import { Callout, Heading, QualityTag, SizeChart, Tip } from "./parts";
import type { Audio } from "./types";

export function AudioTab({ audio, label }: { audio: Audio; label: string }): React.JSX.Element {
    return (
        <div className="grid grid-cols-1 gap-4 @6xl:grid-cols-[minmax(0,1.65fr)_minmax(0,1fr)]">
            {/* Narrow windows scroll the table sideways, so the keyboard has to reach it. */}
            <Panel className="overflow-x-auto px-5 py-2" role="region" aria-label={label} tabIndex={0}>
                <table className="h-full w-full min-w-[34rem] border-collapse text-left">
                    <caption className="sr-only">{label}</caption>
                    <thead>
                        <tr className="text-label text-dim">
                            {audio.columns.map((column) => (
                                <th key={column} scope="col" className="py-3 pr-4 font-semibold last:pr-0">
                                    {column}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {audio.formats.map((format) => (
                            <tr key={format.ext} className="border-t border-line">
                                <th scope="row" className="py-3 pr-4">
                                    <span className="inline-block min-w-20 rounded-control border border-line bg-canvas px-3 py-2 text-center text-body font-bold">
                                        .{format.ext}
                                    </span>
                                </th>
                                <td className="py-3 pr-4 text-body">{format.what}</td>
                                <td className="py-3 pr-4 text-support text-muted">{format.when}</td>
                                <td className="py-3">
                                    <QualityTag lossless={format.lossless}>
                                        {format.lossless ? audio.lossless : audio.lossy}
                                    </QualityTag>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </Panel>
            <div className="flex flex-col gap-4">
                <Panel className="flex flex-col gap-5 p-5">
                    <Heading title={audio.chart_title}>{audio.chart_note}</Heading>
                    <SizeChart bars={audio.sizes} />
                </Panel>
                <Callout tone="warn" icon={AlertTriangle} title={audio.warning_title}>
                    {audio.warning_body}
                </Callout>
                <Tip>{audio.tip}</Tip>
            </div>
        </div>
    );
}
