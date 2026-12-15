import React, { useEffect, useMemo, useState } from "react";
import { router } from "@inertiajs/react";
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
    X,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import {
    Category,
    MediaAsset,
    VaultFolder,
    formatBytes,
    formatDuration,
    getSessionDeleteEnabled,
    subscribeSessionDelete,
} from "../types";

interface VaultPageProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

export default function Vault({ vaults, assets, categories }: VaultPageProps) {
    const [selectedVaultId, setSelectedVaultId] = useState<number | "all">("all");
    const [selectedCategoryId, setSelectedCategoryId] = useState<number | "all">("all");
    const [formatFilter, setFormatFilter] = useState<"all" | "mp4" | "mp3">("all");
    const [search, setSearch] = useState("");
    const [previewAsset, setPreviewAsset] = useState<MediaAsset | null>(assets[0] ?? null);
    const [sessionDeleteEnabled, setSessionDeleteEnabledState] = useState<boolean>(
        getSessionDeleteEnabled()
    );
    const [bannerError, setBannerError] = useState<string | null>(null);
    const [bannerSuccess, setBannerSuccess] = useState<string | null>(null);

    // Folder creation/editing modal state
    const [folderModalOpen, setFolderModalOpen] = useState(false);
    const [editingVault, setEditingVault] = useState<VaultFolder | null>(null);
    const [vaultName, setVaultName] = useState("");
    const [vaultPath, setVaultPath] = useState("");
    const [vaultDesc, setVaultDesc] = useState("");

    // Asset rename/edit modal state
    const [editingAsset, setEditingAsset] = useState<MediaAsset | null>(null);
    const [assetTitle, setAssetTitle] = useState("");
    const [assetFileStem, setAssetFileStem] = useState("");
    const [assetVaultId, setAssetVaultId] = useState<number>(0);
    const [assetCategoryId, setAssetCategoryId] = useState<number | null>(null);

    // Delete confirmation modals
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
                    `${asset.title} ${asset.file_name} ${asset.vault_name} ${asset.category_name} ${asset.platform}`.toLowerCase();
                if (!hay.includes(q)) return false;
            }
            return true;
        });
    }, [assets, selectedVaultId, selectedCategoryId, formatFilter, search]);

    const openCreateFolder = () => {
        setEditingVault(null);
        setVaultName("");
        setVaultPath("");
        setVaultDesc("");
        setFolderModalOpen(true);
    };

    const openEditFolder = (vault: VaultFolder) => {
        setEditingVault(vault);
        setVaultName(vault.name);
        setVaultPath(vault.folder_path);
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
        setBannerError(null);
        try {
            const url = editingVault ? `/api/v1/vaults/${editingVault.id}` : "/api/v1/vaults";
            const method = editingVault ? "PUT" : "POST";
            const resp = await fetch(url, {
                method,
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    name: vaultName,
                    folder_path: vaultPath,
                    description: vaultDesc,
                }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                setBannerError(data.error || "Erro ao salvar pasta.");
            } else {
                setFolderModalOpen(false);
                setBannerSuccess("Pasta salva com sucesso!");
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
        setBannerError(null);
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
                setBannerError(data.error || "Erro ao atualizar asset.");
            } else {
                setEditingAsset(null);
                setBannerSuccess("Asset renomeado / atualizado com sucesso!");
                router.reload();
            }
        } finally {
            setBusy(false);
        }
    };

    const requestDeleteVault = (vault: VaultFolder) => {
        if (!sessionDeleteEnabled) {
            setBannerError(
                "Exclusão desativada nesta sessão. Ative em Configurações → 'Deletar itens nessa sessão?'."
            );
            return;
        }
        setBannerError(null);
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
                setBannerError(data.error || "Erro ao excluir pasta.");
            } else {
                if (selectedVaultId === confirmDeleteVault.id) setSelectedVaultId("all");
                setConfirmDeleteVault(null);
                setBannerSuccess("Pasta excluída com sucesso.");
                router.reload();
            }
        } finally {
            setBusy(false);
        }
    };

    const requestDeleteAsset = (asset: MediaAsset) => {
        if (!sessionDeleteEnabled) {
            setBannerError(
                "Exclusão desativada nesta sessão. Ative em Configurações → 'Deletar itens nessa sessão?'."
            );
            return;
        }
        setBannerError(null);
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
                setBannerSuccess("Asset excluído com sucesso.");
                router.reload();
            } else {
                const data = await resp.json().catch(() => ({}));
                setBannerError(data.error || "Erro ao excluir asset.");
            }
        } finally {
            setBusy(false);
        }
    };

    return (
        <AppLayout
            active="vault"
            title="Vault — Pastas & Assets"
            subtitle="Organize pastas locais em exports/, renomeie/mova vídeos via modal, classifique por categoria e assista com controle até 2x."
        >
            {bannerSuccess && (
                <div className="mb-4 rounded-xl border border-emerald-500/40 bg-emerald-500/10 px-4 py-3 text-sm text-emerald-200">
                    {bannerSuccess}
                </div>
            )}
            {bannerError && (
                <div className="mb-4 rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-sm text-rose-200">
                    {bannerError}
                </div>
            )}

            {/* Vault folders section */}
            <section className="mb-8">
                <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 className="text-base font-semibold text-white">
                            Pastas do PC ({vaults.length})
                        </h2>
                        <p className="text-xs text-slate-400">
                            Clique em uma pasta para filtrar ou gerencie diretórios locais em exports/.
                        </p>
                    </div>
                    <button
                        type="button"
                        onClick={openCreateFolder}
                        className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white shadow-md transition hover:bg-indigo-500"
                    >
                        <FolderPlus className="h-4 w-4" />
                        Criar Pasta (Vault)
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
                                Todas as Pastas
                            </span>
                            <span className="rounded-full bg-slate-800 px-2 py-0.5 text-xs text-slate-300">
                                {assets.length} itens
                            </span>
                        </div>
                        <div className="mt-3 flex items-center gap-1.5 text-xs text-slate-400">
                            <HardDrive className="h-3.5 w-3.5 text-indigo-400" />
                            <span>
                                {formatBytes(vaults.reduce((acc, v) => acc + v.size_bytes, 0))}{" "}
                                ocupados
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
                                    className="mt-1 truncate text-[11px] text-slate-500"
                                    title={vault.folder_path}
                                >
                                    {vault.folder_path}
                                </p>
                                <div
                                    className="mt-3 flex flex-wrap items-center justify-between gap-2 text-xs text-slate-300"
                                    onClick={(e) => e.stopPropagation()}
                                >
                                    <span>{vault.asset_count} itens</span>
                                    <div className="flex items-center gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => openEditFolder(vault)}
                                            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-xs font-medium text-slate-200 hover:bg-slate-800"
                                        >
                                            <Pencil className="h-3 w-3" />
                                            Editar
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
                                            Excluir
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
                    {/* Filters */}
                    <div className="flex flex-wrap items-center gap-3 rounded-2xl border border-slate-800 bg-slate-900/60 p-3">
                        <div className="relative min-w-[200px] flex-1">
                            <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-500" />
                            <input
                                type="text"
                                value={search}
                                onChange={(e) => setSearch(e.target.value)}
                                placeholder="Buscar por título, arquivo ou plataforma..."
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
                            <option value="all">Todas categorias</option>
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
                            <option value="mp4">.mp4 (Vídeo)</option>
                            <option value="mp3">.mp3 (Áudio)</option>
                        </select>
                    </div>

                    {/* Assets */}
                    {filteredAssets.length === 0 ? (
                        <div className="rounded-2xl border border-dashed border-slate-800 bg-slate-900/40 p-10 text-center text-slate-400">
                            Nenhum asset encontrado com os filtros atuais. Use as abas YouTube,
                            X.com, Reddit, Instagram, TikTok, Edit Video ou 60 seconds para adicionar
                            vídeos.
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
                                                        {asset.vault_name} · {asset.file_name} ·{" "}
                                                        <span className="uppercase text-indigo-300">
                                                            .{asset.format}
                                                        </span>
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
                                                        {asset.width > 0 && (
                                                            <span className="rounded-md bg-slate-800 px-2 py-0.5">
                                                                {asset.width}×{asset.height}
                                                            </span>
                                                        )}
                                                    </div>
                                                </div>
                                            </div>
                                        </div>

                                        {/* Explicit labeled buttons + Red Round Delete button */}
                                        <div className="mt-3 flex flex-wrap items-center gap-2 border-t border-slate-800/80 pt-3">
                                            <button
                                                type="button"
                                                onClick={() => setPreviewAsset(asset)}
                                                className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500"
                                            >
                                                <Play className="h-3.5 w-3.5" />
                                                Assistir
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => openEditAssetModal(asset)}
                                                className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-800"
                                            >
                                                <Pencil className="h-3.5 w-3.5" />
                                                Renomear / Editar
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
                                                Excluir
                                            </button>
                                        </div>
                                    </div>
                                );
                            })}
                        </div>
                    )}
                </div>

                {/* Sticky full video preview */}
                <div className="xl:col-span-5">
                    <div className="sticky top-24">
                        <MediaPreview asset={previewAsset} />
                    </div>
                </div>
            </div>

            {/* Modal 1: Create / Edit Vault */}
            {folderModalOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
                        <div className="mb-4 flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                {editingVault ? "Editar Pasta (Vault)" : "Criar Nova Pasta (Vault)"}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setFolderModalOpen(false)}
                                className="inline-flex items-center gap-1 rounded-lg px-2 py-1 text-xs text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-4 w-4" /> Fechar
                            </button>
                        </div>

                        <form onSubmit={submitFolder} className="space-y-4">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    Nome da Pasta *
                                </label>
                                <input
                                    type="text"
                                    required
                                    value={vaultName}
                                    onChange={(e) => setVaultName(e.target.value)}
                                    placeholder="Ex.: Memes WhatsApp, Cortes Reels..."
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    Caminho no PC (vazio cria automaticamente em exports/)
                                </label>
                                <input
                                    type="text"
                                    value={vaultPath}
                                    onChange={(e) => setVaultPath(e.target.value)}
                                    placeholder="C:\dev\vault\exports\MinhaPasta"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    Descrição
                                </label>
                                <input
                                    type="text"
                                    value={vaultDesc}
                                    onChange={(e) => setVaultDesc(e.target.value)}
                                    placeholder="Para que serve esta pasta..."
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>
                            <div className="flex justify-end gap-2 pt-2">
                                <button
                                    type="button"
                                    onClick={() => setFolderModalOpen(false)}
                                    className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                                >
                                    Cancelar
                                </button>
                                <button
                                    type="submit"
                                    disabled={busy}
                                    className="rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
                                >
                                    {busy ? "Salvando..." : "Salvar Pasta"}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            )}

            {/* Modal 2: Rename / Edit Asset */}
            {editingAsset && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
                        <div className="mb-4 flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                Renomear / Editar Asset
                            </h3>
                            <button
                                type="button"
                                onClick={() => setEditingAsset(null)}
                                className="inline-flex items-center gap-1 rounded-lg px-2 py-1 text-xs text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-4 w-4" /> Fechar
                            </button>
                        </div>

                        <form onSubmit={submitEditAsset} className="space-y-4">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-slate-300">
                                    Título do Asset *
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
                                    Renomear Arquivo no Disco (sem extensão .{editingAsset.format})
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
                                        Pasta (Vault)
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
                                        Categoria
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
                                        <option value="">Sem categoria</option>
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
                                    Cancelar
                                </button>
                                <button
                                    type="submit"
                                    disabled={busy}
                                    className="rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
                                >
                                    {busy ? "Salvando..." : "Salvar Alterações"}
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
                            Confirmar Exclusão do Asset
                        </h3>
                        <p className="mt-2 text-sm text-slate-200">
                            Tem certeza que deseja excluir{" "}
                            <strong>&quot;{confirmDeleteAsset.title}&quot;</strong> (
                            {confirmDeleteAsset.file_name}) do Vault e do disco?
                        </p>
                        <p className="mt-1 text-xs text-slate-400">
                            Esta ação remove o arquivo permanentemente e não pode ser desfeita.
                        </p>
                        <div className="mt-5 flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setConfirmDeleteAsset(null)}
                                className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                            >
                                Cancelar
                            </button>
                            <button
                                type="button"
                                disabled={busy}
                                onClick={executeDeleteAsset}
                                className="rounded-full bg-rose-600 px-5 py-2 text-sm font-semibold text-white hover:bg-rose-500 disabled:opacity-50"
                            >
                                {busy ? "Excluindo..." : "Confirmar Exclusão"}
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
                            Confirmar Exclusão da Pasta (Vault)
                        </h3>
                        <p className="mt-2 text-sm text-slate-200">
                            Tem certeza que deseja excluir a pasta{" "}
                            <strong>&quot;{confirmDeleteVault.name}&quot;</strong>?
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
                            <span>Apagar também os arquivos físicos desta pasta no disco</span>
                        </label>
                        <div className="mt-5 flex justify-end gap-2">
                            <button
                                type="button"
                                onClick={() => setConfirmDeleteVault(null)}
                                className="rounded-xl border border-slate-700 px-4 py-2 text-sm text-slate-300 hover:bg-slate-800"
                            >
                                Cancelar
                            </button>
                            <button
                                type="button"
                                disabled={busy}
                                onClick={executeDeleteVault}
                                className="rounded-full bg-rose-600 px-5 py-2 text-sm font-semibold text-white hover:bg-rose-500 disabled:opacity-50"
                            >
                                {busy ? "Excluindo..." : "Confirmar Exclusão"}
                            </button>
                        </div>
                    </div>
                </div>
            )}
        </AppLayout>
    );
}
