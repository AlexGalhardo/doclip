import React, { useMemo, useState } from "react";
import { router } from "@inertiajs/react";
import {
    FolderPlus,
    Folder,
    Pencil,
    Trash2,
    Search,
    Play,
    ArrowRightLeft,
    HardDrive,
    Clock,
    Film,
    Music,
    X,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import { Category, MediaAsset, VaultFolder, formatBytes, formatDuration } from "../types";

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

    // Folder creation/editing modal state
    const [folderModalOpen, setFolderModalOpen] = useState(false);
    const [editingVault, setEditingVault] = useState<VaultFolder | null>(null);
    const [vaultName, setVaultName] = useState("");
    const [vaultPath, setVaultPath] = useState("");
    const [vaultDesc, setVaultDesc] = useState("");
    const [busy, setBusy] = useState(false);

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
                    folder_path: vaultPath,
                    description: vaultDesc,
                }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                alert(data.error || "Erro ao salvar pasta.");
            } else {
                setFolderModalOpen(false);
                router.reload();
            }
        } finally {
            setBusy(false);
        }
    };

    const deleteVault = async (vault: VaultFolder) => {
        if (!confirm(`Excluir a pasta "${vault.name}" do MemeVault?`)) return;
        const removeDisk = confirm(
            `Deseja também apagar os arquivos físicos de "${vault.folder_path}" do disco?\n\nOK = apagar também no disco\nCancelar = remover apenas do MemeVault`
        );
        const resp = await fetch(`/api/v1/vaults/${vault.id}?delete_disk=${removeDisk ? "1" : "0"}`, {
            method: "DELETE",
        });
        if (!resp.ok) {
            const data = await resp.json().catch(() => ({}));
            alert(data.error || "Erro ao excluir pasta.");
        } else {
            if (selectedVaultId === vault.id) setSelectedVaultId("all");
            router.reload();
        }
    };

    const moveAsset = async (assetId: number, targetVaultId: number) => {
        const resp = await fetch(`/api/v1/assets/${assetId}/move`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ target_vault_id: targetVaultId }),
        });
        if (!resp.ok) {
            const data = await resp.json().catch(() => ({}));
            alert(data.error || "Erro ao mover asset.");
        } else {
            router.reload();
        }
    };

    const updateAssetCategory = async (asset: MediaAsset, categoryId: number | null) => {
        const resp = await fetch(`/api/v1/assets/${asset.id}`, {
            method: "PUT",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ title: asset.title, category_id: categoryId }),
        });
        if (resp.ok) {
            router.reload();
        }
    };

    const deleteAsset = async (asset: MediaAsset) => {
        if (!confirm(`Excluir "${asset.title}" do vault e do disco?`)) return;
        const resp = await fetch(`/api/v1/assets/${asset.id}`, { method: "DELETE" });
        if (resp.ok) {
            if (previewAsset?.id === asset.id) setPreviewAsset(null);
            router.reload();
        }
    };

    return (
        <AppLayout
            active="vault"
            title="Vault — Pastas & Assets"
            subtitle="Organize pastas locais do PC, mova vídeos entre vaults, classifique por categoria e assista aos previews completos."
        >
            {/* Vault folders section */}
            <section className="mb-8">
                <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 className="text-base font-semibold text-white">
                            Pastas do PC ({vaults.length})
                        </h2>
                        <p className="text-xs text-slate-400">
                            Clique em uma pasta para filtrar ou gerencie diretórios locais.
                        </p>
                    </div>
                    <button
                        type="button"
                        onClick={openCreateFolder}
                        className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-4 py-2 text-sm font-semibold text-white shadow-md transition hover:bg-indigo-500"
                    >
                        <FolderPlus className="h-4 w-4" />
                        Nova Pasta (Vault)
                    </button>
                </div>

                <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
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
                                {formatBytes(vaults.reduce((acc, v) => acc + v.size_bytes, 0))} ocupados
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
                                    <div
                                        className="flex shrink-0 items-center gap-1"
                                        onClick={(e) => e.stopPropagation()}
                                    >
                                        <button
                                            type="button"
                                            title="Editar pasta"
                                            onClick={() => openEditFolder(vault)}
                                            className="rounded-lg p-1 text-slate-400 hover:bg-slate-800 hover:text-white"
                                        >
                                            <Pencil className="h-3.5 w-3.5" />
                                        </button>
                                        <button
                                            type="button"
                                            title="Excluir pasta"
                                            onClick={() => deleteVault(vault)}
                                            className="rounded-lg p-1 text-slate-400 hover:bg-rose-500/20 hover:text-rose-300"
                                        >
                                            <Trash2 className="h-3.5 w-3.5" />
                                        </button>
                                    </div>
                                </div>
                                <p
                                    className="mt-1 truncate text-[11px] text-slate-500"
                                    title={vault.folder_path}
                                >
                                    {vault.folder_path}
                                </p>
                                <div className="mt-3 flex items-center justify-between text-xs text-slate-300">
                                    <span>{vault.asset_count} vídeos/áudios</span>
                                    <span className="inline-flex items-center gap-1 font-semibold text-indigo-300">
                                        <HardDrive className="h-3.5 w-3.5" />
                                        {formatBytes(vault.size_bytes)}
                                    </span>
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
                            Nenhum asset encontrado com os filtros atuais. Use as abas YouTube, X.com,
                            Reddit, Instagram, TikTok, Edit Video ou 60 seconds para adicionar vídeos.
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
                                                    className="relative flex h-16 w-24 shrink-0 items-center justify-center overflow-hidden rounded-xl bg-slate-950 border border-slate-800"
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
                                                    <button
                                                        type="button"
                                                        onClick={() => setPreviewAsset(asset)}
                                                        className="block truncate text-left text-sm font-semibold text-white hover:text-indigo-300"
                                                    >
                                                        {asset.title}
                                                    </button>
                                                    <div className="mt-0.5 truncate text-xs text-slate-400">
                                                        {asset.file_name} ·{" "}
                                                        <span className="uppercase text-indigo-300">
                                                            .{asset.format}
                                                        </span>{" "}
                                                        · {asset.platform}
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

                                            <div className="flex flex-wrap items-center gap-2">
                                                <button
                                                    type="button"
                                                    onClick={() => setPreviewAsset(asset)}
                                                    className="inline-flex items-center gap-1 rounded-lg bg-indigo-600/20 px-2.5 py-1.5 text-xs font-semibold text-indigo-300 hover:bg-indigo-600 hover:text-white"
                                                >
                                                    <Play className="h-3.5 w-3.5" />
                                                    Assistir
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => deleteAsset(asset)}
                                                    className="rounded-lg bg-rose-500/15 p-1.5 text-rose-300 hover:bg-rose-500 hover:text-white"
                                                    title="Excluir asset"
                                                >
                                                    <Trash2 className="h-3.5 w-3.5" />
                                                </button>
                                            </div>
                                        </div>

                                        {/* Quick move folder & category */}
                                        <div className="mt-3 flex flex-wrap items-center gap-2 border-t border-slate-800/80 pt-3 text-xs">
                                            <label className="inline-flex items-center gap-1.5 text-slate-400">
                                                <ArrowRightLeft className="h-3.5 w-3.5 text-indigo-400" />
                                                <span>Mover pasta:</span>
                                                <select
                                                    value={asset.vault_id}
                                                    onChange={(e) =>
                                                        moveAsset(asset.id, Number(e.target.value))
                                                    }
                                                    className="rounded-lg border border-slate-700 bg-slate-950 px-2 py-1 text-xs text-slate-200"
                                                >
                                                    {vaults.map((v) => (
                                                        <option key={v.id} value={v.id}>
                                                            {v.name}
                                                        </option>
                                                    ))}
                                                </select>
                                            </label>

                                            <label className="inline-flex items-center gap-1.5 text-slate-400">
                                                <span>Categoria:</span>
                                                <select
                                                    value={asset.category_id ?? ""}
                                                    onChange={(e) =>
                                                        updateAssetCategory(
                                                            asset,
                                                            e.target.value
                                                                ? Number(e.target.value)
                                                                : null
                                                        )
                                                    }
                                                    className="rounded-lg border border-slate-700 bg-slate-950 px-2 py-1 text-xs text-slate-200"
                                                >
                                                    <option value="">Sem categoria</option>
                                                    {categories.map((cat) => (
                                                        <option key={cat.id} value={cat.id}>
                                                            {cat.name}
                                                        </option>
                                                    ))}
                                                </select>
                                            </label>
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

            {/* Create / Edit Vault Modal */}
            {folderModalOpen && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
                    <div className="w-full max-w-lg rounded-2xl border border-slate-800 bg-slate-900 p-6 shadow-2xl">
                        <div className="mb-4 flex items-center justify-between">
                            <h3 className="text-lg font-bold text-white">
                                {editingVault ? "Editar Pasta (Vault)" : "Nova Pasta (Vault)"}
                            </h3>
                            <button
                                type="button"
                                onClick={() => setFolderModalOpen(false)}
                                className="rounded-lg p-1 text-slate-400 hover:bg-slate-800"
                            >
                                <X className="h-5 w-5" />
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
                                    Caminho no PC (opcional — vazio cria automaticamente em Vídeos/MemeVault)
                                </label>
                                <input
                                    type="text"
                                    value={vaultPath}
                                    onChange={(e) => setVaultPath(e.target.value)}
                                    placeholder="C:\Users\...\Videos\MemeVault\MinhaPasta"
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
        </AppLayout>
    );
}
