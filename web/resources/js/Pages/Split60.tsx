import React, { useMemo, useState } from "react";
import { router } from "@inertiajs/react";
import { Timer, Upload, Sparkles, Play, HardDrive, Clock } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import { Category, MediaAsset, VaultFolder, formatBytes, formatDuration } from "../types";

interface Split60Props {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

export default function Split60({ vaults, assets, categories }: Split60Props) {
    const eligibleVaultVideos = useMemo(
        () => assets.filter((a) => a.format.toLowerCase() === "mp4"),
        [assets]
    );

    const [sourceMode, setSourceMode] = useState<"upload" | "vault">("upload");
    const [selectedAssetId, setSelectedAssetId] = useState<number>(
        eligibleVaultVideos[0]?.id ?? 0
    );
    const [uploadedFile, setUploadedFile] = useState<File | null>(null);
    const [localPreviewUrl, setLocalPreviewUrl] = useState<string | null>(null);
    const [localDuration, setLocalDuration] = useState(0);
    const [localDims, setLocalDims] = useState({ width: 0, height: 0 });

    const [baseName, setBaseName] = useState("");
    const [targetVaultId, setTargetVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);

    const [splitting, setSplitting] = useState(false);
    const [errorMsg, setErrorMsg] = useState<string | null>(null);
    const [generatedClips, setGeneratedClips] = useState<MediaAsset[]>([]);
    const [activeClip, setActiveClip] = useState<MediaAsset | null>(null);

    const selectedAsset = useMemo(
        () => eligibleVaultVideos.find((a) => a.id === selectedAssetId) ?? null,
        [eligibleVaultVideos, selectedAssetId]
    );

    const activeDuration =
        sourceMode === "upload" ? localDuration : selectedAsset?.duration_secs ?? 0;

    const plannedParts = useMemo(() => {
        if (activeDuration <= 60 || activeDuration > 600) return [];
        const parts: { index: number; start: number; end: number; dur: number }[] = [];
        let cursor = 0;
        let idx = 1;
        while (cursor < activeDuration - 0.05) {
            const end = Math.min(cursor + 60, activeDuration);
            parts.push({ index: idx++, start: cursor, end, dur: end - cursor });
            cursor = end;
        }
        return parts;
    }, [activeDuration]);

    const handleFileChange = (file: File | null) => {
        if (localPreviewUrl) URL.revokeObjectURL(localPreviewUrl);
        setUploadedFile(file);
        setGeneratedClips([]);
        setActiveClip(null);
        setErrorMsg(null);
        if (file) {
            setLocalPreviewUrl(URL.createObjectURL(file));
            setBaseName(file.name.replace(/\.[^.]+$/, ""));
        } else {
            setLocalPreviewUrl(null);
            setLocalDuration(0);
        }
    };

    const handleSplit = async (e: React.FormEvent) => {
        e.preventDefault();
        setSplitting(true);
        setErrorMsg(null);
        setGeneratedClips([]);

        try {
            let resp: Response;
            if (sourceMode === "upload") {
                if (!uploadedFile) {
                    setErrorMsg("Faça upload de um vídeo com mais de 1 minuto (máx. 10 min).");
                    setSplitting(false);
                    return;
                }
                const form = new FormData();
                form.append("video", uploadedFile);
                form.append("base_name", baseName);
                form.append("vault_id", String(targetVaultId));
                if (categoryId) form.append("category_id", String(categoryId));
                resp = await fetch("/api/v1/split-60s/upload", {
                    method: "POST",
                    body: form,
                });
            } else {
                if (!selectedAsset) {
                    setErrorMsg("Selecione um vídeo do Vault.");
                    setSplitting(false);
                    return;
                }
                resp = await fetch("/api/v1/split-60s", {
                    method: "POST",
                    headers: { "Content-Type": "application/json" },
                    body: JSON.stringify({
                        asset_id: selectedAsset.id,
                        base_name: baseName || selectedAsset.title,
                        vault_id: targetVaultId,
                        category_id: categoryId || null,
                    }),
                });
            }

            const data = await resp.json();
            if (!resp.ok) {
                setErrorMsg(data.error || "Erro ao gerar cortes de 60 segundos.");
            } else {
                const clips: MediaAsset[] = data.assets || [];
                setGeneratedClips(clips);
                setActiveClip(clips[0] ?? null);
                router.reload({ only: ["assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            setErrorMsg("Erro de rede ao dividir vídeo.");
        } finally {
            setSplitting(false);
        }
    };

    return (
        <AppLayout
            active="split60"
            title="60 seconds — Corte Automático para Reels"
            subtitle="Envie um vídeo entre 1 e 10 minutos e clique em 1 botão para cortar automaticamente em blocos de 60 segundos."
        >
            <div className="grid gap-6 xl:grid-cols-12">
                <form
                    onSubmit={handleSplit}
                    className="space-y-5 rounded-2xl border border-slate-800 bg-slate-900/70 p-6 xl:col-span-6"
                >
                    <div className="grid grid-cols-2 gap-2">
                        <button
                            type="button"
                            onClick={() => setSourceMode("upload")}
                            className={`inline-flex items-center justify-center gap-2 rounded-xl border py-2.5 text-sm font-semibold transition ${
                                sourceMode === "upload"
                                    ? "border-indigo-500 bg-indigo-600 text-white"
                                    : "border-slate-700 bg-slate-950 text-slate-300"
                            }`}
                        >
                            <Upload className="h-4 w-4" />
                            Upload de Vídeo
                        </button>
                        <button
                            type="button"
                            onClick={() => setSourceMode("vault")}
                            className={`rounded-xl border py-2.5 text-sm font-semibold transition ${
                                sourceMode === "vault"
                                    ? "border-indigo-500 bg-indigo-600 text-white"
                                    : "border-slate-700 bg-slate-950 text-slate-300"
                            }`}
                        >
                            Usar Vídeo do Vault
                        </button>
                    </div>

                    {sourceMode === "upload" ? (
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase text-slate-400">
                                Vídeo (&gt; 1 min e &lt;= 10 min)
                            </label>
                            <input
                                type="file"
                                accept="video/*"
                                onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
                                className="block w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-200 file:mr-4 file:rounded-lg file:border-0 file:bg-indigo-600 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-white"
                            />
                        </div>
                    ) : (
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase text-slate-400">
                                Vídeo do Vault
                            </label>
                            <select
                                value={selectedAssetId}
                                onChange={(e) => {
                                    setSelectedAssetId(Number(e.target.value));
                                    setGeneratedClips([]);
                                }}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-sm text-white"
                            >
                                {eligibleVaultVideos.length === 0 && (
                                    <option value={0}>Nenhum vídeo .mp4 no Vault ainda</option>
                                )}
                                {eligibleVaultVideos.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.title} ({formatDuration(a.duration_secs)} · {formatBytes(a.size_bytes)})
                                    </option>
                                ))}
                            </select>
                        </div>
                    )}

                    {/* Preview of planned chunks */}
                    {activeDuration > 600 && (
                        <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-3 text-xs text-rose-200">
                            Este vídeo tem {formatDuration(activeDuration)} e ultrapassa o limite máximo
                            de 10 minutos (10:00).
                        </div>
                    )}
                    {activeDuration > 0 && activeDuration <= 60 && (
                        <div className="rounded-xl border border-amber-500/40 bg-amber-500/10 p-3 text-xs text-amber-200">
                            Este vídeo tem {formatDuration(activeDuration)} (até 1 minuto). Para cortar
                            em blocos de 60 segundos, escolha um vídeo com mais de 1 minuto.
                        </div>
                    )}
                    {plannedParts.length > 0 && (
                        <div className="rounded-xl border border-indigo-500/30 bg-indigo-950/30 p-4">
                            <div className="mb-2 flex items-center gap-2 text-xs font-semibold text-indigo-300">
                                <Sparkles className="h-4 w-4" />
                                Serão gerados automaticamente {plannedParts.length} vídeos:
                            </div>
                            <div className="flex flex-wrap gap-2">
                                {plannedParts.map((part) => (
                                    <span
                                        key={part.index}
                                        className="rounded-lg border border-indigo-500/40 bg-slate-950/80 px-2.5 py-1 text-xs text-slate-200"
                                    >
                                        Parte {part.index}: {formatDuration(part.start)} →{" "}
                                        {formatDuration(part.end)} ({Math.round(part.dur)}s)
                                    </span>
                                ))}
                            </div>
                        </div>
                    )}

                    <div className="grid gap-3 sm:grid-cols-3">
                        <div>
                            <label className="mb-1 block text-xs text-slate-400">Nome base</label>
                            <input
                                type="text"
                                value={baseName}
                                onChange={(e) => setBaseName(e.target.value)}
                                placeholder="reels_clip"
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                            />
                        </div>
                        <div>
                            <label className="mb-1 block text-xs text-slate-400">Pasta (Vault)</label>
                            <select
                                value={targetVaultId}
                                onChange={(e) => setTargetVaultId(Number(e.target.value))}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                            >
                                {vaults.map((v) => (
                                    <option key={v.id} value={v.id}>
                                        {v.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div>
                            <label className="mb-1 block text-xs text-slate-400">Categoria</label>
                            <select
                                value={categoryId}
                                onChange={(e) => setCategoryId(Number(e.target.value))}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
                            >
                                {categories.map((cat) => (
                                    <option key={cat.id} value={cat.id}>
                                        {cat.name}
                                    </option>
                                ))}
                            </select>
                        </div>
                    </div>

                    {errorMsg && (
                        <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-sm text-rose-200">
                            {errorMsg}
                        </div>
                    )}

                    <button
                        type="submit"
                        disabled={splitting || activeDuration > 600}
                        className="flex w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-r from-indigo-600 to-fuchsia-600 px-4 py-3.5 text-sm font-bold text-white shadow-lg transition hover:from-indigo-500 hover:to-fuchsia-500 disabled:opacity-50"
                    >
                        <Timer className="h-4 w-4" />
                        {splitting
                            ? "Cortando vídeo em blocos de 60 segundos..."
                            : "Cortar Automaticamente em Partes de 60s (1 Clique)"}
                    </button>

                    {generatedClips.length > 0 && (
                        <div className="space-y-2 rounded-xl border border-emerald-500/30 bg-emerald-950/20 p-4">
                            <div className="text-xs font-semibold text-emerald-300">
                                {generatedClips.length} partes salvas no Vault! Clique para assistir:
                            </div>
                            {generatedClips.map((clip) => (
                                <button
                                    key={clip.id}
                                    type="button"
                                    onClick={() => setActiveClip(clip)}
                                    className={`flex w-full items-center justify-between rounded-xl border px-3 py-2 text-left text-xs transition ${
                                        activeClip?.id === clip.id
                                            ? "border-indigo-500 bg-indigo-950/40"
                                            : "border-slate-800 bg-slate-950/70"
                                    }`}
                                >
                                    <span className="truncate font-semibold text-white">
                                        {clip.file_name}
                                    </span>
                                    <span className="flex shrink-0 items-center gap-2 text-slate-300">
                                        <Clock className="h-3 w-3" />
                                        {formatDuration(clip.duration_secs)}
                                        <HardDrive className="h-3 w-3" />
                                        {formatBytes(clip.size_bytes)}
                                        <Play className="h-3.5 w-3.5 text-indigo-400" />
                                    </span>
                                </button>
                            ))}
                        </div>
                    )}
                </form>

                {/* Preview column */}
                <div className="xl:col-span-6">
                    <div className="sticky top-24">
                        {activeClip ? (
                            <MediaPreview asset={activeClip} />
                        ) : (
                            <MediaPreview
                                asset={sourceMode === "vault" ? selectedAsset : null}
                                localUrl={sourceMode === "upload" ? localPreviewUrl : null}
                                localName={uploadedFile?.name}
                                localSizeBytes={uploadedFile?.size}
                                localDuration={localDuration}
                                localWidth={localDims.width}
                                localHeight={localDims.height}
                                onMetadataLoaded={(meta) => {
                                    setLocalDuration(meta.duration);
                                    setLocalDims({ width: meta.width, height: meta.height });
                                }}
                            />
                        )}
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
