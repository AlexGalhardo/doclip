import { useCallback, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
import { PlayerTrack, adjacentTrack, playlistOf, trackFromAsset } from "./playerQueue";
import { applyRepeat } from "./playerRepeat";
import { applyCurrentVolume } from "./playerVolume";
import type { MediaAsset } from "./types";
import { apiFetch } from "./api";

/**
 * The single playback session. Its media element lives outside React so that Inertia page visits
 * can move it between screens without reloading the source.
 */
export interface PlayerSession {
    track: PlayerTrack | null;
    element: HTMLVideoElement | null;
    queue: readonly PlayerTrack[];
    autoAdvance: boolean;
    /** The current screen already shows this media's full preview. */
    shownByPage: boolean;
}

const EMPTY: PlayerSession = {
    track: null,
    element: null,
    queue: [],
    autoAdvance: false,
    shownByPage: false,
};

let session: PlayerSession = EMPTY;
let unbind: (() => void) | null = null;
let preferredSpeed = 1;
let parking: HTMLDivElement | null = null;
const pageViews: HTMLMediaElement[] = [];
const listeners = new Set<() => void>();

function isShown(element: HTMLMediaElement | null): boolean {
    return element !== null && pageViews.includes(element);
}

function publish(next: Omit<PlayerSession, "shownByPage">): void {
    session = { ...next, shownByPage: isShown(next.element) };
    listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => {
        listeners.delete(listener);
    };
}

export function usePlayerSession(): PlayerSession {
    return useSyncExternalStore(subscribe, () => session);
}

/** Watching or listening counts as using the app, even without touching it. */
export function isSessionPlaying(): boolean {
    return session.element !== null && !session.element.paused;
}

export function miniKind(current: PlayerSession): PlayerTrack["kind"] | null {
    return current.shownByPage ? null : current.track?.kind ?? null;
}

export function registerPageView(element: HTMLMediaElement): () => void {
    pageViews.push(element);
    if (isShown(session.element) !== session.shownByPage) publish(session);
    return () => {
        pageViews.splice(pageViews.indexOf(element), 1);
        if (isShown(session.element) !== session.shownByPage) publish(session);
    };
}

/** A media element removed from the document is paused, so the session one is kept in a hidden host. */
export function park(element: HTMLMediaElement): void {
    if (element !== session.element) {
        element.remove();
        return;
    }
    if (!parking) {
        parking = document.createElement("div");
        parking.hidden = true;
        document.body.appendChild(parking);
    }
    parking.appendChild(element);
}

function createMediaElement(src: string): HTMLVideoElement {
    const element = document.createElement("video");
    element.preload = "metadata";
    element.playsInline = true;
    element.defaultPlaybackRate = preferredSpeed;
    element.src = src;
    applyCurrentVolume(element);
    applyRepeat(element);
    return element;
}

function dispose(element: HTMLMediaElement): void {
    element.pause();
    element.removeAttribute("src");
    element.load();
    element.remove();
}

export function closeSession(): void {
    unbind?.();
    unbind = null;
    const { element } = session;
    if (!element) return;
    publish(EMPTY);
    dispose(element);
}

export function closeIfSource(src: string | null): void {
    if (src !== null && session.track?.src === src) closeSession();
}

function bind(element: HTMLVideoElement): void {
    const controller = new AbortController();
    const { signal } = controller;
    element.addEventListener(
        "ended",
        () => {
            const { track, queue, autoAdvance } = session;
            const next = autoAdvance && track ? adjacentTrack(queue, track, 1) : null;
            if (next) playTrack(next, queue, true);
        },
        { signal }
    );
    element.addEventListener("error", closeSession, { signal });
    unbind = () => controller.abort();
}

/** Makes the element of a page preview the session once the user plays it. */
function adoptElement(
    element: HTMLVideoElement,
    track: PlayerTrack,
    queue: readonly PlayerTrack[],
    autoAdvance: boolean
): void {
    const previous = session.element;
    if (previous !== element) {
        unbind?.();
        if (previous) dispose(previous);
        bind(element);
    }
    publish({ track, element, queue, autoAdvance });
}

/** Replaces whatever is playing with `track`. */
export function playTrack(
    track: PlayerTrack,
    queue: readonly PlayerTrack[],
    autoAdvance: boolean
): void {
    let element = session.element;
    const isNew = element === null;
    if (element === null) {
        element = createMediaElement(track.src);
        bind(element);
    } else if (session.track?.src !== track.src) {
        element.src = track.src;
    }
    publish({ track, element, queue, autoAdvance });
    if (isNew && !element.isConnected) park(element);
    void element.play().catch(() => {});
}

export function stepSession(delta: 1 | -1): void {
    const { track, queue, autoAdvance } = session;
    if (!track) return;
    const next = adjacentTrack(playlistOf(queue, track), track, delta);
    if (next) playTrack(next, queue, autoAdvance);
}

export function togglePlay(element: HTMLMediaElement): void {
    if (element.paused) void element.play().catch(() => {});
    else element.pause();
}

export function setSpeed(element: HTMLMediaElement, rate: number): void {
    preferredSpeed = rate;
    element.defaultPlaybackRate = rate;
    element.playbackRate = rate;
}

/** Stops the session when its asset left the library and picks up renames and moves. */
export async function revalidateSession(): Promise<void> {
    const assetId = session.track?.assetId;
    if (assetId == null) return;
    let assets: MediaAsset[] | undefined;
    try {
        const res = await apiFetch("/api/v1/state");
        if (!res.ok) return;
        assets = ((await res.json()) as { assets?: MediaAsset[] }).assets;
    } catch {
        return;
    }
    const { track, element, queue, autoAdvance } = session;
    if (!assets || !track || track.assetId !== assetId) return;
    const byId = new Map(assets.map((asset) => [asset.id, asset]));
    const asset = byId.get(assetId);
    if (!asset) {
        closeSession();
        return;
    }
    publish({
        track: trackFromAsset(asset, track.originUrl),
        element,
        queue: queue.filter((item) => item.assetId === null || byId.has(item.assetId)),
        autoAdvance,
    });
}

/**
 * The playing asset when `path` is the screen it was started from (`null` accepts any screen), so
 * that screen can show it again.
 */
export function sessionAssetOn(
    assets: readonly MediaAsset[],
    path: string | null
): MediaAsset | null {
    const { track } = session;
    if (!track || (path !== null && track.originUrl !== path)) return null;
    return assets.find((asset) => asset.id === track.assetId) ?? null;
}

/**
 * The element a page preview must show for `track`: the session one while it is playing that media,
 * otherwise an idle element of its own that replaces the session when the user plays it.
 */
export function usePreviewMedia(
    track: PlayerTrack | null,
    queue: readonly PlayerTrack[],
    autoAdvance = false
): HTMLVideoElement | null {
    const current = usePlayerSession();
    const src = track?.src ?? null;
    const isSession = src !== null && current.track?.src === src;
    const [preview, setPreview] = useState<{ src: string; element: HTMLVideoElement } | null>(null);
    const latest = useRef({ track, queue, autoAdvance });
    latest.current = { track, queue, autoAdvance };

    useLayoutEffect(() => {
        if (src === null || isSession) return;
        const element = createMediaElement(src);
        const adopt = () => {
            const next = latest.current;
            if (next.track) adoptElement(element, next.track, next.queue, next.autoAdvance);
        };
        element.addEventListener("play", adopt);
        setPreview({ src, element });
        return () => {
            element.removeEventListener("play", adopt);
            if (element !== session.element) dispose(element);
            setPreview(null);
        };
    }, [src, isSession]);

    if (isSession) return current.element;
    return preview !== null && preview.src === src ? preview.element : null;
}

export interface ElementState {
    playing: boolean;
    currentTime: number;
    duration: number;
    speed: number;
}

const ELEMENT_EVENTS = [
    "play",
    "pause",
    "ended",
    "timeupdate",
    "seeking",
    "loadedmetadata",
    "durationchange",
    "emptied",
    "ratechange",
] as const;

export function useElementState(element: HTMLMediaElement | null): ElementState {
    const watch = useCallback(
        (notify: () => void) => {
            ELEMENT_EVENTS.forEach((name) => element?.addEventListener(name, notify));
            return () => {
                ELEMENT_EVENTS.forEach((name) => element?.removeEventListener(name, notify));
            };
        },
        [element]
    );
    const playing = useSyncExternalStore(watch, () => element !== null && !element.paused);
    const currentTime = useSyncExternalStore(watch, () => element?.currentTime ?? 0);
    const duration = useSyncExternalStore(watch, () =>
        element && Number.isFinite(element.duration) ? element.duration : 0
    );
    const speed = useSyncExternalStore(watch, () => element?.playbackRate ?? 1);
    return { playing, currentTime, duration, speed };
}
