import { router } from "@inertiajs/react";
import { Lang, t } from "./i18n";
import { Category, MediaAsset, pushToast } from "./types";

/**
 * The CSRF header. Over plain HTTP the browser may send no `Sec-Fetch-Site`, so the server then
 * needs the token from the cookie.
 */
export function csrfHeaders(): Record<string, string> {
    const token = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1];
    return token ? { "X-XSRF-TOKEN": decodeURIComponent(token) } : {};
}

/** `fetch` for the server's own routes: sends the CSRF header and leaves for the login page on 401. */
export async function apiFetch(path: string, init: RequestInit = {}): Promise<Response> {
    const headers = new Headers(init.headers);
    for (const [name, value] of Object.entries(csrfHeaders())) headers.set(name, value);
    const response = await fetch(path, { ...init, headers });
    if (response.status === 401) router.visit("/login");
    return response;
}

/** `signed-out` needs no message: `apiFetch` is already on its way to the login page. */
export type ApiErrorKind = "network" | "reply" | "refused" | "signed-out";

export class ApiError extends Error {
    constructor(
        readonly kind: ApiErrorKind,
        message = ""
    ) {
        super(message);
        this.name = "ApiError";
    }
}

/** The reply of one of the server's own routes. Every way of failing is an `ApiError`. */
export async function apiJson<T extends object>(path: string, init?: RequestInit): Promise<T> {
    let response: Response;
    let body: unknown;
    try {
        response = await apiFetch(path, init);
    } catch {
        throw new ApiError("network");
    }
    if (response.status === 401) throw new ApiError("signed-out");
    try {
        body = await response.json();
    } catch {
        throw new ApiError("reply");
    }
    if (typeof body !== "object" || body === null) throw new ApiError("reply");
    if (!response.ok) {
        const reason = "error" in body ? body.error : null;
        if (typeof reason !== "string" || !reason) throw new ApiError("reply");
        throw new ApiError("refused", reason);
    }
    return body as T;
}

export function jsonBody(method: "POST" | "PUT" | "DELETE", payload: object): RequestInit {
    return {
        method,
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
    };
}

/** What to tell the user about a failed action, or `null` when there is nothing to say. */
export function errorText(lang: Lang, error: unknown): string | null {
    if (!(error instanceof ApiError)) return t(lang, "err.unexpected");
    switch (error.kind) {
        case "network":
            return t(lang, "err.network");
        case "reply":
            return t(lang, "err.reply");
        case "refused":
            return error.message;
        case "signed-out":
            return null;
    }
}

/** `errorText` of a failed action. A bug of ours is also sent to the error reports. */
export function failureText(lang: Lang, error: unknown): string | null {
    if (!(error instanceof ApiError)) reportError(error);
    return errorText(lang, error);
}

/** Ends a failed action with one message. */
export function showError(lang: Lang, error: unknown): void {
    const text = failureText(lang, error);
    if (text) pushToast("error", text);
}

export interface AssetReply {
    asset: MediaAsset | null;
}

export interface CategoryReply {
    category: Category;
}

export interface MovedReply {
    moved: number;
}

export interface CoverReply {
    width: number;
    height: number;
    format: string;
}

export interface UpdateReply {
    update_available: boolean;
    current_version: string;
    latest: {
        tag_name: string;
        version?: string;
        html_url?: string;
        download_url?: string;
    } | null;
    /** Why GitHub could not be asked. The status is still 200. */
    error?: string;
}

export interface CompressReply {
    compressed_count: number;
    skipped_already_compressed: number;
    saved_bytes: number;
}
