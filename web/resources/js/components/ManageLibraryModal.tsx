import React, { useLayoutEffect, useMemo, useRef, useState } from "react";
import { router } from "@inertiajs/react";
import { ArrowRightLeft, FolderKanban, ImagePlus, Tag, Trash2, X } from "lucide-react";
import {
    Category,
    MAX_CATEGORIES,
    MediaAsset,
    VaultFolder,
    formatBytes,
    keepSelectedId,
    markCoverChanged,
    pushToast,
    sanitizeCategoryInput,
    sanitizeVaultFolderName,
    validateCoverImageFile,
    vaultCoverUrl,
} from "../types";
import { Lang, t } from "../i18n";
import { apiFetch } from "../api";

export type ManageModalTab = "playlists" | "categories";

interface ManageLibraryModalProps {
    open: boolean;
    initialTab?: ManageModalTab;
    initialVaultId?: number | null;
    initialCategoryId?: number | null;
    vaults: VaultFolder[];
    categories: Category[];
    assets: MediaAsset[];
    lang: Lang;
    canDelete: boolean;
    onClose: () => void;
    onAfterVaultDeleted?: (deletedId: number, fallbackId: number | null) => void;
    onAfterCategoryDeleted?: (deletedId: number, fallbackId: number | null) => void;
}

/** What the confirmation shows is what gets deleted: nothing here is read again from the form. */
export interface PendingDelete {
    kind: "playlist" | "category";
    id: number;
    name: string;
    clipCount: number;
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

function leafName(vault: VaultFolder): string {
    return vault.name.split("/").pop() ?? vault.name;
}

export function ManageLibraryModal({ open, ...props }: ManageLibraryModalProps) {
    // Mounted per opening, so the initial selection is only read then and never after a reload.
    return open ? <ManageLibraryDialog {...props} /> : null;
}

function ManageLibraryDialog({
    initialTab = "playlists",
    initialVaultId = null,
    initialCategoryId = null,
    vaults,
    categories,
    assets,
    lang,
    canDelete,
    onClose,
    onAfterVaultDeleted,
    onAfterCategoryDeleted,
}: Omit<ManageLibraryModalProps, "open">) {
    const [tab, setTab] = useState<ManageModalTab>(initialTab);
    const [busy, setBusy] = useState(false);
    const [pendingDelete, setPendingDelete] = useState<PendingDelete | null>(null);

    // Playlist state
    const [srcVaultId, setSrcVaultId] = useState(() => keepSelectedId(vaults, initialVaultId));
    const [dstVaultPick, setDstVaultId] = useState(0);
    const [vaultNameInput, setVaultNameInput] = useState(() => {
        const vault = vaults.find((v) => v.id === srcVaultId);
        return vault ? leafName(vault) : "";
    });
    const [vaultDescInput, setVaultDescInput] = useState(
        () => vaults.find((v) => v.id === srcVaultId)?.description ?? ""
    );
    const [alsoDeleteDisk, setAlsoDeleteDisk] = useState(false);
    const coverInputRef = useRef<HTMLInputElement | null>(null);

    // Category state
    const [srcCatId, setSrcCatId] = useState(() => keepSelectedId(categories, initialCategoryId));
    const [dstCatPick, setDstCatId] = useState(0);
    const [catNameInput, setCatNameInput] = useState(
        () => categories.find((c) => c.id === srcCatId)?.name ?? ""
    );

    const currentVault = useMemo(
        () => vaults.find((v) => v.id === srcVaultId) ?? null,
        [vaults, srcVaultId]
    );
    const otherVaults = useMemo(
        () => vaults.filter((v) => v.id !== srcVaultId),
        [vaults, srcVaultId]
    );
    const dstVaultId = keepSelectedId(otherVaults, dstVaultPick);
    const currentCat = useMemo(
        () => categories.find((c) => c.id === srcCatId) ?? null,
        [categories, srcCatId]
    );
    const otherCats = useMemo(
        () => categories.filter((c) => c.id !== srcCatId),
        [categories, srcCatId]
    );
    const dstCatId = keepSelectedId(otherCats, dstCatPick);
    const currentCatCount = useMemo(
        () => assets.filter((a) => a.category_id === srcCatId).length,
        [assets, srcCatId]
    );

    const selectVault = (vid: number) => {
        setSrcVaultId(vid);
        const found = vaults.find((v) => v.id === vid);
        setVaultNameInput(found ? leafName(found) : "");
        setVaultDescInput(found?.description ?? "");
        setAlsoDeleteDisk(false);
    };

    const selectCategory = (cid: number) => {
        setSrcCatId(cid);
        const found = categories.find((c) => c.id === cid);
        setCatNameInput(found?.name ?? "");
    };

    // Another selection is only made once a reload shows that the selected item is gone.
    const keptVaultId = keepSelectedId(vaults, srcVaultId);
    if (keptVaultId !== srcVaultId) selectVault(keptVaultId);
    const keptCatId = keepSelectedId(categories, srcCatId);
    if (keptCatId !== srcCatId) selectCategory(keptCatId);

    const handleImportCover = async (e: React.ChangeEvent<HTMLInputElement>) => {
        const file = e.target.files?.[0];
        e.target.value = "";
        if (!file || !currentVault) return;
        const validationError = await validateCoverImageFile(file);
        if (validationError) {
            pushToast("error", validationError);
            return;
        }
        setBusy(true);
        try {
            const form = new FormData();
            form.append("cover", file);
            const res = await apiFetch(`/api/v1/vaults/${currentVault.id}/cover`, {
                method: "POST",
                body: form,
            });
            const data = await res.json();
            if (!res.ok) {
                pushToast("error", data.error || "Failed to upload cover image.");
                return;
            }
            markCoverChanged(currentVault.id);
            pushToast(
                "success",
                `Cover imported (${data.width}×${data.height} .${data.format}) for '${currentVault.name}'.`
            );
            router.reload();
        } finally {
            setBusy(false);
        }
    };

    const handleClearCover = async () => {
        if (!currentVault) return;
        setBusy(true);
        try {
            const res = await apiFetch(`/api/v1/vaults/${currentVault.id}/cover`, {
                method: "DELETE",
            });
            if (!res.ok) {
                pushToast("error", "Failed to remove cover.");
                return;
            }
            pushToast("success", "Playlist cover reverted to default.");
            router.reload();
        } finally {
            setBusy(false);
        }
    };

    const handleRenameVault = async () => {
        if (!currentVault) return;
        const clean = sanitizeVaultFolderName(vaultNameInput);
        if (!clean) {
            pushToast("error", "Folder name must use lowercase ASCII snake_case.");
            return;
        }
        setBusy(true);
        try {
            const res = await apiFetch(`/api/v1/vaults/${currentVault.id}`, {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ name: clean, description: vaultDescInput }),
            });
            const data = await res.json();
            if (!res.ok) {
                pushToast("error", data.error || "Failed to rename playlist.");
                return;
            }
            pushToast("success", "Playlist renamed and disk paths synced.");
            router.reload();
        } finally {
            setBusy(false);
        }
    };

    const handleMoveVaultItems = async () => {
        if (!currentVault || !dstVaultId) {
            pushToast("warning", "Select a destination playlist first.");
            return;
        }
        setBusy(true);
        try {
            const res = await apiFetch(`/api/v1/vaults/${currentVault.id}/move-all`, {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ target_vault_id: dstVaultId }),
            });
            const data = await res.json();
            if (!res.ok) {
                pushToast("error", data.error || "Failed to move playlist items.");
                return;
            }
            pushToast("success", `Moved ${data.moved ?? 0} item(s) to destination playlist.`);
            router.reload();
        } finally {
            setBusy(false);
        }
    };

    const askDeleteVault = (target: VaultFolder | null) => {
        if (!currentVault) return;
        setPendingDelete(playlistDeletion(currentVault, vaults, target, alsoDeleteDisk));
    };

    const deleteVault = async ({ id, target, removeDiskFiles }: PendingDelete) => {
        const params = new URLSearchParams();
        if (removeDiskFiles) params.set("delete_disk", "true");
        if (target) params.set("target_vault_id", String(target.id));
        const res = await apiFetch(`/api/v1/vaults/${id}?${params.toString()}`, {
            method: "DELETE",
        });
        const data = await res.json();
        if (!res.ok) {
            pushToast("error", data.error || "Failed to delete playlist.");
            return;
        }
        pushToast(
            "success",
            target ? `Moved ${data.moved ?? 0} item(s) and deleted playlist.` : "Playlist deleted."
        );
        onAfterVaultDeleted?.(id, target?.id ?? null);
        onClose();
        router.reload();
    };

    const handleRenameCategory = async () => {
        if (!currentCat) return;
        const clean = sanitizeCategoryInput(catNameInput).trim();
        if (!clean) {
            pushToast("error", "Category name cannot be empty.");
            return;
        }
        setBusy(true);
        try {
            const res = await apiFetch(`/api/v1/categories/${currentCat.id}`, {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ name: clean }),
            });
            const data = await res.json();
            if (!res.ok) {
                pushToast("error", data.error || "Failed to rename category.");
                return;
            }
            pushToast("success", `Category renamed to '${data.category?.name ?? clean}'.`);
            router.reload();
        } finally {
            setBusy(false);
        }
    };

    const handleMoveCategoryItems = async () => {
        if (!currentCat || !dstCatId) {
            pushToast("warning", "Select a destination category first.");
            return;
        }
        setBusy(true);
        try {
            const res = await apiFetch(`/api/v1/categories/${currentCat.id}/move-all`, {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ target_category_id: dstCatId }),
            });
            const data = await res.json();
            if (!res.ok) {
                pushToast("error", data.error || "Failed to move category items.");
                return;
            }
            pushToast("success", `Moved ${data.moved ?? 0} item(s) to destination category.`);
            router.reload();
        } finally {
            setBusy(false);
        }
    };

    const askDeleteCategory = (target: Category | null) => {
        if (!currentCat) return;
        setPendingDelete({
            kind: "category",
            id: currentCat.id,
            name: currentCat.name,
            clipCount: currentCatCount,
            target,
            removeDiskFiles: false,
            subfolders: [],
        });
    };

    const deleteCategory = async ({ id, target }: PendingDelete) => {
        const params = new URLSearchParams();
        if (target) params.set("target_category_id", String(target.id));
        const res = await apiFetch(`/api/v1/categories/${id}?${params.toString()}`, {
            method: "DELETE",
        });
        const data = await res.json();
        if (!res.ok) {
            pushToast("error", data.error || "Failed to delete category.");
            return;
        }
        pushToast(
            "success",
            target ? `Moved ${data.moved ?? 0} item(s) and deleted category.` : "Category deleted."
        );
        onAfterCategoryDeleted?.(id, target?.id ?? null);
        onClose();
        router.reload();
    };

    return (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs">
            <div className="max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-slate-200 bg-white p-6 text-black shadow-2xl dark:border-slate-700 dark:bg-slate-900 dark:text-slate-100">
                {/* Header */}
                <div className="mb-4 flex items-start justify-between gap-3">
                    <div>
                        <h3 className="text-lg font-bold">{t(lang, "lib.manage_title")}</h3>
                        <p className="text-xs text-slate-600 dark:text-slate-400">
                            Rename playlists/categories, move items in bulk, or transfer items before
                            deleting.
                        </p>
                    </div>
                    <button
                        type="button"
                        onClick={onClose}
                        className="rounded-lg p-1.5 text-slate-500 transition hover:bg-slate-100 hover:text-black dark:hover:bg-slate-800 dark:hover:text-white"
                    >
                        <X className="h-5 w-5" />
                    </button>
                </div>

                {/* Tabs */}
                <div className="mb-4 grid grid-cols-2 gap-2">
                    <button
                        type="button"
                        onClick={() => setTab("playlists")}
                        className={`inline-flex items-center justify-center gap-2 rounded-xl border px-3 py-2.5 text-xs font-bold transition ${
                            tab === "playlists"
                                ? "border-black bg-black text-white dark:border-white dark:bg-white dark:text-black"
                                : "border-slate-300 bg-slate-50 text-black hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200 dark:hover:bg-slate-700"
                        }`}
                    >
                        <FolderKanban className="h-4 w-4" />
                        {t(lang, "lib.playlists")} / Folders ({vaults.length})
                    </button>
                    <button
                        type="button"
                        onClick={() => setTab("categories")}
                        className={`inline-flex items-center justify-center gap-2 rounded-xl border px-3 py-2.5 text-xs font-bold transition ${
                            tab === "categories"
                                ? "border-black bg-black text-white dark:border-white dark:bg-white dark:text-black"
                                : "border-slate-300 bg-slate-50 text-black hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-800 dark:text-slate-200 dark:hover:bg-slate-700"
                        }`}
                    >
                        <Tag className="h-4 w-4" />
                        Categories ({categories.length}/{MAX_CATEGORIES})
                    </button>
                </div>

                {tab === "playlists" ? (
                    <div className="space-y-4">
                        {/* 1. Source Playlist */}
                        <div>
                            <label className="mb-1.5 block text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-400">
                                1. Select Playlist (exports/ folder)
                            </label>
                            <select
                                value={srcVaultId}
                                onChange={(e) => selectVault(Number(e.target.value))}
                                className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2.5 text-sm font-semibold text-black outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                            >
                                {vaults.map((v) => (
                                    <option key={v.id} value={v.id}>
                                        exports/{v.name}/ ({v.asset_count} items ·{" "}
                                        {formatBytes(v.size_bytes)})
                                    </option>
                                ))}
                            </select>
                        </div>

                        {/* 2. Rename Playlist */}
                        <div className="rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-slate-950/60">
                            <div className="mb-2 text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-400">
                                2. Rename Playlist (snake_case)
                            </div>
                            <div className="grid gap-2.5 sm:grid-cols-2">
                                <input
                                    type="text"
                                    value={vaultNameInput}
                                    onChange={(e) => setVaultNameInput(e.target.value)}
                                    placeholder="playlist_name"
                                    className="rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm text-black outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                                />
                                <input
                                    type="text"
                                    value={vaultDescInput}
                                    onChange={(e) => setVaultDescInput(e.target.value)}
                                    placeholder="Optional description"
                                    className="rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm text-black outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                                />
                            </div>
                            <div className="mt-3 flex items-center justify-between gap-2">
                                <span className="text-xs text-slate-600 dark:text-slate-400">
                                    Preview: exports/
                                    {sanitizeVaultFolderName(vaultNameInput) || "<snake_case>"}/
                                </span>
                                <button
                                    type="button"
                                    disabled={busy || !currentVault}
                                    onClick={handleRenameVault}
                                    className="rounded-xl bg-black px-4 py-2 text-xs font-bold text-white transition hover:opacity-90 disabled:opacity-50 dark:bg-white dark:text-black"
                                >
                                    {t(lang, "btn.save")}
                                </button>
                            </div>
                        </div>

                        {/* 2b. Playlist Cover / Logo Artwork */}
                        {currentVault && (
                            <div className="flex items-center gap-4 rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-slate-950/60">
                                <div className="flex h-16 w-16 shrink-0 items-center justify-center overflow-hidden rounded-xl border border-slate-300 bg-emerald-600 text-sm font-black text-white dark:border-slate-700">
                                    {vaultCoverUrl(currentVault) ? (
                                        <img
                                            src={vaultCoverUrl(currentVault) ?? ""}
                                            alt={currentVault.name}
                                            className="h-full w-full object-cover"
                                        />
                                    ) : (
                                        currentVault.name.slice(0, 2).toUpperCase()
                                    )}
                                </div>
                                <div className="min-w-0 flex-1 space-y-1.5">
                                    <div className="text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-400">
                                        Playlist Cover / Logo
                                    </div>
                                    <p className="text-[11px] text-slate-600 dark:text-slate-400">
                                        {t(lang, "lib.cover_hint")}
                                    </p>
                                    <div className="flex flex-wrap items-center gap-2 pt-0.5">
                                        <input
                                            ref={coverInputRef}
                                            type="file"
                                            accept="image/png,image/jpeg,image/webp"
                                            onChange={handleImportCover}
                                            className="hidden"
                                        />
                                        <button
                                            type="button"
                                            disabled={busy}
                                            onClick={() => coverInputRef.current?.click()}
                                            className="inline-flex items-center gap-1.5 rounded-lg bg-black px-3 py-1.5 text-xs font-bold text-white transition hover:opacity-90 disabled:opacity-50 dark:bg-white dark:text-black"
                                        >
                                            <ImagePlus className="h-3.5 w-3.5" />
                                            {t(lang, "lib.cover_import")}
                                        </button>
                                        {currentVault.cover_image_path && (
                                            <button
                                                type="button"
                                                disabled={busy}
                                                onClick={handleClearCover}
                                                className="rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-bold hover:bg-slate-100 disabled:opacity-50 dark:border-slate-700 dark:hover:bg-slate-800"
                                            >
                                                {t(lang, "lib.cover_remove")}
                                            </button>
                                        )}
                                    </div>
                                </div>
                            </div>
                        )}

                        {/* 3. Move All Items */}
                        <div className="rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-slate-950/60">
                            <div className="mb-2 text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-400">
                                3. Move All Items ({currentVault?.asset_count ?? 0}) to Another
                                Playlist
                            </div>
                            <div className="flex flex-wrap items-center gap-2">
                                <select
                                    value={dstVaultId}
                                    onChange={(e) => setDstVaultId(Number(e.target.value))}
                                    className="min-w-[200px] flex-1 rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm text-black outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                                >
                                    {otherVaults.map((ov) => (
                                        <option key={ov.id} value={ov.id}>
                                            exports/{ov.name}/ ({ov.asset_count} items)
                                        </option>
                                    ))}
                                </select>
                                <button
                                    type="button"
                                    disabled={busy || !currentVault || !dstVaultId}
                                    onClick={handleMoveVaultItems}
                                    className="inline-flex items-center gap-1.5 rounded-full bg-emerald-600 px-4 py-2 text-xs font-bold text-white transition hover:bg-emerald-500 disabled:opacity-50"
                                >
                                    <ArrowRightLeft className="h-3.5 w-3.5" />
                                    {t(lang, "lib.move_items_btn")} (
                                    {currentVault?.asset_count ?? 0})
                                </button>
                            </div>
                        </div>

                        {/* 4. Delete Playlist (Session-guarded) */}
                        {!canDelete ? (
                            <div className="rounded-xl border border-slate-200 bg-slate-50 p-3 text-xs text-slate-600 dark:border-slate-800 dark:bg-slate-950/50 dark:text-slate-400">
                                {t(lang, "lib.delete_locked_hint")}
                            </div>
                        ) : (
                            <div className="rounded-xl border border-rose-500/70 bg-rose-50 p-4 dark:bg-rose-950/30">
                                <div className="mb-1 text-xs font-bold uppercase tracking-wider text-rose-600 dark:text-rose-400">
                                    4. Transfer & Delete Playlist &quot;{currentVault?.name}&quot;
                                </div>
                                <p className="mb-3 text-xs text-slate-700 dark:text-slate-300">
                                    Preserve all {currentVault?.asset_count ?? 0} file(s) by
                                    transferring them to the destination playlist above before
                                    deleting.
                                </p>
                                <label className="mb-3 flex cursor-pointer items-center gap-2 text-xs font-medium">
                                    <input
                                        type="checkbox"
                                        checked={alsoDeleteDisk}
                                        onChange={(e) => setAlsoDeleteDisk(e.target.checked)}
                                    />
                                    Also remove folder from disk
                                </label>
                                <div className="flex flex-wrap justify-end gap-2">
                                    {dstVaultId > 0 && (
                                        <button
                                            type="button"
                                            disabled={busy}
                                            onClick={() =>
                                                askDeleteVault(
                                                    otherVaults.find((v) => v.id === dstVaultId) ??
                                                        null
                                                )
                                            }
                                            className="inline-flex items-center gap-1.5 rounded-full bg-rose-600 px-4 py-2 text-xs font-bold text-white transition hover:bg-rose-500 disabled:opacity-50"
                                        >
                                            <Trash2 className="h-3.5 w-3.5" />
                                            {t(lang, "lib.move_and_delete")} (
                                            {currentVault?.asset_count ?? 0})
                                        </button>
                                    )}
                                    <button
                                        type="button"
                                        disabled={busy}
                                        onClick={() => askDeleteVault(null)}
                                        className="rounded-full border border-rose-500 px-4 py-2 text-xs font-bold text-rose-600 transition hover:bg-rose-600 hover:text-white disabled:opacity-50 dark:text-rose-400"
                                    >
                                        {t(lang, "btn.delete")}
                                    </button>
                                </div>
                            </div>
                        )}
                    </div>
                ) : (
                    <div className="space-y-4">
                        {/* 1. Source Category */}
                        <div>
                            <label className="mb-1.5 block text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-400">
                                1. Select Category (UPPERCASE)
                            </label>
                            <select
                                value={srcCatId}
                                onChange={(e) => selectCategory(Number(e.target.value))}
                                className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2.5 text-sm font-semibold text-black outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                            >
                                {categories.map((c) => {
                                    const cnt = assets.filter((a) => a.category_id === c.id).length;
                                    return (
                                        <option key={c.id} value={c.id}>
                                            {c.name} ({cnt} items)
                                        </option>
                                    );
                                })}
                            </select>
                        </div>

                        {/* 2. Rename Category */}
                        <div className="rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-slate-950/60">
                            <div className="mb-2 text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-400">
                                2. Rename Category (UPPERCASE alphanumeric only)
                            </div>
                            <div className="flex flex-wrap items-center gap-2">
                                <input
                                    type="text"
                                    value={catNameInput}
                                    onChange={(e) =>
                                        setCatNameInput(sanitizeCategoryInput(e.target.value))
                                    }
                                    placeholder="E.G. MEMES 2026"
                                    className="min-w-[200px] flex-1 rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm font-semibold uppercase text-black outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                                />
                                <button
                                    type="button"
                                    disabled={busy || !currentCat}
                                    onClick={handleRenameCategory}
                                    className="rounded-xl bg-black px-4 py-2 text-xs font-bold text-white transition hover:opacity-90 disabled:opacity-50 dark:bg-white dark:text-black"
                                >
                                    {t(lang, "btn.save")}
                                </button>
                            </div>
                        </div>

                        {/* 3. Move All Category Items */}
                        <div className="rounded-xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-slate-950/60">
                            <div className="mb-2 text-xs font-bold uppercase tracking-wider text-slate-600 dark:text-slate-400">
                                3. Move All Items ({currentCatCount}) to Another Category
                            </div>
                            <div className="flex flex-wrap items-center gap-2">
                                <select
                                    value={dstCatId}
                                    onChange={(e) => setDstCatId(Number(e.target.value))}
                                    className="min-w-[200px] flex-1 rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm text-black outline-none focus:border-emerald-500 dark:border-slate-700 dark:bg-slate-900 dark:text-white"
                                >
                                    {otherCats.map((oc) => (
                                        <option key={oc.id} value={oc.id}>
                                            {oc.name}
                                        </option>
                                    ))}
                                </select>
                                <button
                                    type="button"
                                    disabled={busy || !currentCat || !dstCatId}
                                    onClick={handleMoveCategoryItems}
                                    className="inline-flex items-center gap-1.5 rounded-full bg-emerald-600 px-4 py-2 text-xs font-bold text-white transition hover:bg-emerald-500 disabled:opacity-50"
                                >
                                    <ArrowRightLeft className="h-3.5 w-3.5" />
                                    {t(lang, "lib.move_items_btn")} ({currentCatCount})
                                </button>
                            </div>
                        </div>

                        {/* 4. Delete Category (Session-guarded) */}
                        {!canDelete ? (
                            <div className="rounded-xl border border-slate-200 bg-slate-50 p-3 text-xs text-slate-600 dark:border-slate-800 dark:bg-slate-950/50 dark:text-slate-400">
                                {t(lang, "lib.delete_locked_hint")}
                            </div>
                        ) : (
                            <div className="rounded-xl border border-rose-500/70 bg-rose-50 p-4 dark:bg-rose-950/30">
                                <div className="mb-1 text-xs font-bold uppercase tracking-wider text-rose-600 dark:text-rose-400">
                                    4. Transfer & Delete Category &quot;{currentCat?.name}&quot;
                                </div>
                                <p className="mb-3 text-xs text-slate-700 dark:text-slate-300">
                                    Reassign all {currentCatCount} item(s) to the destination
                                    category above before deleting.
                                </p>
                                <div className="flex flex-wrap justify-end gap-2">
                                    {dstCatId > 0 && (
                                        <button
                                            type="button"
                                            disabled={busy}
                                            onClick={() =>
                                                askDeleteCategory(
                                                    otherCats.find((c) => c.id === dstCatId) ?? null
                                                )
                                            }
                                            className="inline-flex items-center gap-1.5 rounded-full bg-rose-600 px-4 py-2 text-xs font-bold text-white transition hover:bg-rose-500 disabled:opacity-50"
                                        >
                                            <Trash2 className="h-3.5 w-3.5" />
                                            {t(lang, "lib.move_and_delete")} ({currentCatCount})
                                        </button>
                                    )}
                                    <button
                                        type="button"
                                        disabled={busy}
                                        onClick={() => askDeleteCategory(null)}
                                        className="rounded-full border border-rose-500 px-4 py-2 text-xs font-bold text-rose-600 transition hover:bg-rose-600 hover:text-white disabled:opacity-50 dark:text-rose-400"
                                    >
                                        {t(lang, "btn.delete")}
                                    </button>
                                </div>
                            </div>
                        )}
                    </div>
                )}
            </div>
            {pendingDelete && (
                <ConfirmDeleteDialog
                    name={pendingDelete.name}
                    summary={deleteSummary(lang, pendingDelete)}
                    blocked={pendingDelete.subfolders.length > 0}
                    lang={lang}
                    onConfirm={() =>
                        pendingDelete.kind === "playlist"
                            ? deleteVault(pendingDelete)
                            : deleteCategory(pendingDelete)
                    }
                    onClose={() => setPendingDelete(null)}
                />
            )}
        </div>
    );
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

interface ConfirmDeleteDialogProps {
    name: string;
    summary: readonly string[];
    /** The summary says why it cannot be deleted. */
    blocked?: boolean;
    lang: Lang;
    onConfirm: () => Promise<void>;
    onClose: () => void;
    /** Extra choices, shown between the summary and the buttons. */
    children?: React.ReactNode;
}

export function ConfirmDeleteDialog({
    name,
    summary,
    blocked = false,
    lang,
    onConfirm,
    onClose,
    children,
}: ConfirmDeleteDialogProps) {
    const dialogRef = useRef<HTMLDialogElement | null>(null);
    const cancelRef = useRef<HTMLButtonElement | null>(null);
    const [deleting, setDeleting] = useState(false);

    // A dialog removed while open does not give the focus back to the button that opened it.
    useLayoutEffect(() => {
        const dialog = dialogRef.current;
        dialog?.showModal();
        cancelRef.current?.focus();
        return () => dialog?.close();
    }, []);

    const confirm = async () => {
        setDeleting(true);
        try {
            await onConfirm();
        } finally {
            onClose();
        }
    };

    return (
        <dialog
            ref={dialogRef}
            aria-labelledby="confirm-delete-title"
            aria-describedby="confirm-delete-summary"
            onCancel={(e) => {
                if (deleting) e.preventDefault();
            }}
            onClose={onClose}
            className="m-auto w-full max-w-md space-y-4 overscroll-contain break-words rounded-2xl border border-rose-500/40 bg-slate-900 p-6 text-slate-100 shadow-2xl backdrop:overflow-hidden backdrop:overscroll-contain backdrop:bg-black/70"
        >
            <h1 id="confirm-delete-title" className="text-lg font-bold text-white">
                {t(lang, "btn.confirm_delete")}: {name}
            </h1>
            <div id="confirm-delete-summary" className="space-y-1.5 text-xs text-slate-300">
                {summary.map((line) => (
                    <p key={line}>{line}</p>
                ))}
            </div>
            {children}
            <div className="flex justify-end gap-2 pt-2">
                <button
                    ref={cancelRef}
                    type="button"
                    disabled={deleting}
                    onClick={() => dialogRef.current?.close()}
                    className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                >
                    {t(lang, "btn.cancel")}
                </button>
                <button
                    type="button"
                    disabled={deleting || blocked}
                    onClick={() => void confirm()}
                    className="rounded-full bg-rose-600 px-4 py-2 text-sm font-semibold text-white hover:bg-rose-500 disabled:opacity-50"
                >
                    {t(lang, "btn.confirm_delete")}
                </button>
            </div>
        </dialog>
    );
}
