import React, { useMemo, useState } from "react";
import { router } from "@inertiajs/react";
import { Scissors, Upload, Crop, CheckCircle2 } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import { Category, MediaAsset, VaultFolder, formatBytes, formatDuration } from "../types";

interface EditVideoProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

export default function EditVideo({ vaults, assets, categories }: EditVideoProps) {
    const videoAssets = useMemo(
        () => assets.filter((a) => a.format.toLowerCase() === "mp4"),
        [assets]
    );

    const [sourceMode, setSourceMode] = useState<"vault" | "upload">("vault");
    const [selectedAssetId, setSelectedAssetId] = useState<number>(videoAssets[0]?.id ?? 0);
    const [uploadedFile, setUploadedFile] = useState<File | null>(null);
    const [localPreviewUrl, setLocalPreviewUrl] = useState<string | null>(null);
    const [localMeta, setLocalMeta] = useState({ duration: 0, width: 0, height: 0 });

    const [startTime, setStartTime] = useState("00:00");
    const [endTime, setEndTime] = useState("");
    const [enableCrop, setEnableCrop] = useState(false);
    const [cropX, setCropX] = useState(0);
    const [cropY, setCropY] = useState(0);
    const [cropW, setCropW] = useState(720);
    const [cropH, setCropH] = useState(1280);

    const [outputName, setOutputName] = useState("");
    const [targetVaultId, setTargetVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);

    const [processing, setProcessing] = useState(false);
    const [errorMsg, setErrorMsg] = useState<string | null>(null);
    const [resultAsset, setResultAsset] = useState<MediaAsset | null>(null);

    const selectedAsset = useMemo(
        () => videoAssets.find((a) => a.id === selectedAssetId) ?? null,
        [videoAssets, selectedAssetId]
    );

    const activeWidth = sourceMode === "upload" ? localMeta.width : selectedAsset?.width ?? 0;
    const activeHeight = sourceMode === "upload" ? localMeta.height : selectedAsset?.height ?? 0;

    const applyPreset = (ratioW: number, ratioH: number) => {
        if (activeWidth <= 0 || activeHeight <= 0) return;
        let w = activeWidth;
        let h = Math.floor((w * ratioH) / ratioW);
        if (h > activeHeight) {
            h = activeHeight;
            w = Math.floor((h * ratioW) / ratioH);
        }
        w = w - (w % 2);
        h = h - (h % 2);
        setEnableCrop(true);
        setCropW(Math.max(16, w));
        setCropH(Math.max(16, h));
        setCropX(Math.floor((activeWidth - w) / 2));
        setCropY(Math.floor((activeHeight - h) / 2));
    };

    const handleFileChange = (file: File | null) => {
        if (localPreviewUrl) URL.revokeObjectURL(localPreviewUrl);
        setUploadedFile(file);
        setResultAsset(null);
        if (file) {
            setLocalPreviewUrl(URL.createObjectURL(file));
            if (!outputName) {
                setOutputName(file.name.replace(/\.[^.]+$/, "") + "_edit");
            }
        } else {
            setLocalPreviewUrl(null);
        }
    };

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setProcessing(true);
        setErrorMsg(null);

        try {
            let resp: Response;
            if (sourceMode === "upload") {
                if (!uploadedFile) {
                    setErrorMsg("Selecione um arquivo de vídeo para editar.");
                    setProcessing(false);
                    return;
                }
                const form = new FormData();
                form.append("video", uploadedFile);
                form.append("start_time", startTime);
                form.append("end_time", endTime);
                form.append("enable_crop", enableCrop ? "1" : "0");
                form.append("crop_x", String(cropX));
                form.append("crop_y", String(cropY));
                form.append("crop_w", String(cropW));
                form.append("crop_h", String(cropH));
                form.append("output_name", outputName);
                form.append("vault_id", String(targetVaultId));
                if (categoryId) form.append("category_id", String(categoryId));
                resp = await fetch("/api/v1/edit-video/upload", {
                    method: "POST",
                    body: form,
                });
            } else {
                if (!selectedAsset) {
                    setErrorMsg("Selecione um vídeo do Vault.");
                    setProcessing(false);
                    return;
                }
                resp = await fetch("/api/v1/edit-video", {
                    method: "POST",
                    headers: { "Content-Type": "application/json" },
                    body: JSON.stringify({
                        asset_id: selectedAsset.id,
                        start_time: startTime,
                        end_time: endTime,
                        enable_crop: enableCrop,
                        crop_x: cropX,
                        crop_y: cropY,
                        crop_w: cropW,
                        crop_h: cropH,
                        output_name: outputName,
                        vault_id: targetVaultId,
                        category_id: categoryId || null,
                    }),
                });
            }

            const data = await resp.json();
            if (!resp.ok) {
                setErrorMsg(data.error || "Erro ao processar edição de vídeo.");
            } else {
                setResultAsset(data.asset);
                router.reload({ only: ["assets", "vaults", "total_size_bytes"] });
            }
        } catch {
            setErrorMsg("Erro de rede ao editar vídeo.");
        } finally {
            setProcessing(false);
        }
    };

    return (
        <AppLayout
            active="edit"
            title="Edit Video — Corte (Trim) & Crop"
            subtitle="Escolha um vídeo do Vault ou faça upload local (máx. 10 min), corte de tempo X até Y e recorte dimensões (x, y, largura, altura)."
        >
            <div className="grid gap-6 xl:grid-cols-12">
                <form
                    onSubmit={handleSubmit}
                    className="space-y-5 rounded-2xl border border-slate-800 bg-slate-900/70 p-6 xl:col-span-6"
                >
                    {/* Source toggle */}
                    <div className="grid grid-cols-2 gap-2">
                        <button
                            type="button"
                            onClick={() => setSourceMode("vault")}
                            className={`rounded-xl border py-2.5 text-sm font-semibold transition ${
                                sourceMode === "vault"
                                    ? "border-indigo-500 bg-indigo-600 text-white"
                                    : "border-slate-700 bg-slate-950 text-slate-300"
                            }`}
                        >
                            Escolher do Vault
                        </button>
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
                            Upload Local
                        </button>
                    </div>

                    {sourceMode === "vault" ? (
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase text-slate-400">
                                Vídeo do Vault
                            </label>
                            <select
                                value={selectedAssetId}
                                onChange={(e) => {
                                    setSelectedAssetId(Number(e.target.value));
                                    setResultAsset(null);
                                }}
                                className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-sm text-white"
                            >
                                {videoAssets.length === 0 && (
                                    <option value={0}>Nenhum vídeo .mp4 no Vault ainda</option>
                                )}
                                {videoAssets.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.title} [{formatDuration(a.duration_secs)} · {formatBytes(a.size_bytes)}]
                                    </option>
                                ))}
                            </select>
                        </div>
                    ) : (
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase text-slate-400">
                                Arquivo de Vídeo (.mp4, .mov, .webm — máx. 10 min)
                            </label>
                            <input
                                type="file"
                                accept="video/*"
                                onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
                                className="block w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-200 file:mr-4 file:rounded-lg file:border-0 file:bg-indigo-600 file:px-3 file:py-1.5 file:text-xs file:font-semibold file:text-white"
                            />
                        </div>
                    )}

                    {/* Trim range */}
                    <div className="rounded-xl border border-slate-800 bg-slate-950/60 p-4">
                        <div className="mb-3 flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-indigo-300">
                            <Scissors className="h-4 w-4" />
                            Corte de Tempo (Trim — MM:SS ou segundos)
                        </div>
                        <div className="grid gap-3 sm:grid-cols-2">
                            <div>
                                <label className="mb-1 block text-xs text-slate-400">Início (X)</label>
                                <input
                                    type="text"
                                    value={startTime}
                                    onChange={(e) => setStartTime(e.target.value)}
                                    placeholder="00:00"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400">
                                    Fim (Y) — vazio usa fim do vídeo
                                </label>
                                <input
                                    type="text"
                                    value={endTime}
                                    onChange={(e) => setEndTime(e.target.value)}
                                    placeholder="00:30"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-white"
                                />
                            </div>
                        </div>
                    </div>

                    {/* Crop dimensions */}
                    <div className="rounded-xl border border-slate-800 bg-slate-950/60 p-4">
                        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                            <label className="inline-flex cursor-pointer items-center gap-2 text-xs font-semibold uppercase tracking-wider text-amber-300">
                                <input
                                    type="checkbox"
                                    checked={enableCrop}
                                    onChange={(e) => setEnableCrop(e.target.checked)}
                                    className="h-4 w-4 rounded border-slate-600 accent-amber-500"
                                />
                                <Crop className="h-4 w-4" />
                                Ativar Crop de Dimensões (X, Y, Largura, Altura)
                            </label>
                            <div className="flex items-center gap-1.5">
                                <button
                                    type="button"
                                    onClick={() => applyPreset(9, 16)}
                                    className="rounded-lg bg-slate-800 px-2 py-1 text-[11px] font-semibold text-slate-200 hover:bg-indigo-600"
                                >
                                    9:16 Reels
                                </button>
                                <button
                                    type="button"
                                    onClick={() => applyPreset(1, 1)}
                                    className="rounded-lg bg-slate-800 px-2 py-1 text-[11px] font-semibold text-slate-200 hover:bg-indigo-600"
                                >
                                    1:1
                                </button>
                                <button
                                    type="button"
                                    onClick={() => applyPreset(16, 9)}
                                    className="rounded-lg bg-slate-800 px-2 py-1 text-[11px] font-semibold text-slate-200 hover:bg-indigo-600"
                                >
                                    16:9
                                </button>
                            </div>
                        </div>

                        {enableCrop && (
                            <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400">X (px)</label>
                                    <input
                                        type="number"
                                        min={0}
                                        value={cropX}
                                        onChange={(e) => setCropX(Number(e.target.value))}
                                        className="w-full rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-sm text-white"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400">Y (px)</label>
                                    <input
                                        type="number"
                                        min={0}
                                        value={cropY}
                                        onChange={(e) => setCropY(Number(e.target.value))}
                                        className="w-full rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-sm text-white"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400">Largura</label>
                                    <input
                                        type="number"
                                        min={16}
                                        value={cropW}
                                        onChange={(e) => setCropW(Number(e.target.value))}
                                        className="w-full rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-sm text-white"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400">Altura</label>
                                    <input
                                        type="number"
                                        min={16}
                                        value={cropH}
                                        onChange={(e) => setCropH(Number(e.target.value))}
                                        className="w-full rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-sm text-white"
                                    />
                                </div>
                            </div>
                        )}
                    </div>

                    {/* Destination */}
                    <div className="grid gap-3 sm:grid-cols-3">
                        <div>
                            <label className="mb-1 block text-xs text-slate-400">Nome do arquivo</label>
                            <input
                                type="text"
                                value={outputName}
                                onChange={(e) => setOutputName(e.target.value)}
                                placeholder="meu_corte"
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
                        disabled={processing}
                        className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-3 text-sm font-semibold text-white shadow-lg transition hover:bg-indigo-500 disabled:opacity-50"
                    >
                        <Scissors className="h-4 w-4" />
                        {processing ? "Renderizando com FFmpeg..." : "Aplicar Corte & Salvar no Vault"}
                    </button>
                </form>

                {/* Preview column */}
                <div className="space-y-4 xl:col-span-6">
                    <MediaPreview
                        asset={sourceMode === "vault" ? selectedAsset : null}
                        localUrl={sourceMode === "upload" ? localPreviewUrl : null}
                        localName={uploadedFile?.name}
                        localSizeBytes={uploadedFile?.size}
                        localDuration={localMeta.duration}
                        localWidth={localMeta.width}
                        localHeight={localMeta.height}
                        cropOverlay={
                            enableCrop
                                ? { x: cropX, y: cropY, width: cropW, height: cropH }
                                : null
                        }
                        onMetadataLoaded={(meta) => {
                            setLocalMeta(meta);
                            if (!endTime && meta.duration > 0) {
                                setEndTime(formatDuration(meta.duration));
                            }
                        }}
                        onTimeCapture={(kind, current) => {
                            const formatted = formatDuration(current);
                            if (kind === "start") setStartTime(formatted);
                            else setEndTime(formatted);
                        }}
                    />

                    {resultAsset && (
                        <div className="space-y-3 rounded-2xl border border-emerald-500/40 bg-emerald-950/20 p-4">
                            <div className="flex items-center gap-2 text-sm font-semibold text-emerald-300">
                                <CheckCircle2 className="h-4 w-4" />
                                Vídeo editado salvo: {resultAsset.file_name} (
                                {formatBytes(resultAsset.size_bytes)})
                            </div>
                            <MediaPreview asset={resultAsset} />
                        </div>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
