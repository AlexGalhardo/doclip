import React from "react";
import { usePage } from "@inertiajs/react";
import { ExternalLink, Scale } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { Panel } from "../components/ui/Panel";
import { StatusBar } from "../components/ui/StatusBar";
import { normalizeLang, t } from "../i18n";
import { SharedProps } from "../types";

interface LicenseEntry {
    name: string;
    spdx: string;
    category: string;
    purpose: string;
    url: string;
}

interface LicensesProps {
    copyleft_notice: string;
    licenses: LicenseEntry[];
}

export default function Licenses({ copyleft_notice, licenses }: LicensesProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    return (
        <AppLayout
            active="licenses"
            title={t(lang, "nav.licenses")}
            subtitle={t(lang, "sub.licenses")}
        >
            <div className="flex flex-col gap-5">
                <StatusBar tone="info">
                    <span className="inline-flex items-center gap-2">
                        <Scale className="size-4 shrink-0" />
                        {copyleft_notice}
                    </span>
                </StatusBar>

                <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                    {licenses.map((entry) => (
                        <Panel key={entry.name} className="flex flex-col justify-between gap-3 p-5">
                            <div className="flex items-start justify-between gap-3">
                                <h2 className="text-section font-semibold text-fg">{entry.name}</h2>
                                <span className="shrink-0 rounded bg-accent-soft px-2 py-0.5 font-mono text-label font-semibold text-accent">
                                    {entry.spdx}
                                </span>
                            </div>
                            <p className="text-support text-muted">{entry.purpose}</p>
                            <a
                                href={entry.url}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="inline-flex items-center gap-1.5 text-support font-semibold text-accent hover:underline"
                            >
                                <ExternalLink className="size-4" />
                                {entry.url}
                            </a>
                        </Panel>
                    ))}
                </div>
            </div>
        </AppLayout>
    );
}
