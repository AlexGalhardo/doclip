import { useEffect, useState } from "react";

/**
 * Adaptive display profile. The tiers mirror `shared/domain.rs` (`DisplayTier::from_width`); the
 * sizes follow the approved layout, so the app looks the same on every monitor.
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
    /** Expanded sidebar width in px. */
    sidebarPx: number;
    /** Collapsed sidebar width in px. */
    sidebarMinPx: number;
    /** Main content padding in px. */
    pagePadPx: number;
    /** Max content width in px of the screens that do not fill the window. */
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

export function isUltrawide(width: number, height: number): boolean {
    return height > 0 && width / height >= ULTRAWIDE_MIN_ASPECT;
}

/**
 * How large a pixel of the approved layout is on each monitor (`MONITORS` in
 * `design/v2/build_screens.py`). The monitor height tells 2560x1440 from 2560x1080, as the window
 * height shrinks with the browser's toolbars.
 */
export function designScale(width: number, screenHeight: number): number {
    if (width >= 3600) return 1.6;
    if (width >= 3000) return 1.12;
    if (width >= 2400) return screenHeight > 1200 ? 1.08 : 1;
    if (width >= 1800) return 0.92;
    if (width >= 1580) return 0.87;
    if (width >= 1400) return 0.85;
    if (width >= 1340) return 0.82;
    return 0.8;
}

/** The sidebar is narrow when the window holds less than this in layout pixels. */
const NARROW_LAYOUT_PX = 1700;

const CONTENT_MAX_PX: Record<DisplayTier, number> = {
    compact: 1360,
    standard: 1520,
    fullhd: 1720,
    qhd: 2100,
    uw4k: 2600,
};

export function displayProfileFor(
    width: number,
    height: number,
    screenWidth: number = width,
    screenHeight: number = height
): DisplayProfile {
    const w = Math.max(width, 320);
    const h = Math.max(height, 480);
    const tier = tierFromWidth(w);
    const scale = designScale(w, screenHeight);
    const narrow = w / scale < NARROW_LAYOUT_PX;
    const ultrawide = isUltrawide(screenWidth, screenHeight) && w >= ULTRAWIDE_MIN_WIDTH;
    return {
        width: w,
        height: h,
        tier,
        ultrawide,
        baseFontPx: 16 * scale,
        sidebarPx: (narrow ? 212 : 236) * scale,
        sidebarMinPx: 72 * scale,
        pagePadPx: (narrow ? 16 : 20) * scale,
        contentMaxPx: ultrawide ? CONTENT_MAX_PX[tier] * 1.2 : CONTENT_MAX_PX[tier],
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
                    prev.ultrawide === next.ultrawide &&
                    prev.baseFontPx === next.baseFontPx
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
