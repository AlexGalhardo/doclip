import React, { useEffect, useState } from "react";
import { Link, router, usePage } from "@inertiajs/react";
import {
    FolderKanban,
    Library,
    Youtube,
    Twitter,
    MessageSquare,
    Instagram,
    Clapperboard,
    Scissors,
    Timer,
    History,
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
    ChevronLeft,
    ChevronRight,
    ArrowUpCircle,
} from "lucide-react";
import {
    DEFAULT_AUTO_LOGOUT_MINS,
    SharedProps,
    ToastItem,
    dismissToast,
    pushToast,
    subscribeToasts,
} from "../types";
import { normalizeLang, t } from "../i18n";
import { useDisplayProfile } from "../display";
import { useAccent } from "../accent";
import { closeSession, isSessionPlaying, miniKind, usePlayerSession } from "../playerSession";

interface AppLayoutProps {
    active: string;
    title: string;
    subtitle?: string;
    headerActions?: React.ReactNode;
    children: React.ReactNode;
}

export function AppLayout({ active, title, subtitle, headerActions, children }: AppLayoutProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
    const [sideMin, setSideMin] = useState<boolean>(Boolean(shared.prefs?.side_min));
    const [toasts, setToasts] = useState<ToastItem[]>([]);
    const [remoteUpdate, setRemoteUpdate] = useState<{
        tag_name: string;
        version: string;
        html_url: string;
        download_url: string;
    } | null>(null);

    useEffect(() => {
        if (typeof shared.prefs?.side_min === "boolean") {
            setSideMin(shared.prefs.side_min);
        }
    }, [shared.prefs?.side_min]);

    const toggleSidebar = async () => {
        const next = !sideMin;
        setSideMin(next);
        try {
            await fetch("/api/v1/prefs", {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ side_min: next }),
            });
        } catch {
            // keep local state
        }
    };

    // Automatic background monitor/viewport detection -> adaptive typography + layout tokens.
    const display = useDisplayProfile();
    useAccent(shared);
    const zoomPct = shared.prefs?.zoom_pct ?? 100;
    const theme = shared.prefs?.theme ?? "dark";
    const lang = normalizeLang(shared.prefs?.lang);
    const dark = theme !== "light";

    // Reserve the room taken by the mini player so it never hides page content.
    const mini = miniKind(usePlayerSession());
    const miniPadding = mini === "audio" ? "pb-24" : mini === "video" ? "pb-80" : "";
    const sidebarWidth = sideMin ? display.sidebarMinPx : display.sidebarPx;

    useEffect(() => {
        document.documentElement.style.setProperty("--app-sidebar-w", `${sidebarWidth}px`);
    }, [sidebarWidth]);

    const navLinks = [
        { id: "vault", label: t(lang, "nav.home"), href: "/vault", icon: FolderKanban },
        { id: "library", label: t(lang, "nav.library"), href: "/biblioteca", icon: Library },
        { id: "youtube", label: "YouTube", href: "/download/youtube", icon: Youtube },
        { id: "x", label: "X.com", href: "/download/x", icon: Twitter },
        { id: "reddit", label: "Reddit", href: "/download/reddit", icon: MessageSquare },
        { id: "instagram", label: "Instagram", href: "/download/instagram", icon: Instagram },
        { id: "tiktok", label: "TikTok", href: "/download/tiktok", icon: Clapperboard },
        { id: "edit", label: t(lang, "nav.edit_video"), href: "/edit-video", icon: Scissors },
        { id: "split60", label: t(lang, "nav.split60"), href: "/split-60s", icon: Timer },
        { id: "history", label: t(lang, "nav.history"), href: "/historico", icon: History },
    ];

    useEffect(() => subscribeToasts(setToasts), []);

    // Auto-upgrade check against public GitHub Releases (`latest`) at session start + every 1 hour
    useEffect(() => {
        const enabled = shared.prefs?.auto_upgrade !== false;
        if (!enabled) {
            setRemoteUpdate(null);
            return;
        }
        const ONE_HOUR_MS = 3600 * 1000;
        const CACHE_KEY = "doclip_github_latest_update_v1";
        let cancelled = false;

        const runCheck = async (ignoreSessionCache: boolean) => {
            if (!ignoreSessionCache) {
                try {
                    const raw = sessionStorage.getItem(CACHE_KEY);
                    if (raw) {
                        const parsed = JSON.parse(raw);
                        if (Date.now() - Number(parsed.checkedAt || 0) < ONE_HOUR_MS) {
                            if (!cancelled) setRemoteUpdate(parsed.latest ?? null);
                            return;
                        }
                    }
                } catch {
                    // ignore storage errors
                }
            }
            try {
                const res = await fetch("/api/v1/updates/check");
                if (!res.ok) return;
                const data = await res.json();
                const latest = data.update_available && data.latest ? data.latest : null;
                if (!cancelled) setRemoteUpdate(latest);
                try {
                    sessionStorage.setItem(
                        CACHE_KEY,
                        JSON.stringify({ checkedAt: Date.now(), latest })
                    );
                } catch {
                    // ignore storage errors
                }
            } catch {
                // ignore offline errors
            }
        };

        runCheck(false);
        const timer = window.setInterval(() => {
            runCheck(true);
        }, ONE_HOUR_MS);
        return () => {
            cancelled = true;
            window.clearInterval(timer);
        };
    }, [shared.prefs?.auto_upgrade]);

    // Auto-logout inactivity watchdog (default 30 min; 0 = Never)
    useEffect(() => {
        if (!shared.auth) return;
        const mins = shared.prefs?.auto_logout_mins ?? DEFAULT_AUTO_LOGOUT_MINS;
        if (!mins || mins <= 0) return;
        const timeoutMs = mins * 60 * 1000;
        let lastActive = Date.now();
        let triggered = false;

        const touch = () => {
            lastActive = Date.now();
        };
        const events: Array<keyof WindowEventMap> = [
            "mousemove",
            "mousedown",
            "keydown",
            "touchstart",
            "scroll",
            "click",
        ];
        events.forEach((ev) => window.addEventListener(ev, touch, { passive: true }));

        const interval = window.setInterval(() => {
            if (isSessionPlaying()) touch();
            if (!triggered && Date.now() - lastActive >= timeoutMs) {
                triggered = true;
                closeSession();
                router.post("/logout");
            }
        }, 15_000);

        return () => {
            events.forEach((ev) => window.removeEventListener(ev, touch));
            window.clearInterval(interval);
        };
    }, [shared.auth, shared.prefs?.auto_logout_mins]);

    useEffect(() => {
        if (shared.flash?.success) pushToast("success", shared.flash.success);
        if (shared.flash?.error) pushToast("error", shared.flash.error);
    }, [shared.flash?.success, shared.flash?.error]);

    useEffect(() => {
        const pxSize = (display.baseFontPx * zoomPct) / 100;
        document.documentElement.style.fontSize = `${pxSize}px`;
        document.documentElement.dataset.displayTier = display.tier;
        if (!dark) {
            document.documentElement.classList.remove("dark");
        } else {
            document.documentElement.classList.add("dark");
        }
    }, [zoomPct, dark, display.baseFontPx, display.tier]);

    const handleLogout = () => {
        closeSession();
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
                            {toast.action && (
                                <a
                                    href={toast.action.href}
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    onClick={() => dismissToast(toast.id)}
                                    className="shrink-0 rounded bg-black/20 px-2 py-0.5 font-bold underline hover:bg-black/30"
                                >
                                    {toast.action.label}
                                </a>
                            )}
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

            {/* Collapsible Sidebar (Task 3 + Official Icon + Patrimonio footer) */}
            <aside
                className={`${
                    mobileMenuOpen ? "fixed inset-y-0 left-0 z-50 flex" : "hidden lg:flex"
                } shrink-0 flex-col border-r border-slate-800/80 bg-slate-900/95 text-slate-100 backdrop-blur transition-all duration-150`}
                style={{ width: sidebarWidth }}
            >
                <div
                    className={`flex items-center border-b border-slate-800 px-3 py-4 ${
                        sideMin ? "flex-col gap-2" : "justify-between px-4"
                    }`}
                >
                    <Link href="/vault" className="flex items-center gap-3">
                        <img
                            src="/logo.png"
                            alt="DoClip"
                            className="h-9 w-9 shrink-0 rounded-xl object-contain"
                        />
                        {!sideMin && (
                            <div className="text-base font-bold tracking-tight text-white">
                                DoClip
                            </div>
                        )}
                    </Link>
                    <div className="flex items-center gap-1">
                        <button
                            type="button"
                            onClick={toggleSidebar}
                            title={sideMin ? "Expand sidebar" : "Collapse sidebar"}
                            className="hidden rounded-lg p-1.5 text-slate-400 transition hover:bg-slate-800 hover:text-white lg:inline-flex"
                        >
                            {sideMin ? (
                                <ChevronRight className="h-4 w-4" />
                            ) : (
                                <ChevronLeft className="h-4 w-4" />
                            )}
                        </button>
                        <button
                            type="button"
                            className="rounded-lg p-1 text-slate-400 hover:bg-slate-800 lg:hidden"
                            onClick={() => setMobileMenuOpen(false)}
                        >
                            <X className="h-5 w-5" />
                        </button>
                    </div>
                </div>

                <nav className="flex-1 space-y-1 overflow-y-auto px-2.5 py-4">
                    {navLinks.map((item) => {
                        const Icon = item.icon;
                        const isActive = active === item.id;
                        return (
                            <Link
                                key={item.id}
                                href={item.href}
                                title={item.label}
                                onClick={() => setMobileMenuOpen(false)}
                                className={`flex items-center rounded-xl py-2.5 text-sm font-medium transition ${
                                    sideMin ? "justify-center px-2" : "gap-3 px-3"
                                } ${
                                    isActive
                                        ? "bg-indigo-600 text-white shadow-md shadow-indigo-950/50"
                                        : "text-slate-300 hover:bg-slate-800/80 hover:text-white"
                                }`}
                            >
                                <Icon className="h-4 w-4 shrink-0" />
                                {!sideMin && <span>{item.label}</span>}
                            </Link>
                        );
                    })}
                </nav>

                {/* Eye-catching vibrant orange GitHub Release update alert in sidebar */}
                {remoteUpdate && (
                    <div className="px-2.5 pb-2">
                        {sideMin ? (
                            <a
                                href={remoteUpdate.download_url || remoteUpdate.html_url}
                                target="_blank"
                                rel="noopener noreferrer"
                                title={`${t(lang, "upd.available_title")} ${remoteUpdate.tag_name} — ${t(lang, "upd.cta")}`}
                                className="flex items-center justify-center rounded-xl bg-orange-500 py-2.5 text-white shadow-lg shadow-orange-950/50 transition hover:bg-orange-600"
                            >
                                <ArrowUpCircle className="h-5 w-5" />
                            </a>
                        ) : (
                            <div className="rounded-xl border-2 border-orange-500 bg-orange-500/15 p-3 shadow-lg shadow-orange-950/30">
                                <div className="flex items-center justify-between gap-1.5">
                                    <span className="text-xs font-extrabold text-orange-400">
                                        {t(lang, "upd.available_title")}
                                    </span>
                                    <span className="rounded-full bg-orange-500 px-2 py-0.5 text-[10px] font-extrabold text-white">
                                        {remoteUpdate.tag_name}
                                    </span>
                                </div>
                                <p className="mt-1 text-[11px] leading-snug text-orange-200/90">
                                    {t(lang, "upd.available_body")}
                                </p>
                                <a
                                    href={remoteUpdate.download_url || remoteUpdate.html_url}
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    className="mt-2.5 flex w-full items-center justify-center gap-1.5 rounded-lg bg-orange-500 px-3 py-1.5 text-xs font-extrabold text-white shadow transition hover:bg-orange-600"
                                >
                                    <ArrowUpCircle className="h-4 w-4" />
                                    {t(lang, "upd.cta")}
                                </a>
                            </div>
                        )}
                    </div>
                )}

                {/* Patrimonio-style sidebar footer with <hr/>, Settings link, Theme toggle, User+Logout (NO Build badge) */}
                <div className="space-y-1.5 px-2.5 pb-4">
                    <hr className="mb-3 border-slate-800" />
                    <Link
                        href="/configuracoes"
                        title={t(lang, "nav.settings")}
                        onClick={() => setMobileMenuOpen(false)}
                        className={`flex items-center rounded-xl py-2 text-sm font-medium transition ${
                            sideMin ? "justify-center px-2" : "gap-3 px-3"
                        } ${
                            active === "settings"
                                ? "bg-indigo-600 text-white shadow-md"
                                : "text-slate-300 hover:bg-slate-800/80 hover:text-white"
                        }`}
                    >
                        <Settings className="h-4 w-4 shrink-0" />
                        {!sideMin && <span>{t(lang, "nav.settings")}</span>}
                    </Link>
                    <button
                        type="button"
                        onClick={toggleTheme}
                        title={dark ? t(lang, "theme.light") : t(lang, "theme.dark")}
                        className={`flex w-full items-center rounded-xl py-2 text-sm font-medium text-slate-300 transition hover:bg-slate-800/80 hover:text-white ${
                            sideMin ? "justify-center px-2" : "gap-3 px-3"
                        }`}
                    >
                        {dark ? (
                            <Sun className="h-4 w-4 shrink-0" />
                        ) : (
                            <Moon className="h-4 w-4 shrink-0" />
                        )}
                        {!sideMin && (
                            <span>{dark ? t(lang, "theme.light") : t(lang, "theme.dark")}</span>
                        )}
                    </button>

                    {shared.auth && !sideMin && (
                        <div className="mt-2 flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/70 px-3 py-2 text-xs">
                            <div className="flex min-w-0 items-center gap-2">
                                <UserCircle className="h-4 w-4 shrink-0 text-indigo-400" />
                                <span className="truncate font-semibold text-slate-100">
                                    {shared.auth.username}
                                </span>
                            </div>
                            <button
                                type="button"
                                onClick={handleLogout}
                                className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 px-2 py-1 text-slate-200 transition hover:bg-rose-600 hover:text-white"
                            >
                                <LogOut className="h-3 w-3" />
                                {t(lang, "auth.logout")}
                            </button>
                        </div>
                    )}
                    {shared.auth && sideMin && (
                        <button
                            type="button"
                            onClick={handleLogout}
                            title={t(lang, "auth.logout")}
                            className="mt-1 flex w-full items-center justify-center rounded-xl border border-slate-700 py-2 text-slate-200 transition hover:bg-rose-600 hover:text-white"
                        >
                            <LogOut className="h-4 w-4" />
                        </button>
                    )}
                    <div className="pt-1 text-center text-[11px] text-slate-400">
                        {sideMin
                            ? `v${shared.app_version ?? "0.14.0"}`
                            : `Build ${shared.app_version ?? "0.14.0"}`}
                    </div>
                </div>
            </aside>

            {/* Main area */}
            <div className={`flex min-w-0 flex-1 flex-col ${miniPadding}`}>
                <header className="sticky top-0 z-30 flex flex-wrap items-center justify-between gap-3 border-b border-slate-800/80 bg-slate-950/90 px-4 py-3.5 text-white backdrop-blur lg:px-8">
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
                    {headerActions ? (
                        <div className="flex flex-wrap items-center gap-2">{headerActions}</div>
                    ) : (
                        <div className="hidden items-center gap-2 sm:flex">
                            <span className="rounded-full border border-slate-800 bg-slate-900 px-3 py-1 text-xs text-slate-400">
                                Zoom: <strong className="text-slate-200">{zoomPct}%</strong>
                            </span>
                            <span className="rounded-full border border-slate-800 bg-slate-900 px-3 py-1 text-xs text-slate-400">
                                {t(lang, "header.limit")}{" "}
                                <strong className="text-indigo-400">
                                    {t(lang, "header.minutes")}
                                </strong>
                            </span>
                        </div>
                    )}
                </header>

                <main
                    className="mx-auto w-full flex-1"
                    style={{ maxWidth: display.contentMaxPx, padding: display.pagePadPx }}
                >
                    {children}
                </main>
            </div>
        </div>
    );
}
