import { useEffect, useState } from "react";

/**
 * Adaptive desktop display tier, mirrored 1:1 from `shared/domain.rs` (`DisplayTier::from_width`).
 * Derived automatically (in the background) from the live browser viewport so the UI stays
 * harmonious on all of the 10 most used PC monitor resolutions worldwide.
 */
export type DisplayTier = "compact" | "standard" | "fullhd" | "qhd" | "uw4k";

export interface DisplayProfile {
    width: number;
    height: number;
    tier: DisplayTier;
    /** Root font size in px (before the user's Settings zoom is applied). */
    baseFontPx: number;
    /** Expanded sidebar width in px (~20% slimmer than the old 256px `w-64`). */
    sidebarPx: number;
    /** Collapsed sidebar width in px. */
    sidebarMinPx: number;
    /** Main content horizontal padding in px. */
    pagePadPx: number;
    /** Max content width in px. */
    contentMaxPx: number;
}

export function tierFromWidth(width: number): DisplayTier {
    if (width <= 1366) return "compact";
    if (width <= 1680) return "standard";
    if (width <= 2200) return "fullhd";
    if (width <= 3000) return "qhd";
    return "uw4k";
}

export function displayProfileFor(width: number, height: number): DisplayProfile {
    const w = Math.max(width, 320);
    const h = Math.max(height, 480);
    const tier = tierFromWidth(w);
    switch (tier) {
        case "compact":
            return {
                width: w,
                height: h,
                tier,
                baseFontPx: w <= 1290 || h <= 730 ? 14.5 : 15,
                sidebarPx: 192,
                sidebarMinPx: 64,
                pagePadPx: 16,
                contentMaxPx: 1360,
            };
        case "standard":
            return {
                width: w,
                height: h,
                tier,
                baseFontPx: 15.5,
                sidebarPx: 204,
                sidebarMinPx: 68,
                pagePadPx: 20,
                contentMaxPx: 1520,
            };
        case "fullhd":
            return {
                width: w,
                height: h,
                tier,
                baseFontPx: 16,
                sidebarPx: 208,
                sidebarMinPx: 72,
                pagePadPx: 24,
                contentMaxPx: 1720,
            };
        case "qhd":
            return {
                width: w,
                height: h,
                tier,
                baseFontPx: 17.5,
                sidebarPx: 224,
                sidebarMinPx: 76,
                pagePadPx: 28,
                contentMaxPx: 2100,
            };
        default:
            return {
                width: w,
                height: h,
                tier,
                baseFontPx: 19,
                sidebarPx: 240,
                sidebarMinPx: 82,
                pagePadPx: 32,
                contentMaxPx: 2600,
            };
    }
}

function currentProfile(): DisplayProfile {
    if (typeof window === "undefined") return displayProfileFor(1366, 768);
    return displayProfileFor(window.innerWidth, window.innerHeight);
}

/** Watches the viewport in the background and returns the adaptive display profile. */
export function useDisplayProfile(): DisplayProfile {
    const [profile, setProfile] = useState<DisplayProfile>(currentProfile);

    useEffect(() => {
        let frame = 0;
        const update = () => {
            window.cancelAnimationFrame(frame);
            frame = window.requestAnimationFrame(() => {
                const next = currentProfile();
                setProfile((prev) =>
                    prev.width === next.width && prev.height === next.height ? prev : next
                );
            });
        };
        window.addEventListener("resize", update, { passive: true });
        update();
        return () => {
            window.cancelAnimationFrame(frame);
            window.removeEventListener("resize", update);
        };
    }, []);

    return profile;
}
