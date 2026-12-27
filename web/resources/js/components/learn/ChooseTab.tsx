import React from "react";
import { ArrowRight } from "lucide-react";
import { Panel } from "../ui/Panel";
import { ContentIcon, DownloadLink, Heading, QualityTag } from "./parts";
import type { Choose } from "./types";

export function ChooseTab({ choose }: { choose: Choose }): React.JSX.Element {
    return (
        <div className="grid grid-cols-1 gap-4 @6xl:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
            <Panel className="@container flex flex-col gap-4 p-5">
                <Heading title={choose.heading} />
                <ul className="flex flex-col gap-2.5">
                    {choose.wishes.map((wish) => (
                        <li
                            key={wish.text}
                            className="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-2 rounded-panel border border-line bg-canvas px-4 py-3 @2xl:grid-cols-[auto_minmax(0,3fr)_auto_minmax(0,2fr)]"
                        >
                            <ContentIcon name={wish.icon} className="size-6 text-accent" />
                            <span className="text-body font-semibold">{wish.text}</span>
                            {/* One line under the wish when narrow, two columns of the row when wide. */}
                            <span className="col-start-2 flex flex-wrap items-center gap-3 @2xl:contents">
                                <span className="flex items-center gap-3">
                                    <ArrowRight aria-hidden="true" className="size-5 shrink-0 text-dim" />
                                    <span className="w-24 rounded-full border border-accent bg-accent-soft py-1.5 text-center text-body font-bold text-accent">
                                        {wish.format}
                                    </span>
                                </span>
                                <span className="min-w-0 flex-[1_1_6rem] text-support text-muted">
                                    {wish.reason}
                                </span>
                            </span>
                        </li>
                    ))}
                </ul>
                <DownloadLink label={choose.button} />
            </Panel>
            <Panel className="flex flex-col gap-3 p-5">
                <Heading id="learn-comparison" title={choose.table_title} />
                <div
                    className="flex-1 overflow-x-auto"
                    role="region"
                    aria-labelledby="learn-comparison"
                    tabIndex={0}
                >
                    <table
                        className="h-full w-full border-collapse text-left"
                        aria-labelledby="learn-comparison"
                    >
                        <thead>
                            <tr className="text-label text-dim">
                                {choose.columns.map((column) => (
                                    <th key={column} scope="col" className="py-2 pr-2 font-semibold last:pr-0 @md:pr-4">
                                        {column}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {choose.rows.map((row) => (
                                <tr key={row.ext} className="border-t border-line">
                                    <th scope="row" className="py-2.5 pr-2 text-body font-bold @md:pr-4">
                                        .{row.ext}
                                    </th>
                                    <td className="py-2.5 pr-2 text-support @md:pr-4">{row.opens}</td>
                                    <td className="py-2.5 pr-2 text-support text-muted @md:pr-4">{row.size}</td>
                                    <td className="py-2.5">
                                        <QualityTag lossless={row.lossless}>{row.quality}</QualityTag>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            </Panel>
        </div>
    );
}
