import { expect, test } from "bun:test";

import { categoryDeletion, deleteSummary, playlistDeletion } from "../resources/js/deletion";
import type { VaultFolder } from "../resources/js/types";

const vault = (id: number, name: string, clips = 0) =>
    ({ id, name, asset_count: clips }) as VaultFolder;
const vaults = [vault(1, "games", 3), vault(2, "games/gta", 1), vault(3, "memes", 2)];

test("a playlist with playlists inside says so instead of what would be deleted", () => {
    const pending = playlistDeletion(vaults[0], vaults, null, true);
    expect(pending.subfolders).toEqual(["games/gta"]);
    expect(deleteSummary("en", pending)).toEqual([
        "This playlist still has playlists inside: games/gta. Delete them first.",
    ]);
});

test("the summary follows the choice about the clips and the folder", () => {
    const move = deleteSummary("en", playlistDeletion(vaults[2], vaults, vaults[0], false));
    expect(move).toHaveLength(2);
    expect(move[0]).toContain("2 clip(s)");
    expect(move[0]).toContain("games");
    const drop = deleteSummary("en", playlistDeletion(vaults[2], vaults, null, true));
    expect(drop[0]).not.toBe(move[0]);
    expect(drop[1]).not.toBe(move[1]);
});

test("deleting a category never deletes a file", () => {
    const pending = categoryDeletion({ id: 4, name: "FUN" }, 5, null);
    expect(pending.removeDiskFiles).toBe(false);
    expect(deleteSummary("en", pending).at(-1)).toBe("No file is deleted from disk.");
});
