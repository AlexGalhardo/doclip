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
    Languages,
    Clock,
    Monitor,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { ErrorReportsCard } from "../components/ErrorReportsCard";
import { TwoFactorCard } from "../components/TwoFactorCard";
import {
    AUTO_LOGOUT_OPTIONS,
    AppPrefs,
    DEFAULT_AUTO_LOGOUT_MINS,
    SharedProps,
    getSessionDeleteEnabled,
    pushToast,
    setSessionDeleteEnabled,
    subscribeSessionDelete,
} from "../types";
import { LANG_OPTIONS, normalizeLang, t } from "../i18n";
import { useDisplayProfile } from "../display";
import { apiFetch } from "../api";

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
    const [installingYtDlp, setInstallingYtDlp] = useState(false);

    const lang = normalizeLang(prefs.lang);
    const display = useDisplayProfile();
    useEffect(() => subscribeSessionDelete(setSessionDelete), []);

    const savePrefs = async (patch: Partial<AppPrefs>, message?: string) => {
        const next = { ...prefs, ...patch };
        setPrefs(next);
        try {
            const resp = await apiFetch("/api/v1/prefs", {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify(patch),
            });
            if (resp.ok) {
                if (message) pushToast("success", message);
                router.reload({ only: ["prefs"] });
            } else {
                pushToast("error", "Failed to save preferences.");
            }
        } catch {
            pushToast("error", "Network error saving preferences.");
        }
    };

    const toggleSessionDelete = () => {
        const next = !sessionDelete;
        setSessionDeleteEnabled(next);
        if (next) {
            pushToast("warning", "Deletion ENABLED for this session only.");
        } else {
            pushToast("success", "Deletion DISABLED for this session (protected).");
        }
    };

    const toggleFullscreen = async () => {
        try {
            if (!document.fullscreenElement) {
                await document.documentElement.requestFullscreen();
                setIsFullscreen(true);
                await savePrefs({ fullscreen: true }, "Fullscreen enabled.");
            } else {
                await document.exitFullscreen();
                setIsFullscreen(false);
                await savePrefs({ fullscreen: false }, "Fullscreen disabled.");
            }
        } catch {
            pushToast("warning", "Browser blocked fullscreen toggle.");
        }
    };

    const copyText = async (label: string, text: string) => {
        try {
            await navigator.clipboard.writeText(text);
            pushToast("success", `${label} copied.`);
        } catch {
            pushToast("warning", "Clipboard unavailable.");
        }
    };

    const handleInstallYtDlp = async () => {
        setInstallingYtDlp(true);
        try {
            const resp = await apiFetch("/api/v1/tools/install-ytdlp", { method: "POST" });
            const data = await resp.json();
            if (!resp.ok) {
                pushToast("error", data.error || "Failed to download yt-dlp.");
            } else {
                pushToast("success", `yt-dlp installed at ${data.path}`);
                router.reload();
            }
        } finally {
            setInstallingYtDlp(false);
        }
    };

    return (
        <AppLayout
            active="settings"
            title={t(lang, "nav.settings")}
            subtitle={t(lang, "sub.settings")}
        >
            <div className="max-w-4xl space-y-5">
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <h2 className="text-base font-bold text-white">
                        {t(lang, "cfg.accent_title")}
                    </h2>
                    <p className="text-xs text-slate-400">{t(lang, "cfg.accent_desc")}</p>
                    <div className="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
                        {shared.accent_swatches.map((swatch) => {
                            const active = (prefs.accent ?? "green") === swatch.code;
                            const color = prefs.theme === "light" ? swatch.light : swatch.dark;
                            return (
                                <button
                                    key={swatch.code}
                                    type="button"
                                    aria-pressed={active}
                                    onClick={() =>
                                        savePrefs(
                                            { accent: swatch.code },
                                            `${t(lang, "cfg.accent_title")}: ${t(lang, `accent.${swatch.code}`)}`
                                        )
                                    }
                                    className="flex flex-col gap-2 rounded-xl border border-slate-700 bg-slate-950 p-3 text-left transition hover:bg-slate-800"
                                    style={active ? { borderColor: color } : undefined}
                                >
                                    <span className="flex items-center justify-between gap-2">
                                        <span
                                            className="h-10 w-10 shrink-0 rounded-full"
                                            style={{ backgroundColor: color }}
                                        />
                                        {active && (
                                            <span className="text-xs font-bold" style={{ color }}>
                                                {t(lang, "cfg.accent_active")}
                                            </span>
                                        )}
                                    </span>
                                    <span className="text-sm font-semibold text-white">
                                        {t(lang, `accent.${swatch.code}`)}
                                    </span>
                                </button>
                            );
                        })}
                    </div>
                </section>

                <TwoFactorCard lang={lang} />

                <ErrorReportsCard
                    lang={lang}
                    enabled={prefs.error_reports !== false}
                    onToggle={(enabled) => void savePrefs({ error_reports: enabled })}
                />

                {/* 0. Language (i18n): English (Default), Português, Español */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-center justify-between gap-4">
                        <div className="flex items-center gap-2">
                            <Languages className="h-5 w-5 text-indigo-400" />
                            <div>
                                <h2 className="text-base font-bold text-white">
                                    {t(lang, "cfg.lang_title")}
                                </h2>
                                <p className="text-xs text-slate-400">
                                    English (default), Português, Español
                                </p>
                            </div>
                        </div>
                        <div className="flex flex-wrap items-center gap-2">
                            {LANG_OPTIONS.map((opt) => (
                                <button
                                    key={opt.code}
                                    type="button"
                                    onClick={() =>
                                        savePrefs({ lang: opt.code }, `Language: ${opt.label}`)
                                    }
                                    className={`rounded-xl px-3.5 py-1.5 text-xs font-semibold transition ${
                                        lang === opt.code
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

                {/* 0b. Auto-logout inactivity timer dropdown */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-center justify-between gap-4">
                        <div className="flex items-center gap-2.5">
                            <Clock className="h-5 w-5 text-indigo-400" />
                            <div>
                                <h2 className="text-base font-bold text-white">
                                    {t(lang, "cfg.auto_logout_title")}
                                </h2>
                                <p className="text-xs text-slate-400">
                                    {t(lang, "cfg.auto_logout_desc")}
                                </p>
                            </div>
                        </div>
                        <select
                            aria-label={t(lang, "cfg.auto_logout_title")}
                            value={prefs.auto_logout_mins ?? DEFAULT_AUTO_LOGOUT_MINS}
                            onChange={(e) => {
                                const mins = Number(e.target.value);
                                const labelMap: Record<number, string> = {
                                    0: t(lang, "cfg.auto_logout_never"),
                                    5: t(lang, "cfg.auto_logout_5m"),
                                    15: t(lang, "cfg.auto_logout_15m"),
                                    30: t(lang, "cfg.auto_logout_30m"),
                                    60: t(lang, "cfg.auto_logout_60m"),
                                };
                                savePrefs(
                                    { auto_logout_mins: mins },
                                    `${t(lang, "cfg.auto_logout_title")}: ${labelMap[mins] ?? `${mins}m`}`
                                );
                            }}
                            className="min-w-[180px] rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 text-xs font-semibold text-slate-100 outline-none focus:border-indigo-500"
                        >
                            {AUTO_LOGOUT_OPTIONS.map((opt) => (
                                <option key={opt} value={opt}>
                                    {opt === 0
                                        ? t(lang, "cfg.auto_logout_never")
                                        : opt === 5
                                          ? t(lang, "cfg.auto_logout_5m")
                                          : opt === 15
                                            ? t(lang, "cfg.auto_logout_15m")
                                            : opt === 30
                                              ? t(lang, "cfg.auto_logout_30m")
                                              : t(lang, "cfg.auto_logout_60m")}
                                </option>
                            ))}
                        </select>
                    </div>
                </section>

                {/* 0c. Auto Display Profile (background monitor/viewport detection) */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-center justify-between gap-4">
                        <div className="flex items-center gap-2.5">
                            <Monitor className="h-5 w-5 text-indigo-400" />
                            <div>
                                <h2 className="text-base font-bold text-white">
                                    {t(lang, "cfg.display_profile")}
                                </h2>
                                <p className="text-xs text-slate-400">
                                    {t(lang, "cfg.display_profile_desc")}
                                </p>
                            </div>
                        </div>
                        <span className="rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 font-mono text-xs font-semibold text-slate-100">
                            {display.width}×{display.height} · {display.tier.toUpperCase()} ·{" "}
                            {Math.round(display.baseFontPx * 10) / 10}px · sidebar{" "}
                            {Math.round(display.sidebarPx)}px
                        </span>
                    </div>
                </section>

                {/* 1. Session Delete Guard */}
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
                                    {t(lang, "cfg.delete_title")}
                                </h2>
                            </div>
                            <p className="mt-1 text-xs text-slate-400">
                                Disabled by default at startup to prevent accidental deletion.
                            </p>
                        </div>
                        <span
                            className={`rounded-lg px-3 py-1 text-xs font-semibold ${
                                sessionDelete
                                    ? "bg-rose-500/20 text-rose-300"
                                    : "bg-emerald-500/20 text-emerald-300"
                            }`}
                        >
                            {sessionDelete ? "Enabled" : "Disabled · Protected"}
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
                            {sessionDelete ? "Disable in this session" : "Enable in this session"}
                        </button>
                    </div>
                </section>

                {/* 2. Auto-upgrade */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-start justify-between gap-4">
                        <div className="flex-1">
                            <div className="flex items-center gap-2">
                                <RefreshCw className="h-5 w-5 text-indigo-400" />
                                <h2 className="text-base font-bold text-white">
                                    {t(lang, "cfg.upgrade_title")}
                                </h2>
                            </div>
                            <p className="mt-1 text-xs text-slate-400">
                                Build {shared.build_display} ({shared.build_tag}) · Checks GitHub
                                Releases (latest) at session start and every 1 hour.
                            </p>
                        </div>
                        <span
                            className={`rounded-lg px-3 py-1 text-xs font-semibold ${
                                prefs.auto_upgrade
                                    ? "bg-indigo-500/20 text-indigo-300"
                                    : "bg-slate-800 text-slate-400"
                            }`}
                        >
                            {prefs.auto_upgrade ? "Auto-upgrade: ON" : "Auto-upgrade: OFF"}
                        </span>
                    </div>
                    <div className="mt-4 flex flex-wrap items-center gap-2">
                        <button
                            type="button"
                            onClick={() =>
                                savePrefs(
                                    { auto_upgrade: !prefs.auto_upgrade },
                                    !prefs.auto_upgrade
                                        ? "Auto-upgrade enabled (checks GitHub Releases on startup and every 1 hour)."
                                        : "Auto-upgrade disabled."
                                )
                            }
                            className="rounded-xl border border-slate-700 bg-slate-950 px-4 py-2 text-sm font-semibold text-slate-200 hover:bg-slate-800"
                        >
                            {prefs.auto_upgrade ? "Disable auto-upgrade" : "Enable auto-upgrade"}
                        </button>
                        <button
                            type="button"
                            onClick={async () => {
                                try {
                                    const res = await apiFetch("/api/v1/updates/check?force=1");
                                    const data = await res.json();
                                    if (data.update_available && data.latest) {
                                        try {
                                            sessionStorage.setItem(
                                                "doclip_github_latest_update_v1",
                                                JSON.stringify({
                                                    checkedAt: Date.now(),
                                                    latest: data.latest,
                                                })
                                            );
                                        } catch {
                                            // ignore
                                        }
                                        pushToast(
                                            "warning",
                                            `${t(lang, "upd.available_title")}: ${data.latest.tag_name}`
                                        );
                                        router.reload();
                                    } else {
                                        pushToast(
                                            "success",
                                            `Up to date (v${data.current_version ?? shared.app_version ?? "0.14.0"}).`
                                        );
                                    }
                                } catch {
                                    pushToast("error", "Unable to reach GitHub Releases.");
                                }
                            }}
                            className="rounded-xl bg-orange-500 px-4 py-2 text-sm font-bold text-white hover:bg-orange-600"
                        >
                            Check GitHub Releases
                        </button>
                    </div>
                </section>

                {/* 3. Appearance, Fullscreen & Zoom */}
                <section className="rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex flex-wrap items-center justify-between gap-4">
                        <div>
                            <h2 className="text-base font-bold text-white">
                                {t(lang, "cfg.appearance")}
                            </h2>
                            <p className="text-xs text-slate-400">
                                @{shared.auth?.username ?? "alex"} · Build {shared.build_display}
                            </p>
                        </div>
                        <div className="flex flex-wrap items-center gap-2">
                            <button
                                type="button"
                                onClick={() =>
                                    savePrefs(
                                        { theme: prefs.theme === "light" ? "dark" : "light" },
                                        "Theme updated."
                                    )
                                }
                                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-800"
                            >
                                {prefs.theme === "light" ? (
                                    <>
                                        <Moon className="h-3.5 w-3.5" /> {t(lang, "theme.dark")}
                                    </>
                                ) : (
                                    <>
                                        <Sun className="h-3.5 w-3.5" /> {t(lang, "theme.light")}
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
                                {isFullscreen ? "Exit Fullscreen" : "Fullscreen"}
                            </button>
                        </div>
                    </div>

                    <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-slate-800 pt-4">
                        <div className="text-sm font-semibold text-white">Zoom</div>
                        <div className="flex flex-wrap items-center gap-2">
                            {[
                                { pct: 80, label: "-20% (80%)" },
                                { pct: 100, label: "100%" },
                                { pct: 120, label: "+20% (120%)" },
                            ].map((opt) => (
                                <button
                                    key={opt.pct}
                                    type="button"
                                    onClick={() =>
                                        savePrefs({ zoom_pct: opt.pct }, `Zoom: ${opt.pct}%`)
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

                {/* 4. Default folders (exports/, uploads/, shared/doclip.sqlite) */}
                <section className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <div className="flex items-center gap-2">
                        <FolderOpen className="h-5 w-5 text-indigo-400" />
                        <h2 className="text-base font-bold text-white">
                            {t(lang, "cfg.paths_title")}
                        </h2>
                    </div>

                    {[
                        { label: "Vault Videos & Audio (exports/)", value: exports_dir },
                        { label: "Uploads (uploads/)", value: uploads_dir },
                        { label: "Shared SQLite (shared/doclip.sqlite)", value: db_path },
                    ].map((row) => (
                        <div key={row.label} className="space-y-1">
                            <div className="flex items-center justify-between text-xs">
                                <span className="font-semibold text-slate-300">{row.label}</span>
                                <button
                                    type="button"
                                    onClick={() => copyText(row.label, row.value)}
                                    className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1 text-slate-300 hover:bg-slate-800"
                                >
                                    <Copy className="h-3 w-3" /> {t(lang, "btn.copy_path")}
                                </button>
                            </div>
                            <div className="truncate rounded-xl border border-slate-800 bg-slate-950 px-3 py-2 font-mono text-xs text-slate-400">
                                {row.value}
                            </div>
                        </div>
                    ))}
                </section>

                {/* 5. Media tools */}
                <section className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-6">
                    <h2 className="text-base font-bold text-white">{t(lang, "cfg.tools_title")}</h2>
                    <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/70 p-3">
                        <div>
                            <div className="text-sm font-semibold text-white">
                                yt-dlp / youtube-dl
                            </div>
                            <div className="text-xs text-slate-400">
                                {shared.tools?.yt_dlp || "Not found"}
                            </div>
                        </div>
                        {shared.tools?.yt_dlp ? (
                            <span className="inline-flex items-center gap-1 text-xs font-semibold text-emerald-400">
                                <CheckCircle2 className="h-4 w-4" /> OK
                            </span>
                        ) : (
                            <button
                                type="button"
                                disabled={installingYtDlp}
                                onClick={handleInstallYtDlp}
                                className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
                            >
                                <Download className="h-3.5 w-3.5" />
                                {installingYtDlp ? "Downloading..." : "Install yt-dlp"}
                            </button>
                        )}
                    </div>
                    <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/70 p-3">
                        <div>
                            <div className="text-sm font-semibold text-white">FFmpeg / FFprobe</div>
                            <div className="text-xs text-slate-400">
                                {shared.tools?.ffmpeg || "Not found"}
                            </div>
                        </div>
                        {shared.tools?.ffmpeg ? (
                            <span className="inline-flex items-center gap-1 text-xs font-semibold text-emerald-400">
                                <CheckCircle2 className="h-4 w-4" /> OK
                            </span>
                        ) : (
                            <span className="inline-flex items-center gap-1 text-xs font-semibold text-amber-400">
                                <AlertTriangle className="h-4 w-4" /> Missing
                            </span>
                        )}
                    </div>

                    {/* Reddit / Social Auth Cookies */}
                    <div className="space-y-2 rounded-xl border border-slate-800 bg-slate-950/70 p-4">
                        <div className="text-sm font-semibold text-white">
                            {t(lang, "reddit.auth_title")}
                        </div>
                        <ol className="list-decimal space-y-1 pl-4 text-xs text-slate-400">
                            <li>
                                Open reddit.com in Brave, Chrome, Edge, or Firefox and sign in to
                                your account.
                            </li>
                            <li>
                                Install &quot;Get cookies.txt LOCALLY&quot; and export your
                                reddit.com cookies as <code>cookies.txt</code>.
                            </li>
                            <li>
                                Paste the full path to <code>cookies.txt</code> below and save
                                (recommended on Windows — Brave/Chrome/Edge lock their live DB via
                                DPAPI).
                            </li>
                            <li>
                                YouTube, X.com, Instagram, and TikTok always try anonymous downloads
                                first so browser cookies never break them.
                            </li>
                        </ol>
                        <div className="flex flex-wrap items-center gap-2 pt-1">
                            {["", "firefox", "chrome", "edge", "brave"].map((b) => (
                                <button
                                    key={b || "none"}
                                    type="button"
                                    onClick={() =>
                                        savePrefs(
                                            { yt_dlp_cookies_browser: b, yt_dlp_cookies_file: "" },
                                            b ? `Cookies browser: ${b}` : "Cookies browser cleared."
                                        )
                                    }
                                    className={`rounded-xl px-3 py-1.5 text-xs font-semibold transition ${
                                        (prefs.yt_dlp_cookies_browser ?? "") === b &&
                                        !(prefs.yt_dlp_cookies_file ?? "")
                                            ? "bg-indigo-600 text-white"
                                            : "border border-slate-700 bg-slate-900 text-slate-300 hover:bg-slate-800"
                                    }`}
                                >
                                    {b || "none"}
                                </button>
                            ))}
                        </div>
                        <div className="flex items-center gap-2 pt-1">
                            <input
                                type="text"
                                value={prefs.yt_dlp_cookies_file ?? ""}
                                onChange={(e) =>
                                    setPrefs({ ...prefs, yt_dlp_cookies_file: e.target.value })
                                }
                                placeholder="C:\path\to\cookies.txt"
                                className="flex-1 rounded-xl border border-slate-700 bg-slate-900 px-3 py-2 text-xs text-white outline-none focus:border-indigo-500"
                            />
                            <button
                                type="button"
                                onClick={() =>
                                    savePrefs(
                                        {
                                            yt_dlp_cookies_file: prefs.yt_dlp_cookies_file ?? "",
                                            yt_dlp_cookies_browser: "",
                                        },
                                        "Cookies file path saved."
                                    )
                                }
                                className="rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white hover:bg-indigo-500"
                            >
                                {t(lang, "btn.save")}
                            </button>
                        </div>
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
