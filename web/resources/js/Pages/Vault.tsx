import React, { useEffect, useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    FolderPlus,
    Tag,
    Folder,
    Pencil,
    Trash2,
    Search,
    Play,
    HardDrive,
    Clock,
    Film,
    Music,
    Copy,
    Calendar,
    Settings2,
    X,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { ManageLibraryModal } from "../components/ManageLibraryModal";
import { MediaPreview } from "../components/MediaPreview";
import { pathOf } from "../playerQueue";
import { sessionAssetOn } from "../playerSession";
import {
    Category,
    MAX_CATEGORIES,
    MediaAsset,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    getSessionDeleteEnabled,
    pushToast,
    sanitizeCategoryInput,
    sanitizeVaultFolderName,
    subscribeSessionDelete,
} from "../types";
import { normalizeLang, t } from "../i18n";
import { apiFetch } from "../api";

interface VaultPageProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

export default function Vault({ vaults, assets, categories }: VaultPageProps) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [selectedVaultId, setSelectedVaultId] = useState<number | "all">("all");
    const [selectedCategoryId, setSelectedCategoryId] = useState<number | "all">("all");
    const [formatFilter, setFormatFilter] = useState<"all" | "mp4" | "mp3">("all");
    const [search, setSearch] = useState("");
    const [previewAsset, setPreviewAsset] = useState<MediaAsset | null>(() =>
        sessionAssetOn(assets, pathOf(url))
    );
    const [sessionDeleteEnabled, setSessionDeleteEnabledState] = useState<boolean>(
        getSessionDeleteEnabled()
    );

    const [folderModalOpen, setFolderModalOpen] = useState(false);
    const [editingVault, setEditingVault] = useState<VaultFolder | null>(null);
    const [vaultName, setVaultName] = useState("");
    const [vaultDesc, setVaultDesc] = useState("");
    const [parentVaultId, setParentVaultId] = useState<number | null>(null);

    const [categoryModalOpen, setCategoryModalOpen] = useState(false);
    const [categoryName, setCategoryName] = useState("");
    const [manageModalOpen, setManageModalOpen] = useState(false);

    const [editingAsset, setEditingAsset] = useState<MediaAsset | null>(null);
    const [assetName, setAssetName] = useState("");
    const [assetVaultId, setAssetVaultId] = useState<number>(0);
    const [assetCategoryId, setAssetCategoryId] = useState<number | null>(null);

    const [confirmDeleteAsset, setConfirmDeleteAsset] = useState<MediaAsset | null>(null);
    const [confirmDeleteVault, setConfirmDeleteVault] = useState<VaultFolder | null>(null);
    const [deleteVaultDisk, setDeleteVaultDisk] = useState(false);
    const [busy, setBusy] = useState(false);

    useEffect(() => subscribeSessionDelete(setSessionDeleteEnabledState), []);

    // Deep-link support from History ("View in Folder"): /vault?vault_id=<id>&asset_id=<id>
    useEffect(() => {
        const params = new URLSearchParams(window.location.search);
        const vidParam = params.get("vault_id");
        const aidParam = params.get("asset_id");
        if (vidParam) {
            const vid = Number(vidParam);
            if (Number.isFinite(vid) && vaults.some((v) => v.id === vid)) {
                setSelectedVaultId(vid);
                setSelectedCategoryId("all");
                setFormatFilter("all");
                setSearch("");
            }
        }
        if (aidParam) {
            const aid = Number(aidParam);
            if (Number.isFinite(aid)) {
                const found = assets.find((a) => a.id === aid);
                if (found) {
                    setPreviewAsset(found);
                }
            }
        }
    }, [vaults, assets]);

    const filteredAssets = useMemo(() => {
        const q = search.trim().toLowerCase();
        return assets.filter((asset) => {
            if (selectedVaultId !== "all" && asset.vault_id !== selectedVaultId) return false;
            if (selectedCategoryId !== "all" && asset.category_id !== selectedCategoryId) {
                return false;
            }
            if (formatFilter !== "all" && asset.format.toLowerCase() !== formatFilter) return false;
            if (q) {
                // Task 7a: Search filters strictly by asset description/name (title & file_name)
                const hay = `${asset.title} ${asset.file_name}`.toLowerCase();
                if (!hay.includes(q)) return false;
            }
            return true;
        });
    }, [assets, selectedVaultId, selectedCategoryId, formatFilter, search]);

    const totalVaultBytes = useMemo(
        () => vaults.reduce((acc, v) => acc + v.size_bytes, 0),
        [vaults]
    );

    const copyPath = async (path: string) => {
        try {
            await navigator.clipboard.writeText(path);
            pushToast("success", `Path copied: ${path}`);
        } catch {
            pushToast("warning", "Clipboard unavailable in this browser context.");
        }
    };

    const openCreateFolder = () => {
        setEditingVault(null);
        setVaultName("");
        setVaultDesc("");
        setParentVaultId(null);
        setFolderModalOpen(true);
    };

    const openEditFolder = (vault: VaultFolder) => {
        setEditingVault(vault);
        setVaultName(vault.name);
        setVaultDesc(vault.description);
        setParentVaultId(null);
        setFolderModalOpen(true);
    };

    const openCreateCategory = () => {
        if (categories.length >= MAX_CATEGORIES) {
            pushToast("warning", `Category limit reached (${MAX_CATEGORIES} maximum).`);
            return;
        }
        setCategoryName("");
        setCategoryModalOpen(true);
    };

    const openEditAssetModal = (asset: MediaAsset) => {
        const stem = asset.file_name.replace(/\.[^.]+$/, "") || asset.title;
        setEditingAsset(asset);
        setAssetName(stem);
        setAssetVaultId(asset.vault_id);
        setAssetCategoryId(asset.category_id);
    };

    const submitFolder = async (e: React.FormEvent) => {
        e.preventDefault();
        setBusy(true);
        try {
            const url = editingVault ? `/api/v1/vaults/${editingVault.id}` : "/api/v1/vaults";
            const method = editingVault ? "PUT" : "POST";
            const resp = await apiFetch(url, {
                method,
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    name: vaultName,
                    folder_path: "",
                    description: vaultDesc,
                    parent_vault_id: editingVault ? null : parentVaultId,
                }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Failed to save folder.");
            } else {
                setFolderModalOpen(false);
                pushToast("success", "Vault saved inside exports/ (video/ + audio/).");
                router.reload();
            }
        } finally {
            setBusy(false);
        }
    };

    const submitCategory = async (e: React.FormEvent) => {
        e.preventDefault();
        const cleaned = sanitizeCategoryInput(categoryName).trim();
        if (!cleaned) {
            pushToast("warning", "Category name cannot be empty.");
            return;
        }
        setBusy(true);
        try {
            const resp = await apiFetch("/api/v1/categories", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ name: cleaned }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Failed to create category.");
            } else {
                setCategoryModalOpen(false);
                pushToast("success", `Category '${data.category?.name ?? cleaned}' created.`);
                router.reload();
            }
        } finally {
            setBusy(false);
        }
    };

    const submitEditAsset = async (e: React.FormEvent) => {
        e.preventDefault();
        if (!editingAsset) return;
        setBusy(true);
        try {
            const resp = await apiFetch(`/api/v1/assets/${editingAsset.id}`, {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    title: assetName,
                    file_stem: assetName,
                    category_id: assetCategoryId,
                    vault_id: assetVaultId,
                }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Failed to update asset.");
            } else {
                setEditingAsset(null);
                pushToast("success", "Asset renamed / moved cleanly.");
                router.reload();
            }
        } finally {
            setBusy(false);
        }
    };

    const executeDeleteVault = async () => {
        if (!confirmDeleteVault) return;
        setBusy(true);
        try {
            const resp = await apiFetch(
                `/api/v1/vaults/${confirmDeleteVault.id}?delete_disk=${deleteVaultDisk ? "1" : "0"}`,
                { method: "DELETE" }
            );
            if (!resp.ok) {
                const data = await resp.json().catch(() => ({}));
                pushToast("error", data.error || "Failed to delete vault.");
            } else {
                if (selectedVaultId === confirmDeleteVault.id) setSelectedVaultId("all");
                setConfirmDeleteVault(null);
                pushToast("success", "Vault deleted.");
                router.reload();
            }
        } finally {
            setBusy(false);
        }
    };

    const executeDeleteAsset = async () => {
        if (!confirmDeleteAsset) return;
        setBusy(true);
        try {
            const resp = await apiFetch(`/api/v1/assets/${confirmDeleteAsset.id}`, {
                method: "DELETE",
            });
            if (resp.ok) {
                if (previewAsset?.id === confirmDeleteAsset.id) setPreviewAsset(null);
                setConfirmDeleteAsset(null);
                pushToast("success", "Asset deleted.");
                router.reload();
            } else {
                const data = await resp.json().catch(() => ({}));
                pushToast("error", data.error || "Failed to delete asset.");
            }
        } finally {
            setBusy(false);
        }
    };

    const level1Vaults = useMemo(
        () => vaults.filter((v) => !v.name.includes("/")),
        [vaults]
    );
    const selectedParentVault = useMemo(
        () => (parentVaultId ? vaults.find((v) => v.id === parentVaultId) ?? null : null),
        [vaults, parentVaultId]
    );
    const snakeLeaf = sanitizeVaultFolderName(vaultName) || "<snake_case_name>";
    const snakePreview = selectedParentVault
        ? `${selectedParentVault.name}/${snakeLeaf}`
        : snakeLeaf;

    // Task 4a: 'Create Folder' + 'Create Category' buttons on far right of the Home header row
    const headerActions = (
        <>
            <button
                type="button"
                onClick={() => setManageModalOpen(true)}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-100 transition hover:bg-slate-800"
            >
                <Settings2 className="h-4 w-4" />
                {t(lang, "lib.manage_btn")}
            </button>
            <button
                type="button"
                onClick={openCreateFolder}
                className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-semibold text-white shadow-md transition hover:bg-indigo-500"
            >
                <FolderPlus className="h-4 w-4" />
                {t(lang, "btn.create_folder")}
            </button>
            <button
                type="button"
                onClick={openCreateCategory}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-100 transition hover:bg-slate-800"
            >
                <Tag className="h-4 w-4" />
                {t(lang, "btn.create_category")}
            </button>
        </>
    );

    return (
        <AppLayout
            active="vault"
            title={t(lang, "nav.home")}
            subtitle={t(lang, "sub.home")}
            headerActions={headerActions}
        >
            {/* Task 7: Search (asset name only) + 3 clean dropdowns (Folder, Category, Format) */}
            <section className="mb-5 rounded-2xl border border-slate-800 bg-slate-900/60 p-3">
                <div className="flex flex-wrap items-center gap-3">
                    <div className="relative min-w-[220px] flex-1">
                        <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-500" />
                        <input
                            type="text"
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            title={t(lang, "vault.search_desc")}
                            placeholder={t(lang, "vault.search_desc")}
                            className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2 pr-3 pl-9 text-sm text-white outline-none focus:border-indigo-500"
                        />
                    </div>
                    <select
                        value={selectedVaultId === "all" ? "all" : String(selectedVaultId)}
                        title="Filter by destination folder"
                        onChange={(e) =>
                            setSelectedVaultId(
                                e.target.value === "all" ? "all" : Number(e.target.value)
                            )
                        }
                        className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-200 outline-none focus:border-indigo-500"
                    >
                        <option value="all">
                            {t(lang, "vault.all_folders")} ({assets.length}) ·{" "}
                            {formatBytes(totalVaultBytes)}
                        </option>
                        {vaults.map((v) => (
                            <option key={v.id} value={v.id}>
                                exports/{v.name}/ ({v.asset_count}) · {formatBytes(v.size_bytes)}
                            </option>
                        ))}
                    </select>
                    <select
                        value={selectedCategoryId === "all" ? "all" : String(selectedCategoryId)}
                        title="Filter by category"
                        onChange={(e) =>
                            setSelectedCategoryId(
                                e.target.value === "all" ? "all" : Number(e.target.value)
                            )
                        }
                        className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-200 outline-none focus:border-indigo-500"
                    >
                        <option value="all">{t(lang, "vault.all_categories")}</option>
                        {categories.map((cat) => (
                            <option key={cat.id} value={cat.id}>
                                {cat.name}
                            </option>
                        ))}
                    </select>
                    <select
                        value={formatFilter}
                        title="Filter by media format (.mp4 or .mp3)"
                        onChange={(e) => setFormatFilter(e.target.value as "all" | "mp4" | "mp3")}
                        className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-200 outline-none focus:border-indigo-500"
                    >
                        <option value="all">MP4 + MP3</option>
                        <option value="mp4">.mp4</option>
                        <option value="mp3">.mp3</option>
                    </select>
                </div>
            </section>

            {/* Option 3: Split Inspector Layout (Left: Dense Asset Table | Right: Sticky YouTube Inspector) */}
            <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
                {/* LEFT PANE: Optional Folder Actions + High-Density Asset Table */}
                <div className="min-w-0 space-y-3">
                    {/* Selected Folder Inline Context Bar */}
                    {selectedVaultId !== "all" &&
                        (() => {
                            const activeVault = vaults.find((v) => v.id === selectedVaultId);
                            if (!activeVault) return null;
                            return (
                                <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-neutral-300 bg-white px-3.5 py-2.5 dark:border-neutral-800 dark:bg-neutral-950">
                                    <div className="min-w-0 flex-1">
                                        <div className="flex items-center gap-2 text-xs font-bold">
                                            <Folder className="h-3.5 w-3.5 shrink-0" />
                                            <span>{activeVault.name}</span>
                                            <span className="opacity-70">
                                                · {activeVault.asset_count} items ·{" "}
                                                {formatBytes(activeVault.size_bytes)}
                                            </span>
                                        </div>
                                        <p
                                            className="mt-0.5 truncate font-mono text-[11px] opacity-65"
                                            title={activeVault.folder_path}
                                        >
                                            {activeVault.folder_path}
                                        </p>
                                    </div>
                                    <div className="flex flex-wrap items-center gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => copyPath(activeVault.folder_path)}
                                            className="inline-flex items-center gap-1 rounded-lg border border-neutral-300 px-2.5 py-1 text-xs font-medium hover:bg-neutral-100 dark:border-neutral-700 dark:hover:bg-neutral-900"
                                        >
                                            <Copy className="h-3 w-3" />
                                            {t(lang, "btn.copy_path")}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => openEditFolder(activeVault)}
                                            className="inline-flex items-center gap-1 rounded-lg border border-neutral-300 px-2.5 py-1 text-xs font-medium hover:bg-neutral-100 dark:border-neutral-700 dark:hover:bg-neutral-900"
                                        >
                                            <Pencil className="h-3 w-3" />
                                            {t(lang, "btn.edit")}
                                        </button>
                                        {sessionDeleteEnabled && (
                                            <button
                                                type="button"
                                                onClick={() => {
                                                    setDeleteVaultDisk(false);
                                                    setConfirmDeleteVault(activeVault);
                                                }}
                                                className="inline-flex items-center gap-1 rounded-full border border-black bg-black px-3 py-1 text-xs font-semibold text-white dark:border-white dark:bg-white dark:text-black"
                                            >
                                                <Trash2 className="h-3 w-3" />
                                                {t(lang, "btn.delete")}
                                            </button>
                                        )}
                                    </div>
                                </div>
                            );
                        })()}

                    {/* Dense Scannable Asset Table (Linear / Finder style) */}
                    <div className="overflow-hidden rounded-2xl border border-neutral-300 bg-white dark:border-neutral-800 dark:bg-neutral-950">
                        <div className="grid grid-cols-12 gap-2 border-b border-neutral-200 bg-neutral-100 px-4 py-2.5 text-[11px] font-bold uppercase tracking-wider opacity-75 dark:border-neutral-800 dark:bg-neutral-900">
                            <div className="col-span-5">
                                Asset Name ({filteredAssets.length})
                            </div>
                            <div className="col-span-2">Folder</div>
                            <div className="col-span-2">Category</div>
                            <div className="col-span-1 text-right">Time</div>
                            <div className="col-span-2 text-right">Size</div>
                        </div>

                        {filteredAssets.length === 0 ? (
                            <div className="p-8 text-center text-xs opacity-65">
                                No media items found.
                            </div>
                        ) : (
                            <div className="divide-y divide-neutral-200 dark:divide-neutral-800">
                                {filteredAssets.map((asset) => {
                                    const isSelected = previewAsset?.id === asset.id;
                                    return (
                                        <div
                                            key={asset.id}
                                            onClick={() => setPreviewAsset(asset)}
                                            className={`grid cursor-pointer grid-cols-12 items-center gap-2 px-4 py-3 text-xs transition ${
                                                isSelected
                                                    ? "bg-black font-semibold text-white dark:bg-white dark:text-black"
                                                    : "hover:bg-neutral-100 dark:hover:bg-neutral-900"
                                            }`}
                                        >
                                            <div className="col-span-5 flex min-w-0 items-center gap-2">
                                                {asset.format === "mp3" ? (
                                                    <Music className="h-3.5 w-3.5 shrink-0" />
                                                ) : (
                                                    <Play className="h-3.5 w-3.5 shrink-0" />
                                                )}
                                                <span className="truncate text-sm">
                                                    {asset.file_name}
                                                </span>
                                                {asset.compressed && (
                                                    <span
                                                        title={t(lang, "lbl.compressed")}
                                                        className="inline-flex shrink-0 items-center rounded-full bg-emerald-600 px-1.5 py-0.5 text-[10px] font-extrabold text-white"
                                                    >
                                                        ✓
                                                    </span>
                                                )}
                                            </div>
                                            <div className="col-span-2 truncate opacity-80">
                                                {asset.vault_name}
                                            </div>
                                            <div className="col-span-2 truncate font-bold uppercase">
                                                {asset.category_name}
                                            </div>
                                            <div className="col-span-1 text-right font-mono opacity-80">
                                                {formatDuration(asset.duration_secs)}
                                            </div>
                                            <div className="col-span-2 text-right font-mono font-semibold">
                                                {formatBytes(asset.size_bytes)}
                                            </div>
                                        </div>
                                    );
                                })}
                            </div>
                        )}
                    </div>
                </div>

                {/* RIGHT PANE: Sticky YouTube-Style Inspector + Metadata & 2x2 Action Grid */}
                <div className="min-w-0 space-y-3 xl:sticky xl:top-20">
                    <MediaPreview asset={previewAsset} queue={filteredAssets} />

                    {previewAsset && (
                        <div className="space-y-3 rounded-2xl border border-neutral-300 bg-white p-4 dark:border-neutral-800 dark:bg-neutral-950">
                            <div className="text-[11px] font-bold uppercase tracking-wider opacity-70">
                                Inspector &amp; Actions
                            </div>
                            <div className="space-y-1 text-xs">
                                <div className="truncate font-mono">
                                    Folder: exports/{previewAsset.vault_name}/
                                    {previewAsset.format === "mp3" ? "audio/" : "video/"}
                                </div>
                                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 opacity-75">
                                    <span>Category: {previewAsset.category_name}</span>
                                    <span className="inline-flex items-center gap-1">
                                        <Calendar className="h-3 w-3" />
                                        {previewAsset.created_at}
                                    </span>
                                </div>
                                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 opacity-75">
                                    <span className="inline-flex items-center gap-1">
                                        <Clock className="h-3 w-3" />
                                        {formatDuration(previewAsset.duration_secs)}
                                    </span>
                                    <span className="inline-flex items-center gap-1">
                                        <HardDrive className="h-3 w-3" />
                                        {formatBytes(previewAsset.size_bytes)}
                                    </span>
                                    {previewAsset.width > 0 && previewAsset.height > 0 && (
                                        <span>
                                            {previewAsset.width}×{previewAsset.height}
                                        </span>
                                    )}
                                </div>
                            </div>

                            <div className="grid grid-cols-2 gap-2 pt-1">
                                <button
                                    type="button"
                                    onClick={() => openEditAssetModal(previewAsset)}
                                    className="inline-flex items-center justify-center gap-1.5 rounded-xl bg-black px-3 py-2 text-xs font-semibold text-white transition hover:opacity-85 dark:bg-white dark:text-black"
                                >
                                    <Pencil className="h-3.5 w-3.5" />
                                    {t(lang, "btn.rename_edit")}
                                </button>
                                <button
                                    type="button"
                                    onClick={() => copyPath(previewAsset.file_path)}
                                    className="inline-flex items-center justify-center gap-1.5 rounded-xl border border-neutral-300 px-3 py-2 text-xs font-semibold hover:bg-neutral-100 dark:border-neutral-700 dark:hover:bg-neutral-900"
                                >
                                    <Copy className="h-3.5 w-3.5" />
                                    {t(lang, "btn.copy_path")}
                                </button>
                                {sessionDeleteEnabled && (
                                    <button
                                        type="button"
                                        onClick={() => setConfirmDeleteAsset(previewAsset)}
                                        className="col-span-2 inline-flex items-center justify-center gap-1.5 rounded-xl border border-black bg-black px-3 py-2 text-xs font-semibold text-white dark:border-white dark:bg-white dark:text-black"
                                    >
                                        <Trash2 className="h-3.5 w-3.5" />
                                        {t(lang, "btn.delete")}
                                    </button>
                                )}
                            </div>
                        </div>
                    )}
                </div>
            </div>

            {/* Modal: Create / Edit Vault Folder */}
            {folderModalOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <form
                        onSubmit={submitFolder}
                        className="w-full max-w-md space-y-4 rounded-2xl border border-slate-700 bg-slate-900 p-6 shadow-2xl"
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                {editingVault ? t(lang, "btn.edit") : t(lang, "btn.create_folder")}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setFolderModalOpen(false)}
                                className="rounded-lg p-1 text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-4 w-4" />
                            </button>
                        </div>
                        {!editingVault && (
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    {t(lang, "vault.parent_folder")}
                                </label>
                                <select
                                    value={parentVaultId ?? ""}
                                    title="Select Root (exports/) for level 1 or a parent folder for level 2 (max 2 levels)"
                                    onChange={(e) =>
                                        setParentVaultId(
                                            e.target.value ? Number(e.target.value) : null
                                        )
                                    }
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                >
                                    <option value="">{t(lang, "vault.root_exports")}</option>
                                    {level1Vaults.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            exports/{v.name}/
                                        </option>
                                    ))}
                                </select>
                            </div>
                        )}
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-slate-300">
                                Folder name * (snake_case lowercase)
                            </label>
                            <input
                                type="text"
                                required
                                value={vaultName}
                                title="Lowercase snake_case folder name (e.g. games or gta6 inside games)"
                                onChange={(e) => setVaultName(e.target.value)}
                                placeholder="e.g. gta6 or memes_whatsapp"
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                            />
                            <p className="mt-1 font-mono text-[11px] text-indigo-400">
                                exports/{snakePreview}/&#123;video,audio&#125;
                            </p>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-slate-300">
                                Description
                            </label>
                            <input
                                type="text"
                                value={vaultDesc}
                                onChange={(e) => setVaultDesc(e.target.value)}
                                placeholder="Short description"
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                            />
                        </div>
                        <div className="flex justify-end gap-2 pt-2">
                            <button
                                type="button"
                                onClick={() => setFolderModalOpen(false)}
                                className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="submit"
                                disabled={busy}
                                className="rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                {busy ? "..." : t(lang, "btn.save")}
                            </button>
                        </div>
                    </form>
                </div>
            )}

            {/* Modal: Create Category (UPPERCASE letters & numbers only, max 20) */}
            {categoryModalOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <form
                        onSubmit={submitCategory}
                        className="w-full max-w-md space-y-4 rounded-2xl border border-slate-700 bg-slate-900 p-6 shadow-2xl"
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                {t(lang, "cat.modal_title")} ({categories.length}/{MAX_CATEGORIES})
                            </h3>
                            <button
                                type="button"
                                onClick={() => setCategoryModalOpen(false)}
                                className="rounded-lg p-1 text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-4 w-4" />
                            </button>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-slate-300">
                                Category Name * (UPPERCASE, letters &amp; numbers only)
                            </label>
                            <input
                                type="text"
                                required
                                maxLength={48}
                                value={categoryName}
                                onChange={(e) =>
                                    setCategoryName(sanitizeCategoryInput(e.target.value))
                                }
                                placeholder="E.G. MEMES 2026"
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm font-semibold uppercase tracking-wide text-white outline-none focus:border-indigo-500"
                            />
                            <p className="mt-1 text-[11px] text-slate-400">{t(lang, "cat.hint")}</p>
                        </div>
                        <div className="flex justify-end gap-2 pt-2">
                            <button
                                type="button"
                                onClick={() => setCategoryModalOpen(false)}
                                className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="submit"
                                disabled={busy || categories.length >= MAX_CATEGORIES}
                                className="rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                {busy ? "..." : t(lang, "btn.create_category")}
                            </button>
                        </div>
                    </form>
                </div>
            )}

            {/* Modal: Rename & Move Asset (Task 5: unified title == filename on disk, 4..=128 chars) */}
            {editingAsset && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <form
                        onSubmit={submitEditAsset}
                        className="w-full max-w-md space-y-4 rounded-2xl border border-slate-700 bg-slate-900 p-6 shadow-2xl"
                    >
                        <div className="flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                {t(lang, "btn.rename_edit")}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setEditingAsset(null)}
                                className="rounded-lg p-1 text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-4 w-4" />
                            </button>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs font-semibold text-slate-300">
                                Asset Name * (4–128 chars — same title &amp; file name on disk)
                            </label>
                            <input
                                type="text"
                                required
                                minLength={4}
                                maxLength={128}
                                value={assetName}
                                onChange={(e) => setAssetName(e.target.value)}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                            />
                        </div>
                        <div className="grid gap-3 sm:grid-cols-2">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    {t(lang, "dl.vault_label")}
                                </label>
                                <select
                                    value={assetVaultId}
                                    onChange={(e) => setAssetVaultId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                >
                                    {vaults.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            {v.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    Category
                                </label>
                                <select
                                    value={assetCategoryId ?? ""}
                                    onChange={(e) =>
                                        setAssetCategoryId(
                                            e.target.value ? Number(e.target.value) : null
                                        )
                                    }
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                >
                                    {categories.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>
                        <div className="flex justify-end gap-2 pt-2">
                            <button
                                type="button"
                                onClick={() => setEditingAsset(null)}
                                className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="submit"
                                disabled={busy}
                                className="rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                {busy ? "..." : t(lang, "btn.save")}
                            </button>
                        </div>
                    </form>
                </div>
            )}

            {/* Modal: Confirm Delete Vault */}
            {confirmDeleteVault && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-md space-y-4 rounded-2xl border border-rose-500/40 bg-slate-900 p-6 shadow-2xl">
                        <h3 className="text-lg font-bold text-white">
                            {t(lang, "btn.confirm_delete")}: {confirmDeleteVault.name}
                        </h3>
                        <label className="flex items-center gap-2 text-xs text-slate-300">
                            <input
                                type="checkbox"
                                checked={deleteVaultDisk}
                                onChange={(e) => setDeleteVaultDisk(e.target.checked)}
                            />
                            Also delete files on disk ({confirmDeleteVault.folder_path})
                        </label>
                        <div className="flex justify-end gap-2 pt-2">
                            <button
                                type="button"
                                onClick={() => setConfirmDeleteVault(null)}
                                className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="button"
                                disabled={busy}
                                onClick={executeDeleteVault}
                                className="rounded-full bg-rose-600 px-4 py-2 text-sm font-semibold text-white hover:bg-rose-500 disabled:opacity-50"
                            >
                                {t(lang, "btn.confirm_delete")}
                            </button>
                        </div>
                    </div>
                </div>
            )}

            {/* Modal: Confirm Delete Asset */}
            {confirmDeleteAsset && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-md space-y-4 rounded-2xl border border-rose-500/40 bg-slate-900 p-6 shadow-2xl">
                        <h3 className="text-lg font-bold text-white">
                            {t(lang, "btn.confirm_delete")}: {confirmDeleteAsset.title}
                        </h3>
                        <p className="text-xs text-slate-400">{confirmDeleteAsset.file_path}</p>
                        <div className="flex justify-end gap-2 pt-2">
                            <button
                                type="button"
                                onClick={() => setConfirmDeleteAsset(null)}
                                className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                            >
                                {t(lang, "btn.cancel")}
                            </button>
                            <button
                                type="button"
                                disabled={busy}
                                onClick={executeDeleteAsset}
                                className="rounded-full bg-rose-600 px-4 py-2 text-sm font-semibold text-white hover:bg-rose-500 disabled:opacity-50"
                            >
                                {t(lang, "btn.confirm_delete")}
                            </button>
                        </div>
                    </div>
                </div>
            )}
            <ManageLibraryModal
                open={manageModalOpen}
                initialVaultId={selectedVaultId === "all" ? null : selectedVaultId}
                initialCategoryId={selectedCategoryId === "all" ? null : selectedCategoryId}
                vaults={vaults}
                categories={categories}
                assets={assets}
                lang={lang}
                canDelete={sessionDeleteEnabled}
                onClose={() => setManageModalOpen(false)}
                onAfterVaultDeleted={(deletedId, fallbackId) => {
                    if (selectedVaultId === deletedId) {
                        setSelectedVaultId(fallbackId ?? "all");
                    }
                }}
                onAfterCategoryDeleted={(deletedId, fallbackId) => {
                    if (selectedCategoryId === deletedId) {
                        setSelectedCategoryId(fallbackId ?? "all");
                    }
                }}
            />
        </AppLayout>
    );
}
