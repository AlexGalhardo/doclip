import React, { useState } from "react";
import { usePage } from "@inertiajs/react";
import { Captions, CheckCircle2, Copy, Download, Trash2 } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { Button } from "../components/ui/Button";
import { Field, Select } from "../components/ui/Field";
import { Panel } from "../components/ui/Panel";
import { StatusBar } from "../components/ui/StatusBar";
import { apiJson, jsonBody, showError } from "../api";
import { normalizeLang, t } from "../i18n";
import { MediaAsset, SharedProps, pushToast } from "../types";

interface WhisperModelStatus {
    id: string;
    label: string;
    filename: string;
    size_bytes: number;
    note: string;
    installed: boolean;
}

interface TranscriptSegment {
    start_ms: number;
    end_ms: number;
    text: string;
}

interface TranscribeResult {
    model: string;
    language: string;
    segments: TranscriptSegment[];
    text: string;
    srt: string;
    vtt: string;
    attached_subtitle_path?: string | null;
}

interface TranscribeProps {
    assets: MediaAsset[];
    models: WhisperModelStatus[];
    whisper_available: boolean;
    can_auto_install?: boolean;
}

function downloadText(filename: string, content: string): void {
    const blob = new Blob([content], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    a.click();
    window.setTimeout(() => URL.revokeObjectURL(url), 5000);
}

function fmtTs(ms: number): string {
    const total = Math.floor(ms / 1000);
    const h = String(Math.floor(total / 3600)).padStart(2, "0");
    const m = String(Math.floor((total % 3600) / 60)).padStart(2, "0");
    const s = String(total % 60).padStart(2, "0");
    return `${h}:${m}:${s}`;
}

export default function Transcribe({
    assets,
    models: initialModels,
    whisper_available,
    can_auto_install = true,
}: TranscribeProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [models, setModels] = useState<WhisperModelStatus[]>(initialModels);
    const [whisperAvailable, setWhisperAvailable] = useState<boolean>(whisper_available);
    const [installingEngine, setInstallingEngine] = useState<boolean>(false);
    const [assetId, setAssetId] = useState<number>(assets[0]?.id ?? 0);
    const [modelId, setModelId] = useState<string>(
        initialModels.find((m) => m.installed)?.id ?? "small"
    );
    const [language, setLanguage] = useState("auto");
    const [attachFmt, setAttachFmt] = useState<string>("srt");
    const [downloadingId, setDownloadingId] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);
    const [result, setResult] = useState<TranscribeResult | null>(null);

    const refreshModels = async () => {
        try {
            const data = await apiJson<{
                models: WhisperModelStatus[];
                whisper_available?: boolean;
            }>("/api/v1/transcribe/models");
            setModels(data.models);
            if (typeof data.whisper_available === "boolean") {
                setWhisperAvailable(data.whisper_available);
            }
        } catch (err) {
            showError(lang, err);
        }
    };

    const installWhisperEngine = async () => {
        setInstallingEngine(true);
        try {
            await apiJson("/api/v1/transcribe/install-engine", { method: "POST" });
            setWhisperAvailable(true);
            pushToast("success", "whisper-cli installed and verified (SHA-256).");
        } catch (err) {
            showError(lang, err);
        } finally {
            setInstallingEngine(false);
        }
    };

    const downloadModel = async (id: string) => {
        setDownloadingId(id);
        try {
            await apiJson(`/api/v1/transcribe/models/${id}/download`, { method: "POST" });
            pushToast("success", `Model ${id} downloaded and verified (SHA-256).`);
            await refreshModels();
            setModelId(id);
        } catch (err) {
            showError(lang, err);
        } finally {
            setDownloadingId(null);
        }
    };

    const deleteModel = async (id: string) => {
        try {
            await apiJson(`/api/v1/transcribe/models/${id}`, { method: "DELETE" });
            pushToast("success", `Removed model ${id}.`);
            await refreshModels();
        } catch (err) {
            showError(lang, err);
        }
    };

    const runTranscribe = async (event: React.FormEvent) => {
        event.preventDefault();
        if (!assetId) {
            pushToast("warning", "Select a clip from your library first.");
            return;
        }
        setBusy(true);
        setResult(null);
        try {
            const reply = await apiJson<{ ok: boolean; result: TranscribeResult }>(
                "/api/v1/transcribe/run",
                jsonBody("POST", {
                    asset_id: assetId,
                    model: modelId,
                    language,
                    attach_subtitle_format: attachFmt || null,
                })
            );
            setResult(reply.result);
            setWhisperAvailable(true);
            pushToast("success", "Transcription finished locally.");
        } catch (err) {
            showError(lang, err);
        } finally {
            setBusy(false);
            await refreshModels();
        }
    };

    return (
        <AppLayout
            active="transcribe"
            title={t(lang, "nav.transcribe")}
            subtitle={t(lang, "sub.transcribe")}
        >
            <div className="flex flex-col gap-5">
                {!whisperAvailable && (
                    <StatusBar
                        tone="warn"
                        action={
                            can_auto_install ? (
                                <Button
                                    size="sm"
                                    icon={Download}
                                    disabled={installingEngine || busy}
                                    onClick={() => void installWhisperEngine()}
                                >
                                    {installingEngine
                                        ? "Installing whisper-cli…"
                                        : "Install whisper-cli"}
                                </Button>
                            ) : undefined
                        }
                    >
                        {can_auto_install
                            ? "whisper-cli is not installed yet. Click Install whisper-cli (or it will download automatically when you transcribe)."
                            : "whisper-cli was not found on PATH or WHISPER_PATH. Install whisper.cpp to run offline transcription."}
                    </StatusBar>
                )}

                <div className="grid grid-cols-1 gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                    <Panel className="flex flex-col gap-4 p-5">
                        <form onSubmit={(e) => void runTranscribe(e)} className="flex flex-col gap-4">
                            <Select
                                label="Clip from library"
                                value={assetId}
                                onChange={(e) => setAssetId(Number(e.target.value))}
                            >
                                {assets.length === 0 && <option value={0}>No clips in library yet</option>}
                                {assets.map((a) => (
                                    <option key={a.id} value={a.id}>
                                        {a.title} ({a.format.toUpperCase()})
                                    </option>
                                ))}
                            </Select>

                            <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                                <Select
                                    label="Whisper model"
                                    value={modelId}
                                    onChange={(e) => setModelId(e.target.value)}
                                >
                                    {models.map((m) => (
                                        <option key={m.id} value={m.id}>
                                            {m.label} {m.installed ? "✓" : "(not downloaded)"}
                                        </option>
                                    ))}
                                </Select>
                                <Field
                                    label="Spoken language"
                                    value={language}
                                    onChange={(e) => setLanguage(e.target.value)}
                                    placeholder="auto, en, pt, es"
                                />
                                <Select
                                    label="Attach subtitle to clip"
                                    value={attachFmt}
                                    onChange={(e) => setAttachFmt(e.target.value)}
                                >
                                    <option value="srt">Attach .srt beside clip</option>
                                    <option value="vtt">Attach .vtt beside clip</option>
                                    <option value="">Do not attach</option>
                                </Select>
                            </div>

                            <div>
                                <Button
                                    type="submit"
                                    variant="primary"
                                    icon={Captions}
                                    disabled={
                                        busy ||
                                        installingEngine ||
                                        (!whisperAvailable && !can_auto_install) ||
                                        assets.length === 0
                                    }
                                >
                                    {busy ? "Transcribing…" : "Transcribe now"}
                                </Button>
                            </div>
                        </form>

                        {result && (
                            <div className="flex flex-col gap-3 border-t border-line pt-4">
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <p className="text-body font-semibold">
                                        {result.segments.length} segments · {result.language} · {result.model}
                                    </p>
                                    <div className="flex flex-wrap gap-2">
                                        <Button
                                            size="sm"
                                            icon={Copy}
                                            onClick={() => {
                                                void navigator.clipboard.writeText(result.text);
                                                pushToast("success", "Transcript copied.");
                                            }}
                                        >
                                            Copy TXT
                                        </Button>
                                        <Button
                                            size="sm"
                                            icon={Download}
                                            onClick={() => downloadText("transcript.txt", result.text)}
                                        >
                                            TXT
                                        </Button>
                                        <Button
                                            size="sm"
                                            icon={Download}
                                            onClick={() => downloadText("transcript.srt", result.srt)}
                                        >
                                            SRT
                                        </Button>
                                        <Button
                                            size="sm"
                                            icon={Download}
                                            onClick={() => downloadText("transcript.vtt", result.vtt)}
                                        >
                                            VTT
                                        </Button>
                                    </div>
                                </div>
                                {result.attached_subtitle_path && (
                                    <p className="font-mono text-label text-ok">
                                        Subtitle attached: {result.attached_subtitle_path}
                                    </p>
                                )}
                                <div className="max-h-80 overflow-y-auto rounded-control border border-line bg-canvas p-3">
                                    {result.segments.map((seg, i) => (
                                        <div
                                            key={`${seg.start_ms}-${i}`}
                                            className="flex gap-3 border-b border-line/60 py-1.5 text-support last:border-b-0"
                                        >
                                            <span className="shrink-0 font-mono text-label text-accent">
                                                {fmtTs(seg.start_ms)}
                                            </span>
                                            <span className="text-fg">{seg.text}</span>
                                        </div>
                                    ))}
                                </div>
                            </div>
                        )}
                    </Panel>

                    <Panel className="flex flex-col gap-3 p-5">
                        <h2 className="text-section font-semibold">whisper.cpp models</h2>
                        <p className="text-support text-muted">
                            Downloaded once and verified against pinned SHA-256 digests.
                        </p>
                        <div className="flex flex-col gap-2">
                            {models.map((m) => (
                                <div
                                    key={m.id}
                                    className="flex items-center justify-between gap-2 rounded-control border border-line bg-canvas p-3"
                                >
                                    <div className="min-w-0">
                                        <p className="truncate text-body font-semibold">{m.label}</p>
                                        <p className="truncate text-label text-muted">{m.note}</p>
                                    </div>
                                    {m.installed ? (
                                        <div className="flex items-center gap-1.5">
                                            <span className="inline-flex items-center gap-1 rounded bg-ok-soft px-2 py-1 text-label font-semibold text-ok">
                                                <CheckCircle2 className="size-3.5" />
                                                Installed
                                            </span>
                                            <Button
                                                size="sm"
                                                variant="quiet"
                                                icon={Trash2}
                                                onClick={() => void deleteModel(m.id)}
                                            >
                                                Remove
                                            </Button>
                                        </div>
                                    ) : (
                                        <Button
                                            size="sm"
                                            icon={Download}
                                            disabled={downloadingId !== null}
                                            onClick={() => void downloadModel(m.id)}
                                        >
                                            {downloadingId === m.id ? "Downloading…" : "Download"}
                                        </Button>
                                    )}
                                </div>
                            ))}
                        </div>
                    </Panel>
                </div>
            </div>
        </AppLayout>
    );
}
