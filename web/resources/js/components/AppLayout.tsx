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
    Sun,
    Moon,
    UserCircle,
    CheckCircle2,
    AlertTriangle,
    XCircle,
    Menu,
    X,
} from "lucide-react";
import { SharedProps, ToastItem, dismissToast, pushToast, subscribeToasts } from "../types";
import { normalizeLang, t } from "../i18n";

interface AppLayoutProps {
    active: string;
    title: string;
    subtitle?: string;
    children: React.ReactNode;
}

export function AppLayout({ active, title, subtitle, children }: AppLayoutProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
    const [toasts, setToasts] = useState<ToastItem[]>([]);

    const zoomPct = shared.prefs?.zoom_pct ?? 100;
    const theme = shared.prefs?.theme ?? "dark";
    const lang = normalizeLang(shared.prefs?.lang);
    const dark = theme !== "light";

    const navLinks = [
        { id: "vault", label: t(lang, "nav.home"), href: "/vault", icon: FolderKanban },
        { id: "youtube", label: "YouTube", href: "/download/youtube", icon: Youtube },
        { id: "x", label: "X.com", href: "/download/x", icon: Twitter },
        { id: "reddit", label: "Reddit", href: "/download/reddit", icon: MessageSquare },
        { id: "instagram", label: "Instagram", href: "/download/instagram", icon: Instagram },
        { id: "tiktok", label: "TikTok", href: "/download/tiktok", icon: Clapperboard },
        { id: "edit", label: t(lang, "nav.edit_video"), href: "/edit-video", icon: Scissors },
        { id: "split60", label: t(lang, "nav.split60"), href: "/split-60s", icon: Timer },
    ];

    useEffect(() => subscribeToasts(setToasts), []);

    useEffect(() => {
        if (shared.flash?.success) pushToast("success", shared.flash.success);
        if (shared.flash?.error) pushToast("error", shared.flash.error);
    }, [shared.flash?.success, shared.flash?.error]);

    useEffect(() => {
        const pxSize = (16 * zoomPct) / 100;
        document.documentElement.style.fontSize = `${pxSize}px`;
        if (!dark) {
            document.documentElement.classList.remove("dark");
        } else {
            document.documentElement.classList.add("dark");
        }
    }, [zoomPct, dark]);

    const handleLogout = () => {
        router.post("/logout");
    };

    const toggleTheme = async () => {
        const nextTheme = dark ? "light" : "dark";
        await fetch("/api/v1/prefs", {
            method: "PUT",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ theme: nextTheme }),
        });
        router.reload({ only: ["prefs"] });
    };

    return (
        <div
            className={`flex min-h-screen ${
                dark ? "bg-slate-950 text-slate-100" : "bg-slate-50 text-black"
            }`}
        >
            {/* Top-right floating Toast stack (Task 1 — replaces all fixed alerts) */}
            <div className="pointer-events-none fixed top-4 right-4 z-[60] flex w-full max-w-sm flex-col gap-2">
                {toasts.map((toast) => (
                    <div
                        key={toast.id}
                        className={`pointer-events-auto flex items-start justify-between gap-2 rounded-xl px-4 py-3 text-sm font-medium text-white shadow-xl ${
                            toast.kind === "success"
                                ? "bg-emerald-600"
                                : toast.kind === "warning"
                                  ? "bg-amber-600"
                                  : "bg-rose-600"
                        }`}
                    >
                        <div className="flex items-start gap-2">
                            {toast.kind === "success" && (
                                <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0" />
                            )}
                            {toast.kind === "warning" && (
                                <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
                            )}
                            {toast.kind === "error" && (
                                <XCircle className="mt-0.5 h-4 w-4 shrink-0" />
                            )}
                            <span>{toast.message}</span>
                        </div>
                        <button
                            type="button"
                            onClick={() => dismissToast(toast.id)}
                            className="rounded p-0.5 hover:bg-black/20"
                        >
                            <X className="h-4 w-4" />
                        </button>
                    </div>
                ))}
            </div>

            {/* Sidebar */}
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
                        <div className="text-base font-bold tracking-tight text-white">
                            MemeVault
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
                    {navLinks.map((item) => {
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

                {/* Task 16: Patrimonio-style sidebar footer with <hr/>, Settings link, Theme toggle, User+Logout (NO Build badge) */}
                <div className="space-y-1.5 px-3 pb-4">
                    <hr className="mb-3 border-slate-800" />
                    <Link
                        href="/configuracoes"
                        onClick={() => setMobileMenuOpen(false)}
                        className={`flex items-center gap-3 rounded-xl px-3 py-2 text-sm font-medium transition ${
                            active === "settings"
                                ? "bg-indigo-600 text-white shadow-md"
                                : "text-slate-300 hover:bg-slate-800/80 hover:text-white"
                        }`}
                    >
                        <Settings className="h-4 w-4 shrink-0" />
                        <span>{t(lang, "nav.settings")}</span>
                    </Link>
                    <button
                        type="button"
                        onClick={toggleTheme}
                        className="flex w-full items-center gap-3 rounded-xl px-3 py-2 text-sm font-medium text-slate-300 transition hover:bg-slate-800/80 hover:text-white"
                    >
                        {dark ? (
                            <Sun className="h-4 w-4 shrink-0" />
                        ) : (
                            <Moon className="h-4 w-4 shrink-0" />
                        )}
                        <span>{dark ? t(lang, "theme.light") : t(lang, "theme.dark")}</span>
                    </button>

                    {shared.auth && (
                        <div className="mt-2 flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/70 px-3 py-2 text-xs">
                            <div className="flex min-w-0 items-center gap-2">
                                <UserCircle className="h-4 w-4 shrink-0 text-indigo-400" />
                                <div className="min-w-0">
                                    <div className="text-[10px] text-slate-400">
                                        {t(lang, "auth.user")}
                                    </div>
                                    <div className="truncate font-semibold text-slate-100">
                                        @{shared.auth.username}
                                    </div>
                                </div>
                            </div>
                            <button
                                type="button"
                                onClick={handleLogout}
                                className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2 py-1 text-slate-200 transition hover:bg-rose-600 hover:text-white"
                            >
                                <LogOut className="h-3 w-3" />
                                {t(lang, "auth.logout")}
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
                            {t(lang, "header.limit")}{" "}
                            <strong className="text-indigo-400">{t(lang, "header.minutes")}</strong>
                        </span>
                    </div>
                </header>

                <main className="mx-auto w-full max-w-7xl flex-1 p-4 lg:p-8">{children}</main>
            </div>
        </div>
    );
}
