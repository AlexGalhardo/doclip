import React, { useState } from "react";
import { Head, router, usePage } from "@inertiajs/react";
import { ExternalLink, RefreshCw } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { Button } from "../components/ui/Button";
import { Panel } from "../components/ui/Panel";
import { normalizeLang, t } from "../i18n";
import { SharedProps } from "../types";

interface ChangelogSection {
    heading: string;
    items: string[];
}

interface ChangelogRelease {
    version: string;
    date: string;
    html_url?: string;
    sections: ChangelogSection[];
}

interface ChangelogPageProps {
    releases: ChangelogRelease[];
    from_github?: boolean;
}

function sectionBadge(
    heading: string,
    lang: ReturnType<typeof normalizeLang>
): { label: string; dot: string; text: string } {
    const lower = heading.trim().toLowerCase();
    switch (lower) {
        case "added":
            return { label: t(lang, "changelog.added"), dot: "bg-ok", text: "text-ok" };
        case "changed":
            return { label: t(lang, "changelog.changed"), dot: "bg-info", text: "text-info" };
        case "fixed":
            return { label: t(lang, "changelog.fixed"), dot: "bg-accent", text: "text-accent" };
        case "removed":
            return { label: t(lang, "changelog.removed"), dot: "bg-warn", text: "text-warn" };
        case "security":
            return { label: t(lang, "changelog.security"), dot: "bg-danger", text: "text-danger" };
        default:
            return { label: heading, dot: "bg-muted", text: "text-muted" };
    }
}

export default function Changelog({ releases, from_github = false }: ChangelogPageProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);
    const currentVersion = shared.app_version ?? "";
    const [reloading, setReloading] = useState(false);

    const countLabel = t(lang, "changelog.releases_count").replace("{n}", String(releases.length));

    const handleRefresh = () => {
        setReloading(true);
        router.reload({
            only: ["releases", "from_github"],
            onFinish: () => setReloading(false),
        });
    };

    return (
        <AppLayout
            active="changelog"
            title={t(lang, "nav.changelog")}
            subtitle={t(lang, "sub.changelog")}
            headerActions={
                <div className="flex flex-wrap items-center gap-2">
                    <span className="rounded-full bg-raised px-3 py-1 text-label font-semibold text-muted">
                        {countLabel}
                    </span>
                    {from_github && (
                        <span className="rounded-full bg-raised px-3 py-1 text-label text-muted">
                            {t(lang, "changelog.source_github")}
                        </span>
                    )}
                    <Button
                        variant="secondary"
                        size="sm"
                        icon={RefreshCw}
                        disabled={reloading}
                        onClick={handleRefresh}
                    >
                        {t(lang, "changelog.refresh")}
                    </Button>
                </div>
            }
        >
            <Head title={`${t(lang, "nav.changelog")} · DoClip`} />

            <div className="flex flex-col gap-4 pb-8">
                {releases.map((release) => {
                    const isCurrent = release.version === currentVersion;
                    return (
                        <Panel key={release.version} className="flex flex-col gap-4 p-5">
                            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line pb-3">
                                <div className="flex items-center gap-2.5">
                                    <h2 className="text-section font-bold text-fg">v{release.version}</h2>
                                    {isCurrent && (
                                        <span className="rounded-full bg-accent-soft px-2.5 py-0.5 text-label font-semibold text-accent">
                                            {t(lang, "changelog.current")}
                                        </span>
                                    )}
                                </div>
                                <div className="flex items-center gap-3">
                                    {release.date && (
                                        <time className="text-label text-dim">{release.date}</time>
                                    )}
                                    {release.html_url && (
                                        <a
                                            href={release.html_url}
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            title={t(lang, "changelog.open_github")}
                                            aria-label={t(lang, "changelog.open_github")}
                                            className="inline-flex items-center gap-1 rounded-control px-2 py-1 text-label text-muted hover:bg-raised hover:text-fg"
                                        >
                                            <ExternalLink aria-hidden="true" className="size-4" />
                                        </a>
                                    )}
                                </div>
                            </div>

                            <div className="flex flex-col gap-3.5">
                                {release.sections.map((section) => {
                                    const tone = sectionBadge(section.heading, lang);
                                    return (
                                        <section key={section.heading} className="flex flex-col gap-1.5">
                                            <h3 className={`flex items-center gap-2 text-label font-semibold ${tone.text}`}>
                                                <span aria-hidden="true" className={`size-2 rounded-full ${tone.dot}`} />
                                                {tone.label}
                                            </h3>
                                            <ul className="flex flex-col gap-1 pl-4 text-support text-fg">
                                                {section.items.map((item, idx) => (
                                                    <li key={idx} className="list-disc leading-relaxed">
                                                        {item}
                                                    </li>
                                                ))}
                                            </ul>
                                        </section>
                                    );
                                })}
                            </div>
                        </Panel>
                    );
                })}
            </div>
        </AppLayout>
    );
}
