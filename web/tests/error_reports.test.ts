import { describe, expect, test } from "bun:test";
import { buildToastIssueUrl, describeBrowserError } from "../resources/js/errorReports";

const ORIGIN = "http://192.168.0.5:8080";

describe("describeBrowserError", () => {
    test("drops the server address but keeps the script location", () => {
        const error = new TypeError("boom");
        error.stack = `TypeError: boom\n    at run (${ORIGIN}/assets/app.js:12:5)`;
        const message = describeBrowserError(error, ORIGIN, "/historico");
        expect(message).toBe("TypeError: boom\n    at run (/assets/app.js:12:5)\nPage: /historico");
    });

    test("keeps the message when the stack does not repeat it", () => {
        const error = new Error("boom");
        error.stack = "run@/assets/app.js:12:5";
        expect(describeBrowserError(error, ORIGIN, "/")).toStartWith("Error: boom\nrun@");
    });

    test("ignores network noise and values that are not errors", () => {
        expect(describeBrowserError(new TypeError("Failed to fetch"), ORIGIN, "/")).toBeNull();
        expect(describeBrowserError("ResizeObserver loop limit exceeded", ORIGIN, "/")).toBeNull();
        expect(describeBrowserError({ status: 500 }, ORIGIN, "/")).toBeNull();
        expect(describeBrowserError("", ORIGIN, "/")).toBeNull();
    });
});

describe("buildToastIssueUrl", () => {
    test("builds a sanitized GitHub issue URL for error and warning toasts", () => {
        const url = buildToastIssueUrl(
            "error",
            "ERROR: Postprocessing: ffmpeg not found at /Users/alice/bin/ffmpeg with https://example.com/v?token=secret123 and github_pat_11ABCDEF_secret",
            "/baixar",
            "2027-01-01 20:00 UTC"
        );
        const parsed = new URL(url);
        expect(parsed.origin + parsed.pathname).toBe(
            "https://github.com/AlexGalhardo/doclip/issues/new"
        );
        expect(parsed.searchParams.get("labels")).toBe("auto-report");
        expect(parsed.searchParams.get("title")).toStartWith("[auto][web][download] ERROR: Postprocessing: ffmpeg not found");
        const body = parsed.searchParams.get("body") ?? "";
        expect(body).toContain("| Severity | `error` |");
        expect(body).toContain("| Area | `download` |");
        expect(body).not.toContain("/Users/alice");
        expect(body).not.toContain("secret123");
        expect(body).not.toContain("github_pat_11ABCDEF_secret");
        expect(body).not.toContain("https://example.com");
    });

    test("caps long warning messages under GitHub URL length limits", () => {
        const url = buildToastIssueUrl("warning", "W".repeat(12_000), "/editar", "2027-01-01 20:00 UTC");
        expect(url.length).toBeLessThanOrEqual(7_000);
        const parsed = new URL(url);
        expect(parsed.searchParams.get("body")).toContain("| Severity | `warning` |");
        expect(parsed.searchParams.get("body")).toContain("| Area | `edit` |");
    });
});
