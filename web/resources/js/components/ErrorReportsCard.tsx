import React, { useCallback, useEffect, useState } from "react";
import { RecentError, sessionHeaders } from "../errorReports";
import { Lang, t } from "../i18n";
import { pushToast } from "../types";
import { Section, SwitchRow, SwitchText } from "./settings/SettingRow";
import { Button, buttonClass } from "./ui/Button";
import { Field } from "./ui/Field";
import { Switch } from "./ui/Toggle";

interface ErrorReportsCardProps {
    lang: Lang;
    enabled: boolean;
    onToggle: (enabled: boolean) => void;
}

interface ReportStatus {
    has_token: boolean;
    recent: RecentError[];
}

const SHOWN_ERRORS = 5;
const REFRESH_MS = 10_000;

export function ErrorReportsCard({
    lang,
    enabled,
    onToggle,
}: ErrorReportsCardProps): React.JSX.Element {
    const [token, setToken] = useState("");
    const [status, setStatus] = useState<ReportStatus>({ has_token: false, recent: [] });
    const [testing, setTesting] = useState(false);

    const load = useCallback(async (): Promise<void> => {
        try {
            const resp = await fetch("/telemetry");
            if (resp.ok) setStatus((await resp.json()) as ReportStatus);
        } catch {
            // Keep the last known state while offline.
        }
    }, []);

    useEffect(() => {
        void load();
        const timer = window.setInterval(() => void load(), REFRESH_MS);
        return () => window.clearInterval(timer);
    }, [load]);

    const sendToken = async (
        method: "PUT" | "POST" | "DELETE",
        path: string,
        success: string
    ): Promise<boolean> => {
        try {
            const resp = await fetch(path, {
                method,
                headers: sessionHeaders(),
                body: method === "DELETE" ? undefined : JSON.stringify({ token }),
            });
            if (resp.ok) {
                pushToast("success", t(lang, success));
                return true;
            }
            const data = (await resp.json()) as { error?: string };
            pushToast("error", t(lang, data.error ?? "report.token_storage"));
        } catch {
            pushToast("error", t(lang, "report.token_rejected"));
        }
        return false;
    };

    const save = async (): Promise<void> => {
        if (await sendToken("PUT", "/telemetry/token", "report.token_saved")) {
            setToken("");
            await load();
        }
    };

    const remove = async (): Promise<void> => {
        if (await sendToken("DELETE", "/telemetry/token", "report.token_removed")) await load();
    };

    const test = async (): Promise<void> => {
        setTesting(true);
        await sendToken("POST", "/telemetry/token/test", "report.token_ok");
        setTesting(false);
    };

    return (
        <Section id="reports" title={t(lang, "report.title")}>
            <SwitchRow>
                <Switch
                    label={<SwitchText title={t(lang, "report.send")} hint={t(lang, "report.desc")} />}
                    checked={enabled}
                    onChange={() => onToggle(!enabled)}
                />
            </SwitchRow>

            <form
                className="flex flex-col gap-3 border-t border-line py-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    void save();
                }}
            >
                <Field
                    type="password"
                    label={t(lang, "report.token_label")}
                    autoComplete="off"
                    value={token}
                    onChange={(event) => setToken(event.target.value)}
                    placeholder={
                        status.has_token
                            ? `•••••••••••• ${t(lang, "report.token_saved")}`
                            : t(lang, "report.token_placeholder")
                    }
                    hint={t(lang, "report.hint")}
                />
                <div className="flex flex-wrap gap-2">
                    <Button type="submit">{t(lang, "report.token_save")}</Button>
                    <Button disabled={testing} onClick={() => void test()}>
                        {t(lang, "report.token_test")}
                    </Button>
                    {status.has_token && (
                        <Button variant="quiet" onClick={() => void remove()}>
                            {t(lang, "report.token_remove")}
                        </Button>
                    )}
                </div>
            </form>

            <div className="border-t border-line py-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <h3 className="text-body font-semibold">{t(lang, "report.recent")}</h3>
                    <Button
                        size="sm"
                        onClick={() => {
                            if (status.recent.length === 0) {
                                pushToast("warning", t(lang, "bug.no_logs"));
                                return;
                            }
                            const text = status.recent
                                .map(
                                    (e) =>
                                        `[${e.at}] ${e.area} (${e.status}, ${e.count}x, fp:${e.fingerprint}): ${e.summary}${e.url ? `\n${e.url}` : ""}`
                                )
                                .join("\n\n");
                            void navigator.clipboard.writeText(text).then(() => {
                                pushToast("success", t(lang, "bug.logs_copied"));
                            });
                        }}
                    >
                        {t(lang, "bug.copy_all_logs")}
                    </Button>
                </div>
                {status.recent.length === 0 && (
                    <p className="text-support text-muted">{t(lang, "report.none")}</p>
                )}
                <ul className="mt-2 flex flex-col gap-2">
                    {status.recent.slice(0, SHOWN_ERRORS).map((error) => (
                        <li
                            key={error.fingerprint}
                            className="flex items-center justify-between gap-3 text-support"
                        >
                            <span className="min-w-0 break-words">
                                {error.area} · {error.summary} · {error.count}× ·{" "}
                                {t(lang, `report.status_${error.status}`)} · {error.at}
                            </span>
                            {error.url && (
                                <a
                                    href={error.url}
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    className={buttonClass("secondary", "sm")}
                                >
                                    {t(
                                        lang,
                                        error.status === "manual" || error.status === "failed"
                                            ? "report.action"
                                            : "report.view"
                                    )}
                                </a>
                            )}
                        </li>
                    ))}
                </ul>
            </div>
        </Section>
    );
}
