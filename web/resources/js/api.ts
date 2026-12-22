import { router } from "@inertiajs/react";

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
