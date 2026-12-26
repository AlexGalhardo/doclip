/** What deleting a playlist or a category will do, decided before it is confirmed. */
import { Lang, t } from "./i18n";
import type { VaultFolder } from "./types";

/** What the confirmation shows is what gets deleted: nothing is read again from a form. */
export interface PendingDelete {
    kind: "playlist" | "category";
    id: number;
    name: string;
    clipCount: number;
    /** Where the clips go first. */
    target: { id: number; name: string } | null;
    removeDiskFiles: boolean;
    /** The server refuses to delete a playlist that still has any. */
    subfolders: string[];
}

export function playlistDeletion(
    vault: VaultFolder,
    vaults: readonly VaultFolder[],
    target: VaultFolder | null,
    removeDiskFiles: boolean
): PendingDelete {
    const prefix = `${vault.name}/`;
    return {
        kind: "playlist",
        id: vault.id,
        name: vault.name,
        clipCount: vault.asset_count,
        target,
        removeDiskFiles,
        subfolders: vaults.filter((v) => v.name.startsWith(prefix)).map((v) => v.name),
    };
}

export function categoryDeletion(
    category: { id: number; name: string },
    clipCount: number,
    target: { id: number; name: string } | null
): PendingDelete {
    return {
        kind: "category",
        id: category.id,
        name: category.name,
        clipCount,
        target,
        removeDiskFiles: false,
        subfolders: [],
    };
}

export function deleteSummary(lang: Lang, pending: PendingDelete): string[] {
    const { kind, target, removeDiskFiles, subfolders } = pending;
    const lines: string[] = [];
    if (subfolders.length > 0) {
        lines.push(t(lang, "lib.del_has_subfolders"));
    } else if (kind === "category") {
        lines.push(
            target ? t(lang, "lib.del_category_move") : t(lang, "lib.del_category_uncategorize"),
            t(lang, "lib.del_no_files")
        );
    } else {
        lines.push(target ? t(lang, "lib.del_playlist_move") : t(lang, "lib.del_playlist_clips"));
        lines.push(removeDiskFiles ? t(lang, "lib.del_disk_yes") : t(lang, "lib.del_disk_no"));
    }
    return lines.map((line) =>
        line
            .replace("{n}", String(pending.clipCount))
            .replace("{target}", () => target?.name ?? "")
            .replace("{names}", () => subfolders.join(", "))
    );
}
