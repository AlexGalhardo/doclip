import { useSyncExternalStore } from "react";
import { savePlayerPref } from "./playerVolume";

// One choice for every player, kept here for the same reason as the volume.
let state: boolean | null = null;
const listeners = new Set<() => void>();

function subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => {
        listeners.delete(listener);
    };
}

/**
 * The saved preference only seeds the store. Pass `undefined` while signed out: the login page only
 * has the default, which would otherwise win over the saved choice.
 */
export function usePlayerRepeat(saved?: boolean): boolean {
    return useSyncExternalStore(subscribe, () => {
        if (state === null && saved !== undefined) state = saved;
        return state ?? false;
    });
}

export function toggleRepeat(): void {
    state = !state;
    listeners.forEach((listener) => listener());
    savePlayerPref({ repeat: state });
}

/**
 * The native loop, which starts the media again without firing `ended`, so a playlist does not move
 * on. An element whose preview already loops a trim range is left out: the native loop would jump to
 * the start of the file instead of the start of the range.
 */
export function applyRepeat(element: HTMLMediaElement, repeat: boolean = state ?? false): void {
    element.loop = repeat && element.dataset.trimLoop === undefined;
}
