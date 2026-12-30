import React, { useEffect, useState } from "react";
import { Link, router, usePage } from "@inertiajs/react";
import {
    ArrowLeft,
    ArrowUpCircle,
    BookOpen,
    Bug,
    Captions,
    Download,
    ExternalLink,
    History,
    Library,
    LogOut,
    Menu as MenuIcon,
    Moon,
    PanelLeftClose,
    PanelLeftOpen,
    Repeat,
    Scale,
    Scissors,
    Settings,
    Sparkles,
    Sun,
    Timer,
    X,
    type LucideIcon,
} from "lucide-react";
import {
    DEFAULT_AUTO_LOGOUT_MINS,
    SharedProps,
    pushToast,
    setSessionDeleteEnabled,
} from "../types";
import { normalizeLang, t } from "../i18n";
import { sidebarWidth, useDisplayProfile } from "../display";
import { useAccent } from "../accent";
import { closeSession, isSessionPlaying, miniKind, usePlayerSession } from "../playerSession";
import { UpdateReply, apiFetch, apiJson, jsonBody, showError } from "../api";
import { Toasts } from "./Toasts";
import { IconButton, buttonClass } from "./ui/Button";
import { Handle } from "./ui/Panel";
import { StatusBar } from "./ui/StatusBar";
import { cx } from "./ui/cx";

function signOut(): void {
    closeSession();
    // The page is not reloaded, so whoever signs in next would inherit the permission to delete.
    setSessionDeleteEnabled(false);
    router.post("/logout");
}

export type NavId =
    | "library"
    | "download"
    | "edit"
    | "split60"
    | "convert"
    | "transcribe"
    | "history"
    | "settings"
    | "changelog"
    | "learn"
    | "licenses"
    | "report_bug";

const NAV_HISTORY_KEY = "doclip_nav_history_v1";

function recordNavPath(path: string): string[] {
    try {
        const raw = sessionStorage.getItem(NAV_HISTORY_KEY);
        const parsed = raw ? (JSON.parse(raw) as unknown) : [];
        const stack = Array.isArray(parsed)
            ? parsed.filter((p): p is string => typeof p === "string")
            : [];
        if (stack[stack.length - 1] !== path) {
            stack.push(path);
            if (stack.length > 50) stack.shift();
            sessionStorage.setItem(NAV_HISTORY_KEY, JSON.stringify(stack));
        }
        return stack;
    } catch {
        return [path];
    }
}

function goBackInHistory(): void {
    try {
        const raw = sessionStorage.getItem(NAV_HISTORY_KEY);
        const parsed = raw ? (JSON.parse(raw) as unknown) : [];
        const stack = Array.isArray(parsed)
            ? parsed.filter((p): p is string => typeof p === "string")
            : [];
        if (stack.length > 1) {
            stack.pop();
            const target = stack[stack.length - 1];
            sessionStorage.setItem(NAV_HISTORY_KEY, JSON.stringify(stack));
            if (target) {
                router.visit(target);
                return;
            }
        }
    } catch {
        // fall back to browser history
    }
    if (window.history.length > 1) {
        window.history.back();
    } else {
        router.visit("/biblioteca");
    }
}

/** One line of the sidebar. */
function sideRowClass(collapsed: boolean): string {
    return cx(
        "relative flex h-[2.875rem] shrink-0 items-center gap-3 rounded-control text-body",
        collapsed ? "justify-center" : "pr-1.5 pl-4"
    );
}

function NavItem({
    href,
    icon: Icon,
    label,
    active,
    collapsed,
    onClick,
}: {
    href: string;
    icon: LucideIcon;
    label: string;
    active: boolean;
    collapsed: boolean;
    onClick: () => void;
}): React.JSX.Element {
    return (
        <Link
            href={href}
            onClick={onClick}
            aria-current={active ? "page" : undefined}
            title={collapsed ? label : undefined}
            aria-label={collapsed ? label : undefined}
            className={cx(
                sideRowClass(collapsed),
                active ? "bg-accent-soft font-semibold text-fg" : "text-muted hover:bg-raised hover:text-fg"
            )}
        >
            {active && <Handle />}
            <Icon aria-hidden="true" className={cx("size-[1.375rem] shrink-0", active && "text-accent")} />
            {!collapsed && <span className="truncate">{label}</span>}
        </Link>
    );
}

interface AvailableUpdate {
    tag_name: string;
    version?: string;
    html_url?: string;
    download_url?: string;
}

/** The newer release on GitHub, asked at the start of the session and every hour. */
function useAvailableUpdate(enabled: boolean): AvailableUpdate | null {
    const [update, setUpdate] = useState<AvailableUpdate | null>(null);

    useEffect(() => {
        if (!enabled) {
            setUpdate(null);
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
                            if (!cancelled) setUpdate(parsed.latest ?? null);
                            return;
                        }
                    }
                } catch {
                    // ignore storage errors
                }
            }
            try {
                const data = await apiJson<UpdateReply>("/api/v1/updates/check");
                const latest = data.update_available && data.latest ? data.latest : null;
                if (!cancelled) setUpdate(latest);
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
    }, [enabled]);

    return update;
}

/** Signs out after the time without activity chosen in Settings (0 is never). */
function useAutoLogout(signedIn: boolean, mins: number): void {
    useEffect(() => {
        if (!signedIn || mins <= 0) return;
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
                signOut();
            }
        }, 15_000);

        return () => {
            events.forEach((ev) => window.removeEventListener(ev, touch));
            window.clearInterval(interval);
        };
    }, [signedIn, mins]);
}

interface AppLayoutProps {
    active: NavId;
    title: string;
    subtitle?: string;
    headerActions?: React.ReactNode;
    /** Replaces the title and the actions. */
    header?: React.ReactNode;
    /** The screen is as tall as the window and scrolls inside its panels. */
    fill?: boolean;
    children: React.ReactNode;
}

export function AppLayout({
    active,
    title,
    subtitle,
    headerActions,
    header,
    fill = false,
    children,
}: AppLayoutProps) {
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const [drawerOpen, setDrawerOpen] = useState(false);
    const [sideMin, setSideMin] = useState<boolean>(Boolean(shared.prefs?.side_min));

    useEffect(() => {
        if (typeof shared.prefs?.side_min === "boolean") {
            setSideMin(shared.prefs.side_min);
        }
    }, [shared.prefs?.side_min]);

    const toggleSidebar = async () => {
        const next = !sideMin;
        setSideMin(next);
        try {
            await apiFetch("/api/v1/prefs", jsonBody("PUT", { side_min: next }));
        } catch {
            // keep local state
        }
    };

    const display = useDisplayProfile();
    useAccent(shared);
    const zoomPct = shared.prefs?.zoom_pct ?? 100;
    const dark = (shared.prefs?.theme ?? "dark") !== "light";
    const lang = normalizeLang(shared.prefs?.lang);

    // Room for the mini player, so it never hides the end of a page. The screens that fill the
    // window reach the bottom and leave the room of the floating video inside their panels.
    const mini = miniKind(usePlayerSession());
    const miniPadding = mini === "audio" ? "pb-24" : mini === "video" && !fill ? "pb-80" : "";
    const miniRoom = mini === "video" ? ({ "--mini-room": "20rem" } as React.CSSProperties) : undefined;
    const sidebarPx = sidebarWidth(display, sideMin, zoomPct);

    useEffect(() => {
        document.documentElement.style.setProperty("--app-sidebar-w", `${sidebarPx}px`);
    }, [sidebarPx]);

    const update = useAvailableUpdate(shared.prefs?.auto_upgrade !== false);
    useAutoLogout(
        Boolean(shared.auth),
        shared.prefs?.auto_logout_mins ?? DEFAULT_AUTO_LOGOUT_MINS
    );

    useEffect(() => {
        if (shared.flash?.success) pushToast("success", shared.flash.success);
        if (shared.flash?.error) pushToast("error", shared.flash.error);
    }, [shared.flash?.success, shared.flash?.error]);

    useEffect(() => {
        const pxSize = (display.baseFontPx * zoomPct) / 100;
        document.documentElement.style.fontSize = `${pxSize}px`;
        document.documentElement.dataset.displayTier = display.tier;
        document.documentElement.classList.toggle("dark", dark);
    }, [zoomPct, dark, display.baseFontPx, display.tier]);

    const toggleTheme = async () => {
        try {
            await apiJson("/api/v1/prefs", jsonBody("PUT", { theme: dark ? "light" : "dark" }));
            router.reload({ only: ["prefs"] });
        } catch (error) {
            showError(lang, error);
        }
    };

    const main: { id: NavId; label: string; href: string; icon: LucideIcon }[] = [
        { id: "library", label: t(lang, "nav.library"), href: "/biblioteca", icon: Library },
        { id: "download", label: t(lang, "nav.download"), href: "/download", icon: Download },
        { id: "edit", label: t(lang, "nav.edit_video"), href: "/edit-video", icon: Scissors },
        { id: "split60", label: t(lang, "nav.split60"), href: "/split-60s", icon: Timer },
        { id: "convert", label: t(lang, "nav.convert"), href: "/convert", icon: Repeat },
        { id: "transcribe", label: t(lang, "nav.transcribe"), href: "/transcribe", icon: Captions },
    ];
    const ecosystem = [
        { label: "Toolsusy", href: "https://alexgalhardo.github.io/toolsusy/" },
        { label: "Stuarty", href: "https://stuarty.com/" },
    ];
    const [canGoBack, setCanGoBack] = useState(false);
    useEffect(() => {
        const current = window.location.pathname + window.location.search;
        const stack = recordNavPath(current);
        setCanGoBack(stack.length > 1 || window.history.length > 1);
    }, [active]);
    const navProps = { collapsed: sideMin, onClick: () => setDrawerOpen(false) };
    const username = shared.auth?.username ?? "";
    const themeLabel = t(lang, dark ? "theme.light" : "theme.dark");
    const ThemeIcon = dark ? Sun : Moon;
    const updateLabel = update ? `${t(lang, "upd.cta_to")} ${update.version ?? update.tag_name}` : "";

    return (
        <div className={cx("flex bg-canvas text-fg", fill ? "h-dvh" : "min-h-dvh")}>
            <Toasts lang={lang} />

            <aside
                className={cx(
                    "shrink-0 flex-col gap-1 overflow-y-auto border-r border-line bg-side px-3 py-5",
                    drawerOpen ? "fixed inset-y-0 left-0 z-50 flex" : "hidden lg:sticky lg:top-0 lg:flex lg:h-dvh"
                )}
                style={{ width: sidebarPx }}
            >
                <div
                    className={cx(
                        "mb-5 flex shrink-0 items-center gap-2",
                        sideMin ? "flex-col" : "justify-between pl-2"
                    )}
                >
                    <Link href="/biblioteca" className="flex min-w-0 items-center gap-3 rounded-control">
                        <img
                            src="/logo.png"
                            alt={sideMin ? "DoClip" : ""}
                            className="size-9 shrink-0 object-contain"
                        />
                        {!sideMin && <span className="truncate text-section font-bold">DoClip</span>}
                    </Link>
                    <IconButton
                        size="sm"
                        label={t(lang, sideMin ? "shell.expand" : "shell.collapse")}
                        icon={sideMin ? PanelLeftOpen : PanelLeftClose}
                        onClick={toggleSidebar}
                        className="hidden lg:inline-flex"
                    />
                    <IconButton
                        size="sm"
                        label={t(lang, "shell.close_menu")}
                        icon={X}
                        onClick={() => setDrawerOpen(false)}
                        className="lg:hidden"
                    />
                </div>

                <nav aria-label={t(lang, "shell.menu")} className="flex flex-col gap-1">
                    {main.map(({ id, ...item }) => (
                        <NavItem key={id} {...item} {...navProps} active={active === id} />
                    ))}
                </nav>

                <hr className="my-2 border-line" />

                <nav aria-label="Ecosystem" className="flex flex-col gap-1">
                    {ecosystem.map((item) => (
                        <a
                            key={item.href}
                            href={item.href}
                            target="_blank"
                            rel="noopener noreferrer"
                            title={sideMin ? item.label : undefined}
                            aria-label={sideMin ? item.label : undefined}
                            className={cx(
                                sideRowClass(sideMin),
                                "text-muted hover:bg-raised hover:text-fg"
                            )}
                        >
                            <ExternalLink aria-hidden="true" className="size-[1.25rem] shrink-0" />
                            {!sideMin && <span className="truncate">{item.label}</span>}
                        </a>
                    ))}
                </nav>

                <div className="min-h-3 flex-1" />

                <hr className="my-2 border-line" />

                {update && (
                    <a
                        href={update.download_url || update.html_url}
                        target="_blank"
                        rel="noopener noreferrer"
                        title={updateLabel}
                        aria-label={updateLabel}
                        className="flex h-button shrink-0 items-center justify-center gap-2 rounded-control bg-warn-soft px-2 text-support font-semibold text-warn motion-safe:animate-pulse"
                    >
                        <ArrowUpCircle aria-hidden="true" className="size-5 shrink-0" />
                        {!sideMin && <span className="truncate">{updateLabel}</span>}
                    </a>
                )}
                <NavItem
                    href="/historico"
                    icon={History}
                    label={t(lang, "nav.history")}
                    active={active === "history"}
                    {...navProps}
                />
                <NavItem
                    href="/learn"
                    icon={BookOpen}
                    label={t(lang, "nav.learn")}
                    active={active === "learn"}
                    {...navProps}
                />
                <NavItem
                    href="/changelog"
                    icon={Sparkles}
                    label={t(lang, "nav.changelog")}
                    active={active === "changelog"}
                    {...navProps}
                />
                <NavItem
                    href="/licenses"
                    icon={Scale}
                    label={t(lang, "nav.licenses")}
                    active={active === "licenses"}
                    {...navProps}
                />
                <NavItem
                    href="/report-bug"
                    icon={Bug}
                    label={t(lang, "nav.report_bug")}
                    active={active === "report_bug"}
                    {...navProps}
                />
                <NavItem
                    href="/configuracoes"
                    icon={Settings}
                    label={t(lang, "nav.settings")}
                    active={active === "settings"}
                    {...navProps}
                />

                <button
                    type="button"
                    onClick={() => void toggleTheme()}
                    title={sideMin ? themeLabel : undefined}
                    aria-label={sideMin ? themeLabel : undefined}
                    className={cx(sideRowClass(sideMin), "cursor-pointer text-muted hover:bg-raised hover:text-fg")}
                >
                    <ThemeIcon aria-hidden="true" className="size-[1.375rem] shrink-0" />
                    {!sideMin && <span className="truncate">{themeLabel}</span>}
                </button>

                {shared.auth && (
                    <div
                        className={cx(
                            "mt-2 flex shrink-0 items-center gap-3 border-t border-line pt-3",
                            sideMin ? "justify-center" : "pl-2"
                        )}
                    >
                        {!sideMin && (
                            <>
                                <span
                                    aria-hidden="true"
                                    className="flex size-9 shrink-0 items-center justify-center rounded-full bg-raised text-body font-semibold uppercase"
                                >
                                    {username.slice(0, 1)}
                                </span>
                                <span className="min-w-0 flex-1">
                                    <span className="block truncate text-body font-semibold" title={username}>
                                        {username}
                                    </span>
                                    <span className="block truncate text-label text-dim">
                                        v{shared.app_version}
                                    </span>
                                </span>
                            </>
                        )}
                        <IconButton
                            size="sm"
                            icon={LogOut}
                            label={t(lang, "auth.logout")}
                            onClick={signOut}
                        />
                    </div>
                )}
            </aside>

            <div className={cx("flex min-h-0 min-w-0 flex-1 flex-col", miniPadding)} style={miniRoom}>
                <header
                    className={cx(
                        "flex shrink-0 flex-wrap items-center gap-3 px-4 pt-5 pb-4 xl:px-5",
                        !fill && "sticky top-0 z-30 bg-canvas"
                    )}
                >
                    <IconButton
                        label={t(lang, "shell.open_menu")}
                        icon={MenuIcon}
                        onClick={() => setDrawerOpen(true)}
                        className="lg:hidden"
                    />
                    <IconButton
                        size="sm"
                        label={t(lang, "nav.go_back")}
                        icon={ArrowLeft}
                        disabled={!canGoBack}
                        onClick={goBackInHistory}
                    />
                    {header ?? (
                        <>
                            <div className="min-w-0 flex-1">
                                <h1 className="text-title leading-tight font-bold">{title}</h1>
                                {subtitle && <p className="text-support text-muted">{subtitle}</p>}
                            </div>
                            {headerActions && (
                                <div className="flex flex-wrap items-center gap-2">{headerActions}</div>
                            )}
                        </>
                    )}
                </header>

                {shared.auth?.default_password && (
                    <div className="shrink-0 px-4 pb-3 xl:px-5">
                        <StatusBar
                            tone="warn"
                            action={
                                <Link
                                    href="/configuracoes#account"
                                    className={buttonClass("secondary", "sm")}
                                >
                                    {t(lang, "cfg.password_save")}
                                </Link>
                            }
                        >
                            {t(lang, "cfg.default_password_notice")}
                        </StatusBar>
                    </div>
                )}

                <main
                    className={cx("w-full min-h-0 flex-1", fill ? "px-4 pb-4 xl:px-5 xl:pb-5" : "mx-auto")}
                    style={
                        fill
                            ? undefined
                            : { maxWidth: display.contentMaxPx, padding: display.pagePadPx }
                    }
                >
                    {children}
                </main>
            </div>
        </div>
    );
}
