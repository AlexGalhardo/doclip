import React, { useEffect, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    ShieldCheck,
    ShieldAlert,
    RefreshCw,
    Sun,
    Moon,
    Maximize,
    Copy,
    FolderOpen,
    CheckCircle2,
    AlertTriangle,
    Download,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import {
    AppPrefs,
    SharedProps,
    getSessionDeleteEnabled,
    setSessionDeleteEnabled,
    subscribeSessionDelete,
} from "../types";

interface SettingsPageProps {
    exports_dir: string;
    uploads_dir: string;
    db_path: string;
    prefs: AppPrefs;
}

export default function Settings({
    exports_dir,
    uploads_dir,
    db_path,
    prefs: initialPrefs,
}: SettingsPageProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;

    const [sessionDelete, setSessionDelete] = useState<boolean>(getSessionDeleteEnabled());
    const [prefs, setPrefs] = useState<AppPrefs>(initialPrefs);
    const [isFullscreen, setIsFullscreen] = useState<boolean>(
        typeof document !== "undefined" ? Boolean(document.fullscreenElement) : false
    );
    const [notice, setNotice] = useState<string | null>(null);
    const [installingYtDlp, setInstallingYtDlp] = useState(false);

    useEffect(() => subscribeSessionDelete(setSessionDelete), []);

    const savePrefs = async (patch: Partial<AppPrefs>, message?: string) => {
        const next = { ...prefs, ...patch };
        setPrefs(next);
        try {
            const resp = await fetch("/api/v1/prefs", {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify(patch),
            });
            if (resp.ok) {
                if (message) setNotice(message);
                router.reload({ only: ["prefs"] });
            }
        } catch {
            setNotice("Erro ao salvar preferências.");
        }
    };

    const toggleSessionDelete = () => {
        const next = !sessionDelete;
        setSessionDeleteEnabled(next);
        setNotice(
            next
                ? "Exclusão de itens ATIVADA apenas para esta sessão."
                : "Exclusão de itens DESATIVADA nesta sessão (protegido)."
        );
    };

    const toggleFullscreen = async () => {
        try {
            if (!document.fullscreenElement) {
                await document.documentElement.requestFullscreen();
                setIsFullscreen(true);
                await savePrefs({ fullscreen: true }, "Tela cheia ativada.");
            } else {
                await document.exitFullscreen();
                setIsFullscreen(false);
                await savePrefs({ fullscreen: false }, "Tela cheia desativada.");
            }
        } catch {
            setNotice("O navegador bloqueou a troca de tela cheia.");
        }
    };

    const copyText = async (label: string, text: string) => {
        try {
            await navigator.clipboard.writeText(text);
            setNotice(`${label} copiado para a área de transferência.`);
        } catch {
            setNotice("Não foi possível copiar automaticamente.");
        }
    };

    const handleInstallYtDlp = async () => {
        setInstallingYtDlp(true);
        try {
            const resp = await fetch("/api/v1/tools/install-ytdlp", { method: "POST" });
            const data = await resp.json();
            if (!resp.ok) {
                setNotice(data.error || "Erro ao baixar yt-dlp.");
            } else {
                setNotice(`yt-dlp instalado em ${data.path}`);
                router.reload();
            }
        } finally {
            setInstallingYtDlp(false);
        }
    };

    return (
        <AppLayout
            active="settings"
            title="Configurações"
            subtitle="Segurança contra exclusão acidental, auto-atualização, zoom, tela cheia, pastas padrão (exports/ e uploads/) e ferramentas de mídia."
        >
            <div className="max-w-4xl space-y-5">
                {notice && (
                    <div className="rounded-xl border border-indigo-500/40 bg-indigo-500/10 px-4 py-3 text-sm text-indigo-200">
                        {notice}
                    </div>
                )}

                {/* 1. Deletar itens nessa sessão? (disabled default — padrão Patrimonio) */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-start justify-between gap-4">
                        <div className="flex-1">
                            <div className="flex items-center gap-2">
                                {sessionDelete ? (
                                    <ShieldAlert className="h-5 w-5 text-rose-400" />
                                ) : (
                                    <ShieldCheck className="h-5 w-5 text-emerald-400" />
                                )}
                                <h2 className="text-base font-bold text-white">
                                    Deletar itens nessa sessão?
                                </h2>
                            </div>
                            <p className="mt-1 text-xs text-slate-400">
                                Desativado por padrão ao iniciar o programa para evitar exclusões
                                acidentais de vídeos, áudios ou pastas (vaults). Ative somente quando
                                precisar excluir itens.
                            </p>
                        </div>
                        <span
                            className={`rounded-lg px-3 py-1 text-xs font-semibold ${
                                sessionDelete
                                    ? "bg-rose-500/20 text-rose-300"
                                    : "bg-emerald-500/20 text-emerald-300"
                            }`}
                        >
                            {sessionDelete
                                ? "Enabled · Exclusão liberada"
                                : "Disabled · Protegido"}
                        </span>
                    </div>
                    <div className="mt-4">
                        <button
                            type="button"
                            onClick={toggleSessionDelete}
                            className={`rounded-xl px-4 py-2 text-sm font-semibold transition ${
                                sessionDelete
                                    ? "border border-emerald-500/50 bg-emerald-600/20 text-emerald-200 hover:bg-emerald-600/30"
                                    : "border border-rose-500/50 bg-rose-600/20 text-rose-200 hover:bg-rose-600/30"
                            }`}
                        >
                            {sessionDelete
                                ? "Desativar exclusão nesta sessão"
                                : "Ativar exclusão nesta sessão"}
                        </button>
                    </div>
                </section>

                {/* 2. Auto-atualização (padrão Patrimonio) */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-start justify-between gap-4">
                        <div className="flex-1">
                            <div className="flex items-center gap-2">
                                <RefreshCw className="h-5 w-5 text-indigo-400" />
                                <h2 className="text-base font-bold text-white">
                                    Atualizações do aplicativo (Auto-upgrade)
                                </h2>
                            </div>
                            <p className="mt-1 text-xs text-slate-400">
                                Controla a verificação automática de novas builds locais no launcher
                                Desktop e limpeza de binários obsoletos.
                            </p>
                        </div>
                        <span
                            className={`rounded-lg px-3 py-1 text-xs font-semibold ${
                                prefs.auto_upgrade
                                    ? "bg-indigo-500/20 text-indigo-300"
                                    : "bg-slate-800 text-slate-400"
                            }`}
                        >
                            {prefs.auto_upgrade
                                ? "Auto-upgrade: Ativado"
                                : "Auto-upgrade: Desativado"}
                        </span>
                    </div>
                    <div className="mt-4 flex flex-wrap items-center gap-3">
                        <button
                            type="button"
                            onClick={() =>
                                savePrefs(
                                    { auto_upgrade: !prefs.auto_upgrade },
                                    !prefs.auto_upgrade
                                        ? "Auto-upgrade local ativado."
                                        : "Auto-upgrade automático desativado."
                                )
                            }
                            className="rounded-xl border border-slate-700 bg-slate-950 px-4 py-2 text-sm font-semibold text-slate-200 hover:bg-slate-800"
                        >
                            {prefs.auto_upgrade
                                ? "Desativar auto-upgrade"
                                : "Ativar auto-upgrade"}
                        </button>
                    </div>
                    <div className="mt-4 space-y-1 rounded-xl border border-slate-800 bg-slate-950/70 p-3 text-xs text-slate-400">
                        <div>
                            Build atual: <strong className="text-slate-200">{shared.build_tag}</strong> (
                            {shared.build_display})
                        </div>
                        <div>
                            GitHub Releases (AlexGalhardo/meme-vault): Desativado (repositório
                            privado — upgrade apenas local no Desktop)
                        </div>
                    </div>
                </section>

                {/* 3. Aparência, Tela Cheia e Zoom Geral */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-center justify-between gap-4">
                        <div>
                            <h2 className="text-base font-bold text-white">Aparência e tela</h2>
                            <p className="text-xs text-slate-400">
                                Usuário: @{shared.auth?.username ?? "alex"} · Build{" "}
                                {shared.build_display}
                            </p>
                        </div>
                        <div className="flex flex-wrap items-center gap-2">
                            <button
                                type="button"
                                onClick={() =>
                                    savePrefs(
                                        { theme: prefs.theme === "light" ? "dark" : "light" },
                                        "Tema atualizado."
                                    )
                                }
                                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-800"
                            >
                                {prefs.theme === "light" ? (
                                    <>
                                        <Moon className="h-3.5 w-3.5" /> Usar tema escuro
                                    </>
                                ) : (
                                    <>
                                        <Sun className="h-3.5 w-3.5" /> Usar tema claro
                                    </>
                                )}
                            </button>
                            <button
                                type="button"
                                onClick={toggleFullscreen}
                                className={`inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-semibold transition ${
                                    isFullscreen
                                        ? "bg-indigo-600 text-white"
                                        : "border border-slate-700 bg-slate-950 text-slate-200 hover:bg-slate-800"
                                }`}
                            >
                                <Maximize className="h-3.5 w-3.5" />
                                {isFullscreen ? "Sair da tela cheia" : "Entrar em tela cheia"}
                            </button>
                        </div>
                    </div>

                    <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-slate-800 pt-4">
                        <div>
                            <div className="text-sm font-semibold text-white">
                                Zoom geral da interface
                            </div>
                            <div className="text-xs text-slate-400">
                                Ajuste a escala geral em -20%, padrão (100%) ou +20%.
                            </div>
                        </div>
                        <div className="flex flex-wrap items-center gap-2">
                            {[
                                { pct: 80, label: "-20% (80%)" },
                                { pct: 100, label: "Padrão (100%)" },
                                { pct: 120, label: "+20% (120%)" },
                            ].map((opt) => (
                                <button
                                    key={opt.pct}
                                    type="button"
                                    onClick={() =>
                                        savePrefs(
                                            { zoom_pct: opt.pct },
                                            `Zoom ajustado para ${opt.pct}%.`
                                        )
                                    }
                                    className={`rounded-xl px-3.5 py-1.5 text-xs font-semibold transition ${
                                        prefs.zoom_pct === opt.pct
                                            ? "bg-indigo-600 text-white"
                                            : "border border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                                    }`}
                                >
                                    {opt.label}
                                </button>
                            ))}
                        </div>
                    </div>
                </section>

                {/* 4. Pastas padrão (exports/ e uploads/) e SQLite */}
                <section className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex items-center gap-2">
                        <FolderOpen className="h-5 w-5 text-indigo-400" />
                        <h2 className="text-base font-bold text-white">
                            Pastas Padrão e Banco SQLite
                        </h2>
                    </div>

                    {[
                        { label: "Pasta de Vídeos dos Vaults (exports/)", value: exports_dir },
                        { label: "Pasta de Uploads de Arquivos (uploads/)", value: uploads_dir },
                        { label: "Banco SQLite Local", value: db_path },
                    ].map((row) => (
                        <div key={row.label} className="space-y-1">
                            <div className="flex items-center justify-between text-xs">
                                <span className="font-semibold text-slate-300">{row.label}</span>
                                <button
                                    type="button"
                                    onClick={() => copyText(row.label, row.value)}
                                    className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-slate-300 hover:bg-slate-800"
                                >
                                    <Copy className="h-3 w-3" /> Copiar
                                </button>
                            </div>
                            <div className="truncate rounded-xl border border-slate-800 bg-slate-950 px-3 py-2 font-mono text-xs text-slate-400">
                                {row.value}
                            </div>
                        </div>
                    ))}
                </section>

                {/* 5. Ferramentas de mídia */}
                <section className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <h2 className="text-base font-bold text-white">Ferramentas de Mídia</h2>
                    <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/70 p-3">
                        <div>
                            <div className="text-sm font-semibold text-white">
                                yt-dlp / youtube-dl
                            </div>
                            <div className="text-xs text-slate-400">
                                {shared.tools?.yt_dlp || "Não encontrado no PC"}
                            </div>
                        </div>
                        {shared.tools?.yt_dlp ? (
                            <span className="inline-flex items-center gap-1 text-xs font-semibold text-emerald-400">
                                <CheckCircle2 className="h-4 w-4" /> OK · Instalado
                            </span>
                        ) : (
                            <button
                                type="button"
                                disabled={installingYtDlp}
                                onClick={handleInstallYtDlp}
                                className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                <Download className="h-3.5 w-3.5" />
                                {installingYtDlp ? "Baixando..." : "Instalar yt-dlp"}
                            </button>
                        )}
                    </div>
                    <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/70 p-3">
                        <div>
                            <div className="text-sm font-semibold text-white">FFmpeg / FFprobe</div>
                            <div className="text-xs text-slate-400">
                                {shared.tools?.ffmpeg || "Não encontrado no PC"}
                            </div>
                        </div>
                        {shared.tools?.ffmpeg ? (
                            <span className="inline-flex items-center gap-1 text-xs font-semibold text-emerald-400">
                                <CheckCircle2 className="h-4 w-4" /> OK · Instalado
                            </span>
                        ) : (
                            <span className="inline-flex items-center gap-1 text-xs font-semibold text-amber-400">
                                <AlertTriangle className="h-4 w-4" /> Ausente
                            </span>
                        )}
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
