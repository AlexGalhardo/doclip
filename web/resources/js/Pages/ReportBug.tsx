import React, { useState } from "react";
import { router, usePage } from "@inertiajs/react";
import { ExternalLink } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { ErrorReportsCard } from "../components/ErrorReportsCard";
import { buttonClass } from "../components/ui/Button";
import { Panel } from "../components/ui/Panel";
import { apiJson, jsonBody, showError } from "../api";
import { normalizeLang, t } from "../i18n";
import { AppPrefs, SharedProps } from "../types";

interface ReportBugProps {
    prefs: AppPrefs;
    github_issues_url: string;
}

export default function ReportBug({ prefs: initialPrefs, github_issues_url }: ReportBugProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const [prefs, setPrefs] = useState<AppPrefs>(initialPrefs);
    const lang = normalizeLang(prefs.lang ?? shared.prefs?.lang);

    const toggleEnabled = async (enabled: boolean) => {
        const before = prefs;
        setPrefs({ ...prefs, error_reports: enabled });
        try {
            await apiJson("/api/v1/prefs", jsonBody("PUT", { error_reports: enabled }));
            router.reload({ only: ["prefs"] });
        } catch (err) {
            setPrefs(before);
            showError(lang, err);
        }
    };

    return (
        <AppLayout
            active="report_bug"
            title={t(lang, "nav.report_bug")}
            subtitle={t(lang, "sub.report_bug")}
            headerActions={
                <a
                    href={github_issues_url}
                    target="_blank"
                    rel="noopener noreferrer"
                    className={buttonClass("primary", "md")}
                >
                    <ExternalLink className="size-4" />
                    {t(lang, "bug.open_github")}
                </a>
            }
        >
            <div className="flex flex-col gap-5">
                <Panel className="flex flex-wrap items-center justify-between gap-3 p-5">
                    <div>
                        <h2 className="text-section font-semibold text-fg">GitHub Issues</h2>
                        <p className="mt-1 text-support text-muted">
                            Copy your sanitized error logs below and attach them to a GitHub issue.
                        </p>
                    </div>
                    <a
                        href={github_issues_url}
                        target="_blank"
                        rel="noopener noreferrer"
                        className={buttonClass("secondary", "md")}
                    >
                        <ExternalLink className="size-4" />
                        {github_issues_url}
                    </a>
                </Panel>

                <ErrorReportsCard
                    lang={lang}
                    enabled={prefs.error_reports !== false}
                    onToggle={(enabled) => void toggleEnabled(enabled)}
                />
            </div>
        </AppLayout>
    );
}
