import { expect, test } from "bun:test";

import { displayProfileFor, sidebarWidth } from "../resources/js/display";

test("ultrawide monitors get a sidebar between 285 and 300 px", () => {
    for (const [width, height] of [
        [1920, 900],
        [2560, 950],
        [3440, 1300],
    ]) {
        const profile = displayProfileFor(width, height, 2560, 1080);
        expect(profile.sidebarPx).toBeGreaterThanOrEqual(285);
        expect(profile.sidebarPx).toBeLessThanOrEqual(300);
    }
});

test("sidebar width grows with the interface zoom", () => {
    const profile = displayProfileFor(2560, 950, 2560, 1080);
    expect(sidebarWidth(profile, false, 120)).toBeCloseTo(profile.sidebarPx * 1.2);
    expect(sidebarWidth(profile, false, 80)).toBeCloseTo(profile.sidebarPx * 0.8);
    expect(sidebarWidth(profile, true, 120)).toBeCloseTo(profile.sidebarMinPx * 1.2);
});
