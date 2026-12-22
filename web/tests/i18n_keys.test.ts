import { expect, test } from "bun:test";
import { Glob } from "bun";

import { t } from "../resources/js/i18n";

/** A missing entry renders the raw key on screen, so every literal key must resolve. */
test("every literal key passed to t() has a translation", async () => {
    const root = `${import.meta.dir}/../resources/js`;
    const missing: string[] = [];
    for await (const file of new Glob("**/*.{ts,tsx}").scan(root)) {
        const source = await Bun.file(`${root}/${file}`).text();
        for (const [, key] of source.matchAll(/\bt\(\s*lang\s*,\s*"([^"]+)"\s*\)/g)) {
            if (t("en", key) === key) missing.push(`${file}: ${key}`);
        }
    }
    expect(missing).toEqual([]);
});
