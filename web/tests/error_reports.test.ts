import { describe, expect, test } from "bun:test";
import { describeBrowserError } from "../resources/js/errorReports";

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
