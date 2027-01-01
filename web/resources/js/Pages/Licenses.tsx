import React from "react";
import { usePage } from "@inertiajs/react";
import { Globe, TriangleAlert } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { Panel } from "../components/ui/Panel";
import { normalizeLang, t } from "../i18n";
import { SharedProps } from "../types";

interface LicenseEntry {
    name: string;
    spdx: string;
    category: string;
    purpose: string;
    url: string;
    copyleft?: boolean;
}

interface LicensesProps {
    copyleft_notice: string;
    licenses: LicenseEntry[];
}

export default function Licenses({ licenses }: LicensesProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const project =
        licenses.find((entry) => entry.category === "application") ?? licenses[0];
    const components = licenses.filter((entry) => entry !== project);
    const copyleft = components.filter(
        (entry) => entry.copyleft || /gpl/i.test(entry.spdx)
    );
    const copyleftList = copyleft
        .map((entry) => `${entry.name} (${entry.spdx})`)
        .join(", ");

    return (
        <AppLayout
            active="licenses"
            title={t(lang, "nav.licenses")}
            subtitle={t(lang, "sub.licenses")}
        >
            <div className="flex max-w-[880px] flex-col gap-4">
                {project && (
                    <Panel className="flex flex-col gap-3 p-5">
                        <div className="flex flex-wrap items-center justify-between gap-3">
                            <div className="flex items-center gap-2.5">
                                <h2 className="text-section font-bold text-fg">
                                    {project.name}
                                </h2>
                                <span className="shrink-0 rounded-md bg-accent-soft px-2 py-0.5 font-mono text-label font-semibold text-accent">
                                    {project.spdx}
                                </span>
                            </div>
                            <a
                                href={project.url}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="inline-flex shrink-0 items-center gap-2 rounded-lg border border-line bg-raised px-3.5 py-2 text-support font-semibold text-fg transition hover:bg-card"
                            >
                                <Globe className="size-4" />
                                {t(lang, "licenses.open_source")}
                            </a>
                        </div>
                        <p className="text-support leading-relaxed text-muted">
                            {t(lang, "licenses.app_note")}
                        </p>
                        {copyleft.length > 0 && (
                            <div className="flex items-start gap-2.5 rounded-lg border border-warn bg-warn-soft px-3 py-2.5 text-support text-fg">
                                <TriangleAlert className="mt-0.5 size-4 shrink-0 text-warn" />
                                <p className="leading-relaxed">
                                    {t(lang, "licenses.copyleft_notice").replace(
                                        "{list}",
                                        () => copyleftList
                                    )}
                                </p>
                            </div>
                        )}
                    </Panel>
                )}

                <Panel className="overflow-hidden p-0">
                    <div className="flex items-center justify-between border-b border-line px-4.5 py-3">
                        <h2 className="text-body font-semibold text-fg">
                            {t(lang, "licenses.components_heading")}
                        </h2>
                        <span className="font-mono text-label text-dim">
                            {t(lang, "licenses.components_count").replace(
                                "{n}",
                                () => String(components.length)
                            )}
                        </span>
                    </div>
                    <div className="divide-y divide-line">
                        {components.map((entry) => {
                            const isCopyleft =
                                entry.copyleft || /gpl/i.test(entry.spdx);
                            return (
                                <div
                                    key={entry.name}
                                    className="flex flex-wrap items-center justify-between gap-3.5 px-4.5 py-3"
                                >
                                    <div className="flex min-w-0 flex-1 flex-col gap-1">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <span className="text-body font-semibold text-fg">
                                                {entry.name}
                                            </span>
                                            <span
                                                className={
                                                    isCopyleft
                                                        ? "shrink-0 rounded-md border border-warn bg-warn-soft px-2 py-0.5 font-mono text-label font-semibold text-warn"
                                                        : "shrink-0 rounded-md border border-line bg-raised px-2 py-0.5 font-mono text-label font-semibold text-muted"
                                                }
                                            >
                                                {entry.spdx}
                                            </span>
                                        </div>
                                        <p className="text-support leading-snug text-muted">
                                            {entry.purpose}
                                        </p>
                                    </div>
                                    <a
                                        href={entry.url}
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        className="shrink-0 rounded-lg border border-line bg-raised px-3 py-1.5 text-support font-semibold text-fg transition hover:bg-card"
                                    >
                                        {t(lang, "licenses.website")}
                                    </a>
                                </div>
                            );
                        })}
                    </div>
                </Panel>
            </div>
        </AppLayout>
    );
}
