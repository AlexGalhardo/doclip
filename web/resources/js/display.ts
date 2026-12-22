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
    /** 21:9 or wider monitor with room for the three-column download layout. */
    ultrawide: boolean;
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

export const ULTRAWIDE_MIN_ASPECT = 2.3;
export const ULTRAWIDE_MIN_WIDTH = 1600;
/** Ultrawide desks sit farther from the eye, so 100% zoom there equals 120% elsewhere. */
const ULTRAWIDE_TYPE_SCALE = 1.2;
/** Expanded sidebar on ultrawide monitors, at 100% zoom. */
const ULTRAWIDE_SIDEBAR_PX = 290;

export function isUltrawide(width: number, height: number): boolean {
    return height > 0 && width / height >= ULTRAWIDE_MIN_ASPECT;
}

/**
 * The ultrawide decision follows the monitor, not the browser viewport, whose height shrinks with
 * toolbars and would turn a 16:9 screen into a "21:9" one.
 */
export function displayProfileFor(
    width: number,
    height: number,
    screenWidth: number = width,
    screenHeight: number = height
): DisplayProfile {
    const profile = tieredProfile(width, height);
    if (!isUltrawide(screenWidth, screenHeight) || profile.width < ULTRAWIDE_MIN_WIDTH) {
        return profile;
    }
    return {
        ...profile,
        ultrawide: true,
        baseFontPx: profile.baseFontPx * ULTRAWIDE_TYPE_SCALE,
        sidebarPx: ULTRAWIDE_SIDEBAR_PX,
        sidebarMinPx: profile.sidebarMinPx * ULTRAWIDE_TYPE_SCALE,
        contentMaxPx: profile.contentMaxPx * ULTRAWIDE_TYPE_SCALE,
    };
}

/** Sidebar width follows the UI zoom, as its labels and icons do. */
export function sidebarWidth(
    profile: DisplayProfile,
    collapsed: boolean,
    zoomPct: number
): number {
    return ((collapsed ? profile.sidebarMinPx : profile.sidebarPx) * zoomPct) / 100;
}

function tieredProfile(width: number, height: number): DisplayProfile {
    const w = Math.max(width, 320);
    const h = Math.max(height, 480);
    const tier = tierFromWidth(w);
    switch (tier) {
        case "compact":
            return {
                width: w,
                height: h,
                tier,
                ultrawide: false,
                baseFontPx: w <= 1290 || h <= 730 ? 14 : 14.5,
                sidebarPx: 180,
                sidebarMinPx: 60,
                pagePadPx: 14,
                contentMaxPx: 1360,
            };
        case "standard":
            return {
                width: w,
                height: h,
                tier,
                ultrawide: false,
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
                ultrawide: false,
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
                ultrawide: false,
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
                ultrawide: false,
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
    return displayProfileFor(
        window.innerWidth,
        window.innerHeight,
        window.screen.width,
        window.screen.height
    );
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
                    prev.width === next.width &&
                    prev.height === next.height &&
                    prev.ultrawide === next.ultrawide
                        ? prev
                        : next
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
