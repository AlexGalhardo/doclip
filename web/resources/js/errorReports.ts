import { useEffect } from "react";
import { Lang, t } from "./i18n";
import { pushToast } from "./types";

/** Mirrors `RecentError` in shared/telemetry.rs. */
export interface RecentError {
    fingerprint: string;
    area: string;
    summary: string;
    at: string;
    count: number;
    status: "created" | "commented" | "manual" | "failed";
    url: string;
}

const MAX_REPORTS_PER_PAGE_LOAD = 5;
const PROMPT_POLL_MS = 10_000;
/** Network hiccups, browser policies and code injected by extensions, not bugs. */
const EXPECTED =
    /failed to fetch|networkerror|load failed|aborterror|resizeobserver|notallowederror|play\(\) request|script error|(?:chrome|moz|safari-web)-extension:/i;

/**
 * Headers for the session routes. Over plain HTTP on the LAN the browser sends no
 * `Sec-Fetch-Site`, so the CSRF check needs the token from the cookie.
 */
export function sessionHeaders(): Record<string, string> {
    const token = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1];
    return {
        "Content-Type": "application/json",
        ...(token ? { "X-XSRF-TOKEN": decodeURIComponent(token) } : {}),
    };
}

/** Text of an uncaught error without the server address, or `null` when it is not worth filing. */
export function describeBrowserError(
    reason: unknown,
    origin: string,
    pathname: string
): string | null {
    let text: string;
    if (reason instanceof Error) {
        const head = `${reason.name}: ${reason.message}`;
        const stack = reason.stack ?? "";
        text = stack.startsWith(head) ? stack : `${head}\n${stack}`;
    } else if (typeof reason === "string") {
        text = reason;
    } else {
        return null;
    }
    if (!text.trim() || EXPECTED.test(text)) return null;
    return `${text.split(origin).join("").trimEnd()}\nPage: ${pathname}`;
}

export function captureBrowserErrors(): void {
    const sent = new Set<string>();
    const send = (reason: unknown): void => {
        const message = describeBrowserError(
            reason,
            window.location.origin,
            window.location.pathname
        );
        if (!message || sent.has(message) || sent.size >= MAX_REPORTS_PER_PAGE_LOAD) return;
        sent.add(message);
        fetch("/telemetry/browser-error", {
            method: "POST",
            headers: sessionHeaders(),
            body: JSON.stringify({ message }),
        }).catch(() => {
            // A report that cannot be delivered must not become another error.
        });
    };
    window.addEventListener("error", (event) => send(event.error ?? event.message));
    window.addEventListener("unhandledrejection", (event) => send(event.reason));
}

/** Offers, as a toast with a "Report" link, the failures the server could not file by itself. */
export function useReportPrompt(signedIn: boolean, lang: Lang): void {
    useEffect(() => {
        if (!signedIn) return;
        const check = async (): Promise<void> => {
            try {
                const resp = await fetch("/telemetry/prompt", {
                    method: "POST",
                    headers: sessionHeaders(),
                });
                if (!resp.ok) return;
                const { report } = (await resp.json()) as { report: RecentError | null };
                if (!report) return;
                pushToast(
                    "warning",
                    `${t(lang, "report.prompt")} (${report.area}: ${report.summary})`,
                    { label: t(lang, "report.action"), href: report.url }
                );
            } catch {
                // Offline: the next tick asks again.
            }
        };
        const timer = window.setInterval(() => void check(), PROMPT_POLL_MS);
        return () => window.clearInterval(timer);
    }, [signedIn, lang]);
}
