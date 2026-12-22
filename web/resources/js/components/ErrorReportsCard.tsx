import React, { useCallback, useEffect, useState } from "react";
import { Bug } from "lucide-react";
import { RecentError, sessionHeaders } from "../errorReports";
import { Lang, t } from "../i18n";
import { pushToast } from "../types";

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
const BUTTON =
    "rounded-xl border border-slate-700 bg-slate-950 px-4 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-800 disabled:opacity-50";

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
        <section className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="flex flex-1 items-start gap-2">
                    <Bug className="h-5 w-5 shrink-0 text-indigo-400" />
                    <div>
                        <h2 className="text-base font-bold text-white">{t(lang, "report.title")}</h2>
                        <p className="text-xs text-slate-400">{t(lang, "report.desc")}</p>
                    </div>
                </div>
                <button
                    type="button"
                    aria-pressed={enabled}
                    onClick={() => onToggle(!enabled)}
                    className={
                        enabled
                            ? "rounded-xl bg-indigo-600 px-5 py-2 text-xs font-bold text-white hover:bg-indigo-500"
                            : BUTTON
                    }
                >
                    {t(lang, enabled ? "report.on" : "report.off")}
                </button>
            </div>

            <form
                className="space-y-1"
                onSubmit={(event) => {
                    event.preventDefault();
                    void save();
                }}
            >
                <label htmlFor="report-token" className="text-xs font-semibold text-slate-300">
                    {t(lang, "report.token_label")}
                </label>
                <div className="flex flex-wrap items-center gap-2">
                    <input
                        id="report-token"
                        type="password"
                        autoComplete="off"
                        value={token}
                        onChange={(event) => setToken(event.target.value)}
                        placeholder={
                            status.has_token
                                ? `•••••••••••• ${t(lang, "report.token_saved")}`
                                : t(lang, "report.token_placeholder")
                        }
                        className="min-w-0 flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white outline-none focus:border-indigo-500"
                    />
                    <button type="submit" className={BUTTON}>
                        {t(lang, "report.token_save")}
                    </button>
                    <button
                        type="button"
                        className={BUTTON}
                        disabled={testing}
                        onClick={() => void test()}
                    >
                        {t(lang, "report.token_test")}
                    </button>
                    {status.has_token && (
                        <button type="button" className={BUTTON} onClick={() => void remove()}>
                            {t(lang, "report.token_remove")}
                        </button>
                    )}
                </div>
            </form>

            <p className="text-xs text-slate-400">{t(lang, "report.hint")}</p>

            <div className="space-y-2 rounded-xl border border-slate-800 bg-slate-950/70 p-4">
                <h3 className="text-xs font-semibold text-slate-300">{t(lang, "report.recent")}</h3>
                {status.recent.length === 0 && (
                    <p className="text-xs text-slate-400">{t(lang, "report.none")}</p>
                )}
                <ul className="space-y-2">
                    {status.recent.slice(0, SHOWN_ERRORS).map((error) => (
                        <li
                            key={error.fingerprint}
                            className="flex items-center justify-between gap-3 text-xs text-slate-200"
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
                                    className={`${BUTTON} shrink-0`}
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
        </section>
    );
}
