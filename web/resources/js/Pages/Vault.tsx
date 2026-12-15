import React, { useEffect, useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    FolderPlus,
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
    MediaAsset,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    getSessionDeleteEnabled,
    pushToast,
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

    const [editingAsset, setEditingAsset] = useState<MediaAsset | null>(null);
    const [assetTitle, setAssetTitle] = useState("");
    const [assetFileStem, setAssetFileStem] = useState("");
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
                const hay =
                    `${asset.title} ${asset.file_name} ${asset.vault_name} ${asset.category_name} ${asset.platform} ${asset.created_at}`.toLowerCase();
                if (!hay.includes(q)) return false;
            }
            return true;
        });
    }, [assets, selectedVaultId, selectedCategoryId, formatFilter, search]);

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
        setFolderModalOpen(true);
    };

    const openEditFolder = (vault: VaultFolder) => {
        setEditingVault(vault);
        setVaultName(vault.name);
        setVaultDesc(vault.description);
        setFolderModalOpen(true);
    };

    const openEditAssetModal = (asset: MediaAsset) => {
        const stem = asset.file_name.replace(/\.[^.]+$/, "");
        setEditingAsset(asset);
        setAssetTitle(asset.title);
        setAssetFileStem(stem);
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

    const submitEditAsset = async (e: React.FormEvent) => {
        e.preventDefault();
        if (!editingAsset) return;
        setBusy(true);
        try {
            const resp = await fetch(`/api/v1/assets/${editingAsset.id}`, {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    title: assetTitle,
                    file_stem: assetFileStem,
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

    const requestDeleteVault = (vault: VaultFolder) => {
        if (!sessionDeleteEnabled) {
            pushToast("warning", "Deletion is disabled in this session. Enable it in Settings.");
            return;
        }
        setDeleteVaultDisk(false);
        setConfirmDeleteVault(vault);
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

    const requestDeleteAsset = (asset: MediaAsset) => {
        if (!sessionDeleteEnabled) {
            pushToast("warning", "Deletion is disabled in this session. Enable it in Settings.");
            return;
        }
        setConfirmDeleteAsset(asset);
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

    const snakePreview = sanitizeVaultFolderName(vaultName) || "<snake_case_name>";

    return (
        <AppLayout active="vault" title={t(lang, "nav.home")} subtitle={t(lang, "sub.home")}>
            {/* Vault folders section */}
            <section className="mb-8">
                <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 className="text-base font-semibold text-white">
                            Vaults in exports/ ({vaults.length})
                        </h2>
                        <p className="text-xs text-slate-400">
                            snake_case lowercase · video/ &amp; audio/
                        </p>
                    </div>
                    <button
                        type="button"
                        onClick={openCreateFolder}
                        className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white shadow-md transition hover:bg-indigo-500"
                    >
                        <FolderPlus className="h-4 w-4" />
                        {t(lang, "btn.create_folder")}
                    </button>
                </div>

                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    <button
                        type="button"
                        onClick={() => setSelectedVaultId("all")}
                        className={`rounded-2xl border p-4 text-left transition ${
                            selectedVaultId === "all"
                                ? "border-indigo-500 bg-indigo-950/40 shadow-lg"
                                : "border-slate-800 bg-slate-900/60 hover:border-slate-700"
                        }`}
                    >
                        <div className="flex items-center justify-between">
                            <span className="inline-flex items-center gap-2 font-semibold text-white">
                                <Folder className="h-4 w-4 text-indigo-400" />
                                {t(lang, "vault.all_folders")}
                            </span>
                            <span className="rounded-full bg-slate-800 px-2 py-0.5 text-xs text-slate-300">
                                {assets.length} items
                            </span>
                        </div>
                        <div className="mt-3 flex items-center gap-1.5 text-xs text-slate-400">
                            <HardDrive className="h-3.5 w-3.5 text-indigo-400" />
                            <span>
                                {formatBytes(vaults.reduce((acc, v) => acc + v.size_bytes, 0))}
                            </span>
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
                                        <span className="truncate font-semibold text-white">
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
                                    {vault.folder_path}
                                </p>
                                <div
                                    className="mt-3 flex flex-wrap items-center justify-between gap-1.5 text-xs text-slate-300"
                                    onClick={(e) => e.stopPropagation()}
                                >
                                    <span>{vault.asset_count} items</span>
                                    <div className="flex flex-wrap items-center gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => copyPath(vault.folder_path)}
                                            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                        >
                                            <Copy className="h-3 w-3" />
                                            {t(lang, "btn.copy_path")}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => openEditFolder(vault)}
                                            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                        >
                                            <Pencil className="h-3 w-3" />
                                            {t(lang, "btn.edit")}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => requestDeleteVault(vault)}
                                            className={`inline-flex items-center gap-1 rounded-full px-3 py-1 text-xs font-semibold text-white transition ${
                                                sessionDeleteEnabled
                                                    ? "bg-rose-600 hover:bg-rose-500"
                                                    : "bg-rose-600/35 hover:bg-rose-600/45"
                                            }`}
                                        >
                                            <Trash2 className="h-3 w-3" />
                                            {t(lang, "btn.delete")}
                                        </button>
                                    </div>
                                </div>
                            </div>
                        );
                    })}
                </div>
            </section>

            {/* Preview + Assets list */}
            <div className="grid gap-6 xl:grid-cols-12">
                <div className="space-y-4 xl:col-span-7">
                    <div className="flex flex-wrap items-center gap-3 rounded-2xl border border-slate-800 bg-slate-900/60 p-3">
                        <div className="relative min-w-[200px] flex-1">
                            <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-500" />
                            <input
                                type="text"
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                placeholder="Search title, file, folder, date..."
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2 pr-3 pl-9 text-sm text-white outline-none focus:border-indigo-500"
                            />
                        </div>
                        <select
                            value={selectedCategoryId === "all" ? "all" : String(selectedCategoryId)}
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
                            onChange={(e) =>
                                setFormatFilter(e.target.value as "all" | "mp4" | "mp3")
                            }
                            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-200 outline-none focus:border-indigo-500"
                        >
                            <option value="all">MP4 + MP3</option>
                            <option value="mp4">.mp4</option>
                            <option value="mp3">.mp3</option>
                        </select>
                    </div>

                    {filteredAssets.length === 0 ? (
                        <div className="rounded-2xl border border-dashed border-slate-800 bg-slate-900/40 p-10 text-center text-slate-400">
                            No media items found.
                        </div>
                    ) : (
                        <div className="space-y-3">
                            {filteredAssets.map((asset) => {
                                const isSelected = previewAsset?.id === asset.id;
                                return (
                                    <div
                                        key={asset.id}
                                        className={`rounded-2xl border p-4 transition ${
                                            isSelected
                                                ? "border-indigo-500 bg-indigo-950/30"
                                                : "border-slate-800 bg-slate-900/60 hover:border-slate-700"
                                        }`}
                                    >
                                        <div className="flex flex-wrap items-start justify-between gap-3">
                                            <div className="flex min-w-0 flex-1 items-start gap-3">
                                                <button
                                                    type="button"
                                                    onClick={() => setPreviewAsset(asset)}
                                                    className="relative flex h-16 w-24 shrink-0 items-center justify-center overflow-hidden rounded-xl border border-slate-800 bg-slate-950"
                                                >
                                                    {asset.thumbnail_path ? (
                                                        <img
                                                            src={`/thumb/${asset.id}`}
                                                            alt={asset.title}
                                                            className="h-full w-full object-cover"
                                                        />
                                                    ) : asset.format === "mp3" ? (
                                                        <Music className="h-6 w-6 text-fuchsia-400" />
                                                    ) : (
                                                        <Film className="h-6 w-6 text-indigo-400" />
                                                    )}
                                                    <span className="absolute inset-0 flex items-center justify-center bg-black/35 opacity-0 transition hover:opacity-100">
                                                        <Play className="h-6 w-6 fill-white text-white" />
                                                    </span>
                                                </button>
                                                <div className="min-w-0 flex-1">
                                                    <div className="flex items-center gap-2">
                                                        <button
                                                            type="button"
                                                            onClick={() => setPreviewAsset(asset)}
                                                            className="truncate text-left text-sm font-semibold text-white hover:text-indigo-300"
                                                        >
                                                            {asset.title}
                                                        </button>
                                                        <span
                                                            className="shrink-0 rounded-full px-2 py-0.5 text-[11px] font-semibold text-white"
                                                            style={{
                                                                backgroundColor:
                                                                    asset.category_color ||
                                                                    "#6366f1",
                                                            }}
                                                        >
                                                            {asset.category_name}
                                                        </span>
                                                    </div>
                                                    <div className="mt-0.5 truncate text-xs text-slate-400">
                                                        {asset.vault_name} · {asset.file_name} · .
                                                        {asset.format.toUpperCase()}
                                                    </div>
                                                    <div className="mt-2 flex flex-wrap items-center gap-2 text-xs text-slate-400">
                                                        <span className="inline-flex items-center gap-1 rounded-md bg-slate-800 px-2 py-0.5">
                                                            <HardDrive className="h-3 w-3 text-indigo-400" />
                                                            {formatBytes(asset.size_bytes)}
                                                        </span>
                                                        <span className="inline-flex items-center gap-1 rounded-md bg-slate-800 px-2 py-0.5">
                                                            <Clock className="h-3 w-3" />
                                                            {formatDuration(asset.duration_secs)}
                                                        </span>
                                                        <span className="inline-flex items-center gap-1 rounded-md bg-slate-800 px-2 py-0.5">
                                                            <Calendar className="h-3 w-3" />
                                                            {t(lang, "vault.created_at")}:{" "}
                                                            {asset.created_at}
                                                        </span>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        <div className="mt-3 flex flex-wrap items-center gap-2 border-t border-slate-800/80 pt-3">
                                            <button
                                                type="button"
                                                onClick={() => setPreviewAsset(asset)}
                                                className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500"
                                            >
                                                <Play className="h-3.5 w-3.5" />
                                                {t(lang, "btn.watch")}
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => openEditAssetModal(asset)}
                                                className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-800"
                                            >
                                                <Pencil className="h-3.5 w-3.5" />
                                                {t(lang, "btn.rename_edit")}
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => copyPath(asset.file_path)}
                                                className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-800"
                                            >
                                                <Copy className="h-3.5 w-3.5" />
                                                {t(lang, "btn.copy_path")}
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => requestDeleteAsset(asset)}
                                                className={`inline-flex items-center gap-1.5 rounded-full px-3.5 py-1.5 text-xs font-semibold text-white transition ${
                                                    sessionDeleteEnabled
                                                        ? "bg-rose-600 hover:bg-rose-500"
                                                        : "bg-rose-600/35 hover:bg-rose-600/45"
                                                }`}
                                            >
                                                <Trash2 className="h-3.5 w-3.5" />
                                                {t(lang, "btn.delete")}
                                            </button>
                                        </div>
                                    </div>
                                );
                            })}
                        </div>
                    )}
                </div>

                <div className="xl:col-span-5">
                    <div className="sticky top-24">
                        <MediaPreview asset={previewAsset} />
                    </div>
                </div>
            </div>

            {/* Modal 1: Create / Edit Vault (snake_case inside exports/) */}
            {folderModalOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
                        <div className="mb-4 flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                {editingVault ? t(lang, "btn.edit") : t(lang, "btn.create_folder")}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setFolderModalOpen(false)}
                                className="inline-flex items-center gap-1 rounded-lg px-2 py-1 text-xs text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-4 w-4" /> {t(lang, "btn.close")}
                            </button>
                        </div>

                        <form onSubmit={submitFolder} className="space-y-4">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    Folder Name * (snake_case lowercase, e.g. games, nao_acredito)
                                </label>
                                <input
                                    type="text"
                                    required
                                    value={vaultName}
                                    onChange={(e) => setVaultName(e.target.value)}
                                    placeholder="memes_whatsapp"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                />
                                <p className="mt-1 font-mono text-xs text-indigo-400">
                                    exports/{snakePreview}/video &amp; exports/{snakePreview}/audio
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
                </div>
            )}

            {/* Modal 2: Rename / Move Asset */}
            {editingAsset && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
                        <div className="mb-4 flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                {t(lang, "btn.rename_edit")}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setEditingAsset(null)}
                                className="inline-flex items-center gap-1 rounded-lg px-2 py-1 text-xs text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-4 w-4" /> {t(lang, "btn.close")}
                            </button>
                        </div>

                        <form onSubmit={submitEditAsset} className="space-y-4">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    Title *
                                </label>
                                <input
                                    type="text"
                                    required
                                    value={assetTitle}
                                    onChange={(e) => setAssetTitle(e.target.value)}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    File Name on Disk (without .{editingAsset.format})
                                </label>
                                <input
                                    type="text"
                                    required
                                    value={assetFileStem}
                                    onChange={(e) => setAssetFileStem(e.target.value)}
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
                                        <option value="">None</option>
                                        {categories.map((cat) => (
                                            <option key={cat.id} value={cat.id}>
                                                {cat.name}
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
                </div>
            )}

            {/* Modal 3: Confirm Delete Asset */}
            {confirmDeleteAsset && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-md rounded-2xl border border-rose-500/60 bg-slate-900 p-6 shadow-2xl">
                        <h3 className="text-lg font-bold text-rose-400">
                            {t(lang, "btn.confirm_delete")}
                        </h3>
                        <p className="mt-2 text-sm text-slate-200">
                            &quot;{confirmDeleteAsset.title}&quot; ({confirmDeleteAsset.file_name})
                        </p>
                        <div className="mt-5 flex justify-end gap-2">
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
                                className="rounded-full bg-rose-600 px-5 py-2 text-sm font-semibold text-white hover:bg-rose-500 disabled:opacity-50"
                            >
                                {busy ? "..." : t(lang, "btn.confirm_delete")}
                            </button>
                        </div>
                    </div>
                </div>
            )}

            {/* Modal 4: Confirm Delete Vault */}
            {confirmDeleteVault && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-md rounded-2xl border border-rose-500/60 bg-slate-900 p-6 shadow-2xl">
                        <h3 className="text-lg font-bold text-rose-400">
                            {t(lang, "btn.confirm_delete")}
                        </h3>
                        <p className="mt-2 text-sm text-slate-200">
                            Vault: <strong>&quot;{confirmDeleteVault.name}&quot;</strong>
                        </p>
                        <p className="mt-1 truncate font-mono text-xs text-slate-400">
                            {confirmDeleteVault.folder_path}
                        </p>
                        <label className="mt-3 flex cursor-pointer items-center gap-2 rounded-xl border border-slate-800 bg-slate-950 p-3 text-xs text-slate-300">
                            <input
                                type="checkbox"
                                checked={deleteVaultDisk}
                                onChange={(e) => setDeleteVaultDisk(e.target.checked)}
                            />
                            <span>Also delete physical files from disk</span>
                        </label>
                        <div className="mt-5 flex justify-end gap-2">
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
                                className="rounded-full bg-rose-600 px-5 py-2 text-sm font-semibold text-white hover:bg-rose-500 disabled:opacity-50"
                            >
                                {busy ? "..." : t(lang, "btn.confirm_delete")}
                            </button>
                        </div>
                    </div>
                </div>
            )}
        </AppLayout>
    );
}
