import React, { useState } from "react";
import { router } from "@inertiajs/react";
import { Download as DownloadIcon, Link2, Play, HardDrive, Clock } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import { Category, MediaAsset, VaultFolder, formatBytes, formatDuration } from "../types";

interface DownloadPageProps {
    platform: string;
    platform_label: string;
    placeholder: string;
    vaults: VaultFolder[];
    categories: Category[];
    recent_assets: MediaAsset[];
}

export default function Download({
    platform,
    platform_label,
    placeholder,
    vaults,
    categories,
    recent_assets,
}: DownloadPageProps) {
    const [url, setUrl] = useState("");
    const [customName, setCustomName] = useState("");
    const [format, setFormat] = useState<"mp4" | "mp3">("mp4");
    const [vaultId, setVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);
    const [downloading, setDownloading] = useState(false);
    const [statusMsg, setStatusMsg] = useState<string | null>(null);
    const [errorMsg, setErrorMsg] = useState<string | null>(null);
    const [previewAsset, setPreviewAsset] = useState<MediaAsset | null>(recent_assets[0] ?? null);

    const handleDownload = async (e: React.FormEvent) => {
        e.preventDefault();
        setDownloading(true);
        setErrorMsg(null);
        setStatusMsg("Consultando metadados e baixando via yt-dlp / youtube-dl...");

        try {
            const resp = await fetch("/api/v1/downloads", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    platform,
                    url,
                    custom_name: customName,
                    format,
                    vault_id: vaultId,
                    category_id: categoryId || null,
                }),
            });
            const data = await resp.json();
            if (!resp.ok) {
                setErrorMsg(data.error || "Falha ao baixar vídeo.");
                setStatusMsg(null);
            } else {
                setStatusMsg(`Download concluído: ${data.asset.file_name} (${formatBytes(data.asset.size_bytes)})`);
                setPreviewAsset(data.asset);
                setUrl("");
                setCustomName("");
                router.reload({ only: ["recent_assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            setErrorMsg("Erro de rede ao comunicar com o backend.");
            setStatusMsg(null);
        } finally {
            setDownloading(false);
        }
    };

    return (
        <AppLayout
            active={platform}
            title={`Download · ${platform_label}`}
            subtitle={`Baixe vídeos curtos do ${platform_label} em .mp4 ou .mp3 diretamente para a pasta escolhida (máx. 10 minutos).`}
        >
            <div className="grid gap-6 xl:grid-cols-12">
                <div className="space-y-6 xl:col-span-6">
                    <form
                        onSubmit={handleDownload}
                        className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-6 shadow-lg"
                    >
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                Link do {platform_label} *
                            </label>
                            <div className="relative">
                                <Link2 className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500" />
                                <input
                                    type="url"
                                    required
                                    value={url}
                                    onChange={(e) => setUrl(e.target.value)}
                                    placeholder={placeholder}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2.5 pr-4 pl-10 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>
                        </div>

                        <div className="grid gap-4 sm:grid-cols-2">
                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    Nome do Arquivo (opcional)
                                </label>
                                <input
                                    type="text"
                                    value={customName}
                                    onChange={(e) => setCustomName(e.target.value)}
                                    placeholder="Ex.: risada_chaves"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    Formato
                                </label>
                                <div className="grid grid-cols-2 gap-2">
                                    <button
                                        type="button"
                                        onClick={() => setFormat("mp4")}
                                        className={`rounded-xl border py-2.5 text-sm font-semibold transition ${
                                            format === "mp4"
                                                ? "border-indigo-500 bg-indigo-600 text-white"
                                                : "border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                                        }`}
                                    >
                                        .mp4 (Vídeo)
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setFormat("mp3")}
                                        className={`rounded-xl border py-2.5 text-sm font-semibold transition ${
                                            format === "mp3"
                                                ? "border-fuchsia-500 bg-fuchsia-600 text-white"
                                                : "border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                                        }`}
                                    >
                                        .mp3 (Áudio)
                                    </button>
                                </div>
                            </div>
                        </div>

                        <div className="grid gap-4 sm:grid-cols-2">
                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    Pasta de Destino (Vault)
                                </label>
                                <select
                                    value={vaultId}
                                    onChange={(e) => setVaultId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-sm text-white outline-none focus:border-indigo-500"
                                >
                                    {vaults.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            {v.name} ({formatBytes(v.size_bytes)})
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    Categoria
                                </label>
                                <select
                                    value={categoryId}
                                    onChange={(e) => setCategoryId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-sm text-white outline-none focus:border-indigo-500"
                                >
                                    {categories.map((cat) => (
                                        <option key={cat.id} value={cat.id}>
                                            {cat.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>

                        {statusMsg && (
                            <div className="rounded-xl border border-emerald-500/40 bg-emerald-500/10 px-4 py-3 text-sm text-emerald-200">
                                {statusMsg}
                            </div>
                        )}
                        {errorMsg && (
                            <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-sm text-rose-200">
                                {errorMsg}
                            </div>
                        )}

                        <button
                            type="submit"
                            disabled={downloading || vaults.length === 0}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-3 text-sm font-semibold text-white shadow-lg transition hover:bg-indigo-500 disabled:opacity-50"
                        >
                            <DownloadIcon className="h-4 w-4" />
                            {downloading
                                ? "Baixando mídia..."
                                : `Baixar do ${platform_label} (.${format})`}
                        </button>
                    </form>

                    {/* Recent downloads for this platform */}
                    <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5">
                        <h3 className="mb-3 text-sm font-semibold text-white">
                            Últimos downloads do {platform_label} ({recent_assets.length})
                        </h3>
                        {recent_assets.length === 0 ? (
                            <p className="text-xs text-slate-500">
                                Nenhum download realizado nesta plataforma ainda.
                            </p>
                        ) : (
                            <div className="space-y-2">
                                {recent_assets.map((item) => (
                                    <button
                                        key={item.id}
                                        type="button"
                                        onClick={() => setPreviewAsset(item)}
                                        className={`flex w-full items-center justify-between gap-3 rounded-xl border px-3 py-2.5 text-left transition ${
                                            previewAsset?.id === item.id
                                                ? "border-indigo-500 bg-indigo-950/40"
                                                : "border-slate-800 bg-slate-950/60 hover:border-slate-700"
                                        }`}
                                    >
                                        <div className="min-w-0">
                                            <div className="truncate text-sm font-medium text-white">
                                                {item.title}
                                            </div>
                                            <div className="mt-0.5 flex items-center gap-2 text-xs text-slate-400">
                                                <span>{item.vault_name}</span>
                                                <span>·</span>
                                                <span className="inline-flex items-center gap-1">
                                                    <Clock className="h-3 w-3" />
                                                    {formatDuration(item.duration_secs)}
                                                </span>
                                                <span>·</span>
                                                <span className="inline-flex items-center gap-1">
                                                    <HardDrive className="h-3 w-3" />
                                                    {formatBytes(item.size_bytes)}
                                                </span>
                                            </div>
                                        </div>
                                        <span className="inline-flex shrink-0 items-center gap-1 rounded-lg bg-indigo-600/20 px-2.5 py-1 text-xs font-semibold text-indigo-300">
                                            <Play className="h-3 w-3" />
                                            Ver
                                        </span>
                                    </button>
                                ))}
                            </div>
                        )}
                    </div>
                </div>

                {/* Full Preview */}
                <div className="xl:col-span-6">
                    <div className="sticky top-24">
                        <MediaPreview asset={previewAsset} />
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
