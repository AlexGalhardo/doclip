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
    X,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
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

interface VaultPageProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

export default function Vault({ vaults, assets, categories }: VaultPageProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [selectedVaultId, setSelectedVaultId] = useState<number | "all">("all");
    const [selectedCategoryId, setSelectedCategoryId] = useState<number | "all">("all");
    const [formatFilter, setFormatFilter] = useState<"all" | "mp4" | "mp3">("all");
    const [search, setSearch] = useState("");
    const [previewAsset, setPreviewAsset] = useState<MediaAsset | null>(assets[0] ?? null);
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

    const [editingAsset, setEditingAsset] = useState<MediaAsset | null>(null);
    const [assetName, setAssetName] = useState("");
    const [assetVaultId, setAssetVaultId] = useState<number>(0);
    const [assetCategoryId, setAssetCategoryId] = useState<number | null>(null);

    const [confirmDeleteAsset, setConfirmDeleteAsset] = useState<MediaAsset | null>(null);
    const [confirmDeleteVault, setConfirmDeleteVault] = useState<VaultFolder | null>(null);
    const [deleteVaultDisk, setDeleteVaultDisk] = useState(false);
    const [busy, setBusy] = useState(false);

    useEffect(() => subscribeSessionDelete(setSessionDeleteEnabledState), []);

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
            const resp = await fetch(url, {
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
            const resp = await fetch("/api/v1/categories", {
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
            const resp = await fetch(`/api/v1/assets/${editingAsset.id}`, {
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
            const resp = await fetch(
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
            const resp = await fetch(`/api/v1/assets/${confirmDeleteAsset.id}`, {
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
                        <option value="all">{t(lang, "vault.all_folders")}</option>
                        {vaults.map((v) => (
                            <option key={v.id} value={v.id}>
                                {v.name}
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

            {/* Task 4d: 3 EQUAL-WIDTH COLUMNS with uniform card styling (Folders | Assets | Live Preview) */}
            <div className="grid items-start gap-4 lg:grid-cols-3">
                {/* Column 1: Vault Folder Cards */}
                <div className="min-w-0 space-y-3">
                    <div className="flex items-center justify-between px-1 text-xs font-bold uppercase tracking-wider text-slate-400">
                        <span>
                            {t(lang, "vault.col_folders")} ({vaults.length})
                        </span>
                        <span className="text-indigo-400">{formatBytes(totalVaultBytes)}</span>
                    </div>

                    <button
                        type="button"
                        onClick={() => setSelectedVaultId("all")}
                        className={`w-full rounded-2xl border p-4 text-left transition ${
                            selectedVaultId === "all"
                                ? "border-indigo-500 bg-indigo-950/40 shadow-lg"
                                : "border-slate-800 bg-slate-900/60 hover:border-slate-700"
                        }`}
                    >
                        <div className="flex items-center justify-between">
                            <span className="inline-flex items-center gap-2 text-sm font-semibold text-white">
                                <Folder className="h-4 w-4 text-indigo-400" />
                                {t(lang, "vault.all_folders")}
                            </span>
                            <span className="rounded-full bg-slate-800 px-2 py-0.5 text-xs text-slate-300">
                                {assets.length} items
                            </span>
                        </div>
                        <div className="mt-2 flex items-center gap-1.5 text-xs text-slate-400">
                            <HardDrive className="h-3.5 w-3.5 text-indigo-400" />
                            <span>{formatBytes(totalVaultBytes)}</span>
                        </div>
                    </button>

                    {vaults.map((vault) => {
                        const active = selectedVaultId === vault.id;
                        return (
                            <div
                                key={vault.id}
                                onClick={() => setSelectedVaultId(vault.id)}
                                className={`cursor-pointer rounded-2xl border p-4 transition ${
                                    active
                                        ? "border-indigo-500 bg-indigo-950/40 shadow-lg"
                                        : "border-slate-800 bg-slate-900/60 hover:border-slate-700"
                                }`}
                            >
                                <div className="flex items-start justify-between gap-2">
                                    <div className="flex min-w-0 items-center gap-2">
                                        <Folder className="h-4 w-4 shrink-0 text-amber-400" />
                                        <span className="truncate text-sm font-semibold text-white">
                                            {vault.name}
                                        </span>
                                    </div>
                                    <span className="inline-flex shrink-0 items-center gap-1 text-xs font-semibold text-indigo-300">
                                        <HardDrive className="h-3.5 w-3.5" />
                                        {formatBytes(vault.size_bytes)}
                                    </span>
                                </div>
                                <p
                                    className="mt-1 truncate font-mono text-[11px] text-slate-500"
                                    title={vault.folder_path}
                                >
                                    {vault.asset_count} items · {vault.folder_path}
                                </p>
                                <div
                                    className="mt-3 flex flex-wrap items-center gap-1.5 text-xs text-slate-300"
                                    onClick={(e) => e.stopPropagation()}
                                >
                                    <button
                                        type="button"
                                        onClick={() => copyPath(vault.folder_path)}
                                        className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                    >
                                        <Copy className="h-3 w-3" />
                                        {t(lang, "btn.copy_path")}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => openEditFolder(vault)}
                                        className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                    >
                                        <Pencil className="h-3 w-3" />
                                        {t(lang, "btn.edit")}
                                    </button>
                                    {/* Task 2: Hide Delete button completely when sessionDeleteEnabled is false */}
                                    {sessionDeleteEnabled && (
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setDeleteVaultDisk(false);
                                                setConfirmDeleteVault(vault);
                                            }}
                                            className="inline-flex items-center gap-1 rounded-full bg-rose-600 px-3 py-1 text-xs font-semibold text-white transition hover:bg-rose-500"
                                        >
                                            <Trash2 className="h-3 w-3" />
                                            {t(lang, "btn.delete")}
                                        </button>
                                    )}
                                </div>
                            </div>
                        );
                    })}
                </div>

                {/* Column 2: Individual Assets */}
                <div className="min-w-0 space-y-3">
                    <div className="flex items-center justify-between px-1 text-xs font-bold uppercase tracking-wider text-slate-400">
                        <span>
                            {t(lang, "vault.col_assets")} ({filteredAssets.length})
                        </span>
                    </div>

                    {filteredAssets.length === 0 ? (
                        <div className="rounded-2xl border border-dashed border-slate-800 bg-slate-900/40 p-6 text-center text-xs text-slate-400">
                            No media items found.
                        </div>
                    ) : (
                        filteredAssets.map((asset) => {
                            const isSelected = previewAsset?.id === asset.id;
                            return (
                                <div
                                    key={asset.id}
                                    className={`rounded-2xl border p-4 transition ${
                                        isSelected
                                            ? "border-indigo-500 bg-indigo-950/30 shadow-lg"
                                            : "border-slate-800 bg-slate-900/60 hover:border-slate-700"
                                    }`}
                                >
                                    <div className="flex items-start justify-between gap-2">
                                        <div className="min-w-0 flex-1">
                                            <div className="flex items-center gap-1.5">
                                                {asset.format === "mp3" ? (
                                                    <Music className="h-4 w-4 shrink-0 text-fuchsia-400" />
                                                ) : (
                                                    <Film className="h-4 w-4 shrink-0 text-indigo-400" />
                                                )}
                                                <h3 className="truncate text-sm font-semibold text-white">
                                                    {asset.title}
                                                </h3>
                                            </div>
                                            <div className="mt-1 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-[11px] text-slate-400">
                                                <span>{asset.vault_name}</span>
                                                <span className="inline-flex items-center gap-1">
                                                    <Clock className="h-3 w-3" />
                                                    {formatDuration(asset.duration_secs)}
                                                </span>
                                                <span className="inline-flex items-center gap-1 font-medium text-indigo-300">
                                                    <HardDrive className="h-3 w-3" />
                                                    {formatBytes(asset.size_bytes)}
                                                </span>
                                                <span className="inline-flex items-center gap-1">
                                                    <Calendar className="h-3 w-3" />
                                                    {asset.created_at}
                                                </span>
                                            </div>
                                        </div>
                                        <span
                                            className="shrink-0 rounded-full px-2 py-0.5 text-[10px] font-semibold text-white"
                                            style={{ backgroundColor: asset.category_color }}
                                        >
                                            {asset.category_name}
                                        </span>
                                    </div>

                                    <div className="mt-3 flex flex-wrap items-center gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => setPreviewAsset(asset)}
                                            className="inline-flex items-center gap-1 rounded-lg bg-indigo-600 px-2.5 py-1 text-xs font-semibold text-white transition hover:bg-indigo-500"
                                        >
                                            <Play className="h-3 w-3" />
                                            {t(lang, "btn.watch")}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => openEditAssetModal(asset)}
                                            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                        >
                                            <Pencil className="h-3 w-3" />
                                            {t(lang, "btn.rename_edit")}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => copyPath(asset.file_path)}
                                            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                        >
                                            <Copy className="h-3 w-3" />
                                            {t(lang, "btn.copy_path")}
                                        </button>
                                        {/* Task 2: Hide Delete button completely when sessionDeleteEnabled is false */}
                                        {sessionDeleteEnabled && (
                                            <button
                                                type="button"
                                                onClick={() => setConfirmDeleteAsset(asset)}
                                                className="inline-flex items-center gap-1 rounded-full bg-rose-600 px-3 py-1 text-xs font-semibold text-white transition hover:bg-rose-500"
                                            >
                                                <Trash2 className="h-3 w-3" />
                                                {t(lang, "btn.delete")}
                                            </button>
                                        )}
                                    </div>
                                </div>
                            );
                        })
                    )}
                </div>

                {/* Column 3: Playable Preview Column */}
                <div className="min-w-0 space-y-3 lg:sticky lg:top-20">
                    <div className="flex items-center justify-between px-1 text-xs font-bold uppercase tracking-wider text-slate-400">
                        <span>{t(lang, "vault.col_preview")}</span>
                    </div>
                    <MediaPreview asset={previewAsset} />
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
        </AppLayout>
    );
}
