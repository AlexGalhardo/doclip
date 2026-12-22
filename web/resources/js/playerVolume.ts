import { useSyncExternalStore } from "react";
import { pushToast } from "./types";
import { apiFetch } from "./api";

export const DEFAULT_VOLUME_PCT = 85;
const SAVE_DELAY_MS = 400;

export interface PlayerVolume {
    pct: number;
    muted: boolean;
}

// App-level on purpose: Inertia remounts pages and the chosen volume must outlive them.
let state: PlayerVolume | null = null;
let saveTimer: number | undefined;
const listeners = new Set<() => void>();

function clampPct(pct: number): number {
    return Math.max(0, Math.min(100, Math.round(pct)));
}

function publish(next: PlayerVolume): void {
    state = next;
    listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => {
        listeners.delete(listener);
    };
}

function scheduleSave(pct: number): void {
    window.clearTimeout(saveTimer);
    saveTimer = window.setTimeout(async () => {
        try {
            const resp = await apiFetch("/api/v1/prefs", {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ volume_pct: pct }),
                keepalive: true,
            });
            if (!resp.ok) pushToast("error", "Failed to save preferences.");
        } catch {
            pushToast("error", "Network error saving preferences.");
        }
    }, SAVE_DELAY_MS);
}

export function setVolumePct(pct: number): void {
    const next = clampPct(pct);
    publish({ pct: next, muted: false });
    scheduleSave(next);
}

export function toggleMute(): void {
    if (!state) return;
    // Unmuting a slider dragged to zero would otherwise stay silent.
    if (state.pct === 0) setVolumePct(DEFAULT_VOLUME_PCT);
    else publish({ ...state, muted: !state.muted });
}

/** The saved preference only seeds the store; afterwards the store is the source of truth. */
export function usePlayerVolume(savedPct: number | undefined): PlayerVolume {
    return useSyncExternalStore(subscribe, () => {
        state ??= { pct: clampPct(savedPct ?? DEFAULT_VOLUME_PCT), muted: false };
        return state;
    });
}

export function applyVolume(el: HTMLMediaElement, volume: PlayerVolume): void {
    el.volume = volume.pct / 100;
    el.muted = volume.muted;
}

/** Keeps a freshly created element from starting at full volume before React applies it. */
export function applyCurrentVolume(el: HTMLMediaElement): void {
    if (state) applyVolume(el, state);
}
