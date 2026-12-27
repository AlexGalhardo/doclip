import { expect, test } from "bun:test";

import { designScale, displayProfileFor, sidebarWidth } from "../resources/js/display";

test("each monitor gets the scale of the approved layout", () => {
    const monitors: [number, number, number][] = [
        [1280, 720, 0.8],
        [1366, 768, 0.82],
        [1440, 900, 0.85],
        [1536, 864, 0.85],
        [1600, 900, 0.87],
        [1920, 1080, 0.92],
        [2560, 1080, 1],
        [2560, 1440, 1.08],
        [3440, 1440, 1.12],
        [3840, 2160, 1.6],
    ];
    for (const [width, height, scale] of monitors) expect(designScale(width, height)).toBe(scale);
});

test("the sidebar is the one of the approved layout", () => {
    expect(displayProfileFor(2560, 950, 2560, 1080).sidebarPx).toBe(236);
    expect(Math.round(displayProfileFor(1366, 650, 1366, 768).sidebarPx)).toBe(174);
});

test("sidebar width grows with the interface zoom", () => {
    const profile = displayProfileFor(2560, 950, 2560, 1080);
    expect(sidebarWidth(profile, false, 120)).toBeCloseTo(profile.sidebarPx * 1.2);
    expect(sidebarWidth(profile, false, 80)).toBeCloseTo(profile.sidebarPx * 0.8);
    expect(sidebarWidth(profile, true, 120)).toBeCloseTo(profile.sidebarMinPx * 1.2);
});
