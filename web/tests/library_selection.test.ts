import { describe, expect, test } from "bun:test";
import { findById, keepSelectedId } from "../resources/js/types";

const list = (...ids: number[]) => ids.map((id) => ({ id }));

describe("selection after a reload", () => {
    test("keeps the selected item while it exists", () => {
        expect(keepSelectedId(list(1, 2, 3), 2)).toBe(2);
        expect(keepSelectedId(list(3, 2, 1), 2)).toBe(2);
    });

    test("falls back to the first item once the selected one is gone", () => {
        expect(keepSelectedId(list(1, 3), 2)).toBe(1);
        expect(keepSelectedId(list(1, 3), null)).toBe(1);
    });

    test("selects nothing in an empty list", () => {
        expect(keepSelectedId([], 2)).toBe(0);
    });
});

describe("item shown in the detail panel", () => {
    test("follows the current data", () => {
        const before = [{ id: 1, title: "old" }];
        const after = [{ id: 1, title: "new" }];
        expect(findById(before, 1)?.title).toBe("old");
        expect(findById(after, 1)?.title).toBe("new");
    });

    test("is empty when the item left the library", () => {
        expect(findById(list(1), 2)).toBeNull();
        expect(findById(list(1), null)).toBeNull();
    });
});
