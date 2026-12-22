import { describe, expect, test } from "bun:test";
import { PlayerTrack, adjacentTrack, pathOf, playlistOf } from "../resources/js/playerQueue";

function track(id: number, vaultId: number, kind: PlayerTrack["kind"]): PlayerTrack {
    return {
        src: `/media/${id}`,
        assetId: id,
        vaultId,
        kind,
        title: `track ${id}`,
        folder: "musicas",
        posterUrl: null,
        durationSecs: 60,
        originUrl: "/biblioteca",
    };
}

describe("mini player playlist", () => {
    const queue = [track(1, 1, "audio"), track(2, 1, "video"), track(3, 1, "audio"), track(4, 2, "audio")];

    test("keeps only the current folder and kind", () => {
        expect(playlistOf(queue, queue[0]).map((item) => item.assetId)).toEqual([1, 3]);
    });

    test("wraps around in both directions", () => {
        const playlist = playlistOf(queue, queue[0]);
        expect(adjacentTrack(playlist, queue[0], -1)?.assetId).toBe(3);
        expect(adjacentTrack(playlist, queue[2], 1)?.assetId).toBe(1);
    });

    test("has no neighbour for media outside the list", () => {
        expect(adjacentTrack(queue, track(9, 1, "audio"), 1)).toBeNull();
    });

    test("ignores the query string of the origin screen", () => {
        expect(pathOf("/vault?vault_id=1&asset_id=2")).toBe("/vault");
    });
});
