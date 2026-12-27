import { expect, test } from "bun:test";

import { LEARN_ICONS } from "../resources/js/components/learn/icons";
import { tabAfterKey } from "../resources/js/components/learn/tabKeys";

/** An icon missing from the map leaves a hole on the screen, so every name must be known. */
test("every icon shared/learn.rs names is drawn", async () => {
    const source = await Bun.file(`${import.meta.dir}/../../shared/learn.rs`).text();
    const names = [...source.matchAll(/\b(?:note|wish)\(\s*"([a-z0-9-]+)"/g)].map((match) => match[1]);
    expect(names.length).toBeGreaterThan(0);
    expect(names.filter((name) => !(name in LEARN_ICONS))).toEqual([]);
});

test("arrows go round the tabs, Home and End jump, other keys are left alone", () => {
    expect(tabAfterKey("ArrowRight", 0, 6)).toBe(1);
    expect(tabAfterKey("ArrowRight", 5, 6)).toBe(0);
    expect(tabAfterKey("ArrowLeft", 0, 6)).toBe(5);
    expect(tabAfterKey("Home", 3, 6)).toBe(0);
    expect(tabAfterKey("End", 0, 6)).toBe(5);
    expect(tabAfterKey("Tab", 0, 6)).toBeNull();
});
