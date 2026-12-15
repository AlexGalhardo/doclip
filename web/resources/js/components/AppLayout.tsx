import React, { useEffect, useState } from "react";
import { Link, router, usePage } from "@inertiajs/react";
import {
    FolderKanban,
    Youtube,
    Twitter,
    MessageSquare,
    Instagram,
    Clapperboard,
    Scissors,
    Timer,
    Settings,
    LogOut,
    HardDrive,
    CheckCircle2,
    AlertTriangle,
    Download,
    Menu,
    X,
} from "lucide-react";
import { SharedProps, formatBytes } from "../types";

interface AppLayoutProps {
    active: string;
    title: string;
    subtitle?: string;
    children: React.ReactNode;
}

const NAV_LINKS = [
    { id: "vault", label: "Vault", href: "/vault", icon: FolderKanban },
    { id: "youtube", label: "YouTube", href: "/download/youtube", icon: Youtube },
    { id: "x", label: "X.com", href: "/download/x", icon: Twitter },
    { id: "reddit", label: "Reddit", href: "/download/reddit", icon: MessageSquare },
    { id: "instagram", label: "Instagram", href: "/download/instagram", icon: Instagram },
    { id: "tiktok", label: "TikTok", href: "/download/tiktok", icon: Clapperboard },
    { id: "edit", label: "Edit Video", href: "/edit-video", icon: Scissors },
    { id: "split60", label: "60 seconds", href: "/split-60s", icon: Timer },
    { id: "settings", label: "Configurações", href: "/configuracoes", icon: Settings },
];

export function AppLayout({ active, title, subtitle, children }: AppLayoutProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
    const [installingYtDlp, setInstallingYtDlp] = useState(false);

    const zoomPct = shared.prefs?.zoom_pct ?? 100;
    const theme = shared.prefs?.theme ?? "dark";

    useEffect(() => {
        const pxSize = (16 * zoomPct) / 100;
        document.documentElement.style.fontSize = `${pxSize}px`;
        if (theme === "light") {
            document.documentElement.classList.remove("dark");
        } else {
            document.documentElement.classList.add("dark");
        }
    }, [zoomPct, theme]);

    const handleLogout = () => {
        router.post("/logout");
    };

    const handleInstallYtDlp = async () => {
        setInstallingYtDlp(true);
        try {
            const resp = await fetch("/api/v1/tools/install-ytdlp", { method: "POST" });
            const data = await resp.json();
            if (!resp.ok) {
                alert(data.error || "Erro ao baixar yt-dlp.");
            } else {
                router.reload();
            }
        } catch {
            alert("Erro de rede ao baixar yt-dlp.");
        } finally {
            setInstallingYtDlp(false);
        }
    };

    return (
        <div
            className={`flex min-h-screen ${
                theme === "light"
                    ? "bg-slate-100 text-slate-900"
                    : "bg-slate-950 text-slate-100"
            }`}
        >
            {/* Sidebar Desktop */}
            <aside
                className={`${
                    mobileMenuOpen ? "fixed inset-y-0 left-0 z-50 flex" : "hidden lg:flex"
                } w-64 shrink-0 flex-col border-r border-slate-800/80 bg-slate-900/95 text-slate-100 backdrop-blur`}
            >
                <div className="flex items-center justify-between border-b border-slate-800 px-4 py-4">
                    <Link href="/vault" className="flex items-center gap-3">
                        <img
                            src="/logo.svg"
                            alt="MemeVault"
                            className="h-9 w-9 rounded-xl shadow-md"
                        />
                        <div>
                            <div className="text-base font-bold tracking-tight text-white">
                                MemeVault
                            </div>
                            <div className="text-[11px] text-slate-400">
                                {shared.build_display || "v1.1.0"}
                            </div>
                        </div>
                    </Link>
                    <button
                        type="button"
                        className="rounded-lg p-1 text-slate-400 hover:bg-slate-800 lg:hidden"
                        onClick={() => setMobileMenuOpen(false)}
                    >
                        <X className="h-5 w-5" />
                    </button>
                </div>

                <nav className="flex-1 space-y-1 overflow-y-auto px-3 py-4">
                    {NAV_LINKS.map((item) => {
                        const Icon = item.icon;
                        const isActive = active === item.id;
                        return (
                            <Link
                                key={item.id}
                                href={item.href}
                                onClick={() => setMobileMenuOpen(false)}
                                className={`flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium transition ${
                                    isActive
                                        ? "bg-indigo-600 text-white shadow-md shadow-indigo-950/50"
                                        : "text-slate-300 hover:bg-slate-800/80 hover:text-white"
                                }`}
                            >
                                <Icon className="h-4 w-4 shrink-0" />
                                <span>{item.label}</span>
                            </Link>
                        );
                    })}
                </nav>

                <div className="space-y-3 border-t border-slate-800 p-4 text-xs">
                    <div className="rounded-xl border border-slate-800 bg-slate-950/80 p-3">
                        <div className="flex items-center justify-between text-slate-400">
                            <span className="inline-flex items-center gap-1.5 font-medium">
                                <HardDrive className="h-3.5 w-3.5 text-indigo-400" />
                                Espaço nos Vaults
                            </span>
                            <span className="font-semibold text-slate-100">
                                {formatBytes(shared.total_size_bytes || 0)}
                            </span>
                        </div>
                        <div className="mt-2.5 space-y-1.5 border-t border-slate-800 pt-2">
                            <div className="flex items-center justify-between">
                                <span className="text-slate-400">yt-dlp / youtube-dl</span>
                                {shared.tools?.yt_dlp ? (
                                    <span className="inline-flex items-center gap-1 text-emerald-400">
                                        <CheckCircle2 className="h-3.5 w-3.5" /> OK
                                    </span>
                                ) : (
                                    <button
                                        type="button"
                                        disabled={installingYtDlp}
                                        onClick={handleInstallYtDlp}
                                        className="inline-flex items-center gap-1 rounded-md bg-amber-500/20 px-2 py-0.5 text-[11px] font-semibold text-amber-300 hover:bg-amber-500/30 disabled:opacity-50"
                                    >
                                        <Download className="h-3 w-3" />
                                        {installingYtDlp ? "Baixando..." : "Instalar"}
                                    </button>
                                )}
                            </div>
                            <div className="flex items-center justify-between">
                                <span className="text-slate-400">FFmpeg / FFprobe</span>
                                {shared.tools?.ffmpeg ? (
                                    <span className="inline-flex items-center gap-1 text-emerald-400">
                                        <CheckCircle2 className="h-3.5 w-3.5" /> OK
                                    </span>
                                ) : (
                                    <span className="inline-flex items-center gap-1 text-amber-400">
                                        <AlertTriangle className="h-3.5 w-3.5" /> Ausente
                                    </span>
                                )}
                            </div>
                        </div>
                    </div>

                    {shared.auth && (
                        <div className="flex items-center justify-between rounded-xl bg-slate-800/60 px-3 py-2">
                            <span className="truncate font-medium text-slate-200">
                                @{shared.auth.username}
                            </span>
                            <button
                                type="button"
                                onClick={handleLogout}
                                className="inline-flex items-center gap-1 rounded-lg px-2 py-1 text-slate-300 transition hover:bg-rose-500/20 hover:text-rose-300"
                            >
                                <LogOut className="h-3.5 w-3.5" />
                                Sair
                            </button>
                        </div>
                    )}
                </div>
            </aside>

            {/* Main area */}
            <div className="flex min-w-0 flex-1 flex-col">
                <header className="sticky top-0 z-30 flex items-center justify-between border-b border-slate-800/80 bg-slate-950/90 px-4 py-3.5 text-white backdrop-blur lg:px-8">
                    <div className="flex items-center gap-3">
                        <button
                            type="button"
                            onClick={() => setMobileMenuOpen(true)}
                            className="rounded-lg border border-slate-800 p-2 text-slate-300 hover:bg-slate-900 lg:hidden"
                        >
                            <Menu className="h-5 w-5" />
                        </button>
                        <div>
                            <h1 className="text-lg font-bold tracking-tight text-white lg:text-xl">
                                {title}
                            </h1>
                            {subtitle && <p className="text-xs text-slate-400">{subtitle}</p>}
                        </div>
                    </div>
                    <div className="hidden items-center gap-2 sm:flex">
                        <span className="rounded-full border border-slate-800 bg-slate-900 px-3 py-1 text-xs text-slate-400">
                            Zoom: <strong className="text-slate-200">{zoomPct}%</strong>
                        </span>
                        <span className="rounded-full border border-slate-800 bg-slate-900 px-3 py-1 text-xs text-slate-400">
                            Limite máximo por vídeo:{" "}
                            <strong className="text-indigo-400">10 minutos</strong>
                        </span>
                    </div>
                </header>

                <main className="mx-auto w-full max-w-7xl flex-1 p-4 lg:p-8">
                    {shared.flash?.success && (
                        <div className="mb-4 rounded-xl border border-emerald-500/40 bg-emerald-500/10 px-4 py-3 text-sm text-emerald-200">
                            {shared.flash.success}
                        </div>
                    )}
                    {shared.flash?.error && (
                        <div className="mb-4 rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-3 text-sm text-rose-200">
                            {shared.flash.error}
                        </div>
                    )}
                    {children}
                </main>
            </div>
        </div>
    );
}
