import { useEffect } from "react";
import { csrfHeaders } from "./api";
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
const GITHUB_ISSUES_NEW_URL = "https://github.com/AlexGalhardo/doclip/issues/new";
const ISSUE_LABEL = "auto-report";
/** GitHub returns 414 URI Too Long above roughly 8 KB. */
const MAX_ISSUE_URL_CHARS = 7_000;
/** Network hiccups, browser policies and code injected by extensions, not bugs. */
const EXPECTED =
    /failed to fetch|networkerror|load failed|aborterror|resizeobserver|notallowederror|play\(\) request|script error|(?:chrome|moz|safari-web)-extension:/i;

function areaFromPathname(pathname: string): string {
    const clean = pathname.trim().toLowerCase();
    if (clean.startsWith("/baixar") || clean.startsWith("/download")) return "download";
    if (clean.startsWith("/editar") || clean.startsWith("/edit")) return "edit";
    if (clean.startsWith("/dividir") || clean.startsWith("/split")) return "split";
    if (clean.startsWith("/converter") || clean.startsWith("/convert")) return "convert";
    if (clean.startsWith("/transcrever") || clean.startsWith("/transcribe")) return "transcribe";
    if (clean.startsWith("/historico") || clean.startsWith("/history")) return "history";
    if (clean.startsWith("/configuracoes") || clean.startsWith("/settings")) return "settings";
    if (clean.startsWith("/assistentes") || clean.startsWith("/mcp")) return "mcp";
    if (clean.startsWith("/aprender") || clean.startsWith("/learn")) return "learn";
    if (clean.startsWith("/reportar") || clean.startsWith("/report")) return "report_bug";
    if (clean === "" || clean === "/") return "library";
    return "web";
}

/** Strips tokens, URLs, local paths and code-fence breaks before putting text in a GitHub URL. */
export function sanitizeToastMessage(raw: string): string {
    return raw
        .replace(/```/g, "'''")
        .replace(/\b(?:github_pat_|gh[pousr]_)[A-Za-z0-9_]+\b/g, "<token>")
        .replace(/https?:\/\/[^\s"'<>]+/gi, "<url>")
        .replace(/\b(?:token|password|secret|key|sig|signature|sid|auth)=[^\s&"']+/gi, "$1=<redacted>")
        .replace(/\b(?:authorization|cookie|x-api-key)\s*:\s*[^\r\n]+/gi, "<redacted-header>")
        .replace(/(?:[A-Za-z]:\\|\/(?:Users|home|var|tmp|private|Volumes|mnt|storage|data)\/)[^\s"'<>]+/g, "<path>")
        .trim();
}

/** Builds a pre-filled, sanitized GitHub Issue URL for any error or warning toast. */
export function buildToastIssueUrl(
    kind: "error" | "warning",
    message: string,
    pathname = "/",
    occurredAt = new Date().toISOString().slice(0, 16).replace("T", " ") + " UTC"
): string {
    const area = areaFromPathname(pathname);
    const clean = sanitizeToastMessage(message) || "unknown error";
    const firstLine =
        clean
            .split(/\r?\n/)
            .map((line) => line.trim())
            .find(Boolean) ?? "unknown error";
    const summary = firstLine.slice(0, 90);
    const title = `[auto][web][${area}] ${summary}`;
    const safePage = sanitizeToastMessage(pathname || "/") || "/";

    const buildWith = (maxChars: number): string => {
        const excerpt = clean.slice(0, maxChars);
        const body = [
            "## Error",
            "",
            "```text",
            excerpt,
            "```",
            "",
            "## Environment",
            "",
            "| Field | Value |",
            "| :--- | :--- |",
            "| Target | `web` |",
            `| Severity | \`${kind}\` |`,
            `| Area | \`${area}\` |`,
            `| Page | \`${safePage.replace(/\|/g, "\\|")}\` |`,
            `| First seen | ${occurredAt} |`,
            "",
            "## Where to look",
            "",
            "- `shared/`",
            "- `web/src/http/handlers/api.rs`, `web/resources/js/`",
            "",
            "## Task for the agent fixing this",
            "",
            "1. Reproduce using the area and message above.",
            "2. Fix the root cause in `shared/` when the logic is shared, keeping desktop, web and Android in parity.",
            "3. Add a regression test and reference this issue in the commit.",
            "",
            "_Prepared from a DoClip toast notification; paths, URLs and credentials are redacted._",
            "",
        ].join("\n");
        const params = new URLSearchParams({
            labels: ISSUE_LABEL,
            title,
            body,
        });
        return `${GITHUB_ISSUES_NEW_URL}?${params.toString()}`;
    };

    for (const limit of [2_000, 600, 0]) {
        const candidate = buildWith(limit);
        if (candidate.length <= MAX_ISSUE_URL_CHARS || limit === 0) {
            return candidate;
        }
    }
    return buildWith(0);
}

/** Headers for the JSON calls to the session routes. */
export function sessionHeaders(): Record<string, string> {
    return { "Content-Type": "application/json", ...csrfHeaders() };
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
