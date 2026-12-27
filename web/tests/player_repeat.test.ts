import { afterEach, beforeEach, expect, test } from "bun:test";

import { applyRepeat, toggleRepeat } from "../resources/js/playerRepeat";

const realFetch = globalThis.fetch;
const sent: string[] = [];
let pending: Array<() => unknown> = [];

/** The part of a media element that repeating touches. */
function media(trimmed = false): HTMLMediaElement {
    return { loop: false, dataset: trimmed ? { trimLoop: "" } : {} } as unknown as HTMLMediaElement;
}

beforeEach(() => {
    sent.length = 0;
    pending = [];
    globalThis.document = { cookie: "" } as Document;
    globalThis.window = {
        setTimeout: (run: () => unknown) => pending.push(run),
        clearTimeout: (id?: number) => {
            if (id) pending[id - 1] = () => {};
        },
    } as unknown as Window & typeof globalThis;
    globalThis.fetch = (async (_path: unknown, init?: RequestInit) => {
        sent.push(String(init?.body));
        return new Response("{}");
    }) as unknown as typeof fetch;
});

afterEach(() => {
    Reflect.deleteProperty(globalThis, "document");
    Reflect.deleteProperty(globalThis, "window");
    globalThis.fetch = realFetch;
});

test("repeat loops the media, except where a trim range already loops", () => {
    const plain = media();
    const trimmed = media(true);
    applyRepeat(plain, true);
    applyRepeat(trimmed, true);
    expect(plain.loop).toBe(true);
    expect(trimmed.loop).toBe(false);
    applyRepeat(plain, false);
    expect(plain.loop).toBe(false);
});

test("the toggle reaches new media and saves only the last choice", async () => {
    toggleRepeat();
    toggleRepeat();
    toggleRepeat();
    const element = media();
    applyRepeat(element);
    expect(element.loop).toBe(true);
    for (const run of pending) await run();
    expect(sent).toEqual(['{"repeat":true}']);
});
