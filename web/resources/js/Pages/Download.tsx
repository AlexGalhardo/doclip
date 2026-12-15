import React, { useMemo, useState } from "react";
import { router } from "@inertiajs/react";
import {
    Download as DownloadIcon,
    Link2,
    Play,
    HardDrive,
    Clock,
    FolderCheck,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import {
    Category,
    MediaAsset,
    RemotePreviewInfo,
    VaultFolder,
    formatBytes,
    formatDuration,
    sanitizeFilename,
} from "../types";

interface DownloadPageProps {
    platform: string;
    platform_label: string;
    placeholder: string;
    vaults: VaultFolder[];
    categories: Category[];
    recent_assets: MediaAsset[];
}

type DownloadStage =
    | { kind: "idle" }
    | { kind: "stage1" }
    | { kind: "stage2"; percent: number };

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
    const [stage, setStage] = useState<DownloadStage>({ kind: "idle" });
    const [statusMsg, setStatusMsg] = useState<string | null>(null);
    const [errorMsg, setErrorMsg] = useState<string | null>(null);
    const [remotePreview, setRemotePreview] = useState<RemotePreviewInfo | null>(null);
    const [previewAsset, setPreviewAsset] = useState<MediaAsset | null>(recent_assets[0] ?? null);

    const selectedVault = useMemo(
        () => vaults.find((v) => v.id === vaultId) ?? vaults[0] ?? null,
        [vaults, vaultId]
    );

    const fullDestinationPath = useMemo(() => {
        if (!selectedVault) return "Crie ou selecione uma pasta (Vault) primeiro.";
        const sep = selectedVault.folder_path.includes("\\") ? "\\" : "/";
        const base = selectedVault.folder_path.replace(/[\\/]+$/, "");
        const stem = customName.trim()
            ? sanitizeFilename(customName, "meme")
            : "<nome_do_arquivo>";
        return `${base}${sep}${stem}.${format}`;
    }, [selectedVault, customName, format]);

    const busy = stage.kind !== "idle";

    const handleDownload = async (e: React.FormEvent) => {
        e.preventDefault();
        if (!url.trim()) {
            setErrorMsg("Informe o link do vídeo (campo obrigatório).");
            return;
        }
        if (!customName.trim()) {
            setErrorMsg("Informe o nome do arquivo (campo obrigatório).");
            return;
        }

        setErrorMsg(null);
        setRemotePreview(null);
        setStage({ kind: "stage1" });
        setStatusMsg("Etapa 1/2: Buscando vídeo na URL e carregando preview...");

        try {
            // Stage 1: Probe metadata & display preview thumbnail
            const probeResp = await fetch("/api/v1/downloads/probe", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ platform, url }),
            });
            const probeData = await probeResp.json();
            if (!probeResp.ok) {
                setErrorMsg(probeData.error || "Falha ao buscar vídeo na URL informada.");
                setStatusMsg(null);
                setStage({ kind: "idle" });
                return;
            }
            setRemotePreview(probeData as RemotePreviewInfo);
            setStage({ kind: "stage2", percent: 0 });
            setStatusMsg(
                `Etapa 2/2: Preview carregado (${probeData.title}) — iniciando download...`
            );

            // Stage 2: Start async job & poll live 0..100% progress
            const startResp = await fetch("/api/v1/downloads/start", {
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
            const startData = await startResp.json();
            if (!startResp.ok) {
                setErrorMsg(startData.error || "Falha ao iniciar download.");
                setStatusMsg(null);
                setRemotePreview(null);
                setStage({ kind: "idle" });
                return;
            }

            const jobId: string = startData.job_id;
            let done = false;
            while (!done) {
                await new Promise((r) => setTimeout(r, 250));
                const pollResp = await fetch(`/api/v1/downloads/jobs/${jobId}`);
                const pollData = await pollResp.json();
                if (!pollResp.ok) {
                    setErrorMsg(pollData.error || "Falha ao consultar progresso.");
                    setRemotePreview(null);
                    setStage({ kind: "idle" });
                    return;
                }
                if (pollData.stage === "downloading") {
                    const pct = Number(pollData.percent || 0);
                    setStage({ kind: "stage2", percent: pct });
                    setStatusMsg(`Etapa 2/2: Baixando vídeo... ${pct.toFixed(0)}%`);
                } else if (pollData.stage === "done") {
                    done = true;
                    setRemotePreview(null);
                    setStage({ kind: "idle" });
                    if (pollData.asset) {
                        setPreviewAsset(pollData.asset);
                        setStatusMsg(
                            `Download concluído (100%): ${pollData.asset.file_name} (${formatBytes(
                                pollData.asset.size_bytes
                            )})`
                        );
                    }
                    setUrl("");
                    setCustomName("");
                    router.reload({ only: ["recent_assets", "vaults", "total_size_bytes"] });
                } else if (pollData.stage === "error") {
                    done = true;
                    setRemotePreview(null);
                    setStage({ kind: "idle" });
                    setStatusMsg(null);
                    setErrorMsg(pollData.error || "Falha ao baixar vídeo.");
                }
            }
        } catch {
            setErrorMsg("Erro de rede ao comunicar com o backend.");
            setStatusMsg(null);
            setRemotePreview(null);
            setStage({ kind: "idle" });
        }
    };

    const barPct =
        stage.kind === "stage1"
            ? 20
            : stage.kind === "stage2"
              ? Math.max(5, Math.min(100, stage.percent))
              : 0;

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
                                Link do {platform_label} * (obrigatório)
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
                                    Nome do Arquivo * (obrigatório)
                                </label>
                                <input
                                    type="text"
                                    required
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

                        {/* Explicit full destination path */}
                        <div className="rounded-xl border border-indigo-500/40 bg-slate-950/90 p-3">
                            <div className="flex items-center gap-1.5 text-xs font-semibold text-indigo-400">
                                <FolderCheck className="h-3.5 w-3.5" />
                                Caminho completo onde o vídeo será salvo:
                            </div>
                            <div className="mt-1 break-all font-mono text-xs text-slate-200">
                                {fullDestinationPath}
                            </div>
                        </div>

                        {/* 2-Stage Loading Bar */}
                        {busy && (
                            <div className="space-y-2 rounded-xl border border-indigo-500/60 bg-slate-950 p-3.5">
                                <div className="flex items-center justify-between text-xs font-semibold">
                                    <span
                                        className={
                                            stage.kind === "stage2"
                                                ? "text-emerald-400"
                                                : "text-indigo-400"
                                        }
                                    >
                                        {stage.kind === "stage2"
                                            ? "✓ Etapa 1: Preview carregado"
                                            : "⏳ Etapa 1: Buscando vídeo e preview..."}
                                    </span>
                                    <span
                                        className={
                                            stage.kind === "stage2"
                                                ? "text-indigo-400"
                                                : "text-slate-500"
                                        }
                                    >
                                        {stage.kind === "stage2"
                                            ? `⏳ Etapa 2: Download ${stage.percent.toFixed(0)}%`
                                            : "Etapa 2: Aguardando..."}
                                    </span>
                                </div>
                                <div className="h-2.5 w-full overflow-hidden rounded-full bg-slate-800">
                                    <div
                                        className="h-full rounded-full bg-indigo-500 transition-all duration-200"
                                        style={{ width: `${barPct}%` }}
                                    />
                                </div>
                            </div>
                        )}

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
                            disabled={busy || vaults.length === 0}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-3 text-sm font-semibold text-white shadow-lg transition hover:bg-indigo-500 disabled:opacity-50"
                        >
                            <DownloadIcon className="h-4 w-4" />
                            {stage.kind === "stage1"
                                ? "Etapa 1/2: Buscando vídeo e preview..."
                                : stage.kind === "stage2"
                                  ? `Etapa 2/2: Baixando... ${stage.percent.toFixed(0)}%`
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
                                        onClick={() => {
                                            setRemotePreview(null);
                                            setPreviewAsset(item);
                                        }}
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
                                            Assistir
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
                        <MediaPreview asset={previewAsset} remotePreview={remotePreview} />
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
