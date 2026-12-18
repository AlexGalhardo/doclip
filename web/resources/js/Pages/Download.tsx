import React, { useEffect, useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    Download as DownloadIcon,
    Link2,
    Play,
    HardDrive,
    Clock,
    FolderCheck,
    Copy,
    Calendar,
    KeyRound,
    Info,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import {
    Category,
    MediaAsset,
    RemotePreviewInfo,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
    pushToast,
    sanitizeFilename,
} from "../types";
import { normalizeLang, t } from "../i18n";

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
    const { props } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [url, setUrl] = useState("");
    const [customName, setCustomName] = useState("");
    const [format, setFormat] = useState<"mp4" | "mp3">("mp4");
    const [vaultId, setVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);
    const [stage, setStage] = useState<DownloadStage>({ kind: "idle" });
    const [remotePreview, setRemotePreview] = useState<RemotePreviewInfo | null>(null);
    const [previewAsset, setPreviewAsset] = useState<MediaAsset | null>(null);
    const [cookiesFile, setCookiesFile] = useState<string>(shared.prefs?.yt_dlp_cookies_file ?? "");
    const [cookiesBrowser, setCookiesBrowser] = useState<string>(
        shared.prefs?.yt_dlp_cookies_browser ?? ""
    );
    const [showCookies, setShowCookies] = useState<boolean>(platform === "reddit");

    // Reset video preview and form context whenever switching sidebar platform links.
    useEffect(() => {
        setPreviewAsset(null);
        setRemotePreview(null);
        setUrl("");
        setCustomName("");
        setStage({ kind: "idle" });
        setShowCookies(platform === "reddit");
    }, [platform]);

    const saveCookiesPrefs = async (browser: string, file: string) => {
        setCookiesBrowser(browser);
        setCookiesFile(file);
        try {
            const resp = await fetch("/api/v1/prefs", {
                method: "PUT",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    yt_dlp_cookies_browser: browser,
                    yt_dlp_cookies_file: file,
                }),
            });
            if (resp.ok) {
                pushToast("success", "Cookies settings saved.");
                router.reload({ only: ["prefs"] });
            }
        } catch {
            pushToast("error", "Failed to save cookies settings.");
        }
    };

    const selectedVault = useMemo(
        () => vaults.find((v) => v.id === vaultId) ?? vaults[0] ?? null,
        [vaults, vaultId]
    );

    const fullDestinationPath = useMemo(() => {
        if (!selectedVault) return "Create a Vault folder first.";
        const sep = selectedVault.folder_path.includes("\\") ? "\\" : "/";
        const base = selectedVault.folder_path.replace(/[\\/]+$/, "");
        const sub = format === "mp3" ? "audio" : "video";
        const stem = customName.trim() ? sanitizeFilename(customName, "clip") : "<clip_name>";
        return `${base}${sep}${sub}${sep}${stem}.${format}`;
    }, [selectedVault, customName, format]);

    const busy = stage.kind !== "idle";

    const copyDest = async () => {
        try {
            await navigator.clipboard.writeText(fullDestinationPath);
            pushToast("success", "Destination path copied.");
        } catch {
            pushToast("warning", "Clipboard unavailable.");
        }
    };

    const runDownload = async () => {
        if (!url.trim()) {
            pushToast("warning", "Video link is required.");
            return;
        }
        if (!customName.trim() || customName.trim().length < 4 || customName.trim().length > 128) {
            pushToast("warning", "File name must be between 4 and 128 characters.");
            return;
        }

        setRemotePreview(null);
        setStage({ kind: "stage1" });

        try {
            const probeResp = await fetch("/api/v1/downloads/probe", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ platform, url }),
            });
            const probeData = await probeResp.json();
            if (!probeResp.ok) {
                pushToast("error", probeData.error || "Failed to fetch URL preview.");
                setStage({ kind: "idle" });
                return;
            }
            setRemotePreview(probeData as RemotePreviewInfo);
            setStage({ kind: "stage2", percent: 0 });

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
                pushToast("error", startData.error || "Failed to start download.");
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
                    pushToast("error", pollData.error || "Progress polling error.");
                    setRemotePreview(null);
                    setStage({ kind: "idle" });
                    return;
                }
                if (pollData.stage === "downloading") {
                    setStage({ kind: "stage2", percent: Number(pollData.percent || 0) });
                } else if (pollData.stage === "done") {
                    done = true;
                    setRemotePreview(null);
                    setStage({ kind: "idle" });
                    if (pollData.asset) {
                        setPreviewAsset(pollData.asset);
                        pushToast(
                            "success",
                            `Download complete (100%): ${pollData.asset.file_name} (${formatBytes(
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
                    pushToast("error", pollData.error || "Download failed.");
                }
            }
        } catch {
            pushToast("error", "Network error communicating with backend.");
            setRemotePreview(null);
            setStage({ kind: "idle" });
        }
    };

    const handleDownload = async (e: React.FormEvent) => {
        e.preventDefault();
        await runDownload();
    };

    const barPct =
        stage.kind === "stage1"
            ? 20
            : stage.kind === "stage2"
              ? Math.max(5, Math.min(100, stage.percent))
              : 0;

    const headerActions = (
        <>
            {platform === "reddit" && (
                <button
                    type="button"
                    onClick={() => setShowCookies((prev) => !prev)}
                    className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs font-semibold text-slate-100 transition hover:bg-slate-800"
                >
                    <KeyRound className="h-3.5 w-3.5" />
                    {cookiesFile || cookiesBrowser ? "Cookies: Active" : "Cookies: Auto"}
                </button>
            )}
            <button
                type="button"
                disabled={busy || vaults.length === 0}
                onClick={() => void runDownload()}
                className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white shadow-md transition hover:bg-indigo-500 disabled:opacity-50"
            >
                <DownloadIcon className="h-3.5 w-3.5" />
                {stage.kind === "stage1"
                    ? "Inspecting..."
                    : stage.kind === "stage2"
                      ? `Saving ${stage.percent.toFixed(0)}%`
                      : "Save to Vault"}
            </button>
        </>
    );

    return (
        <AppLayout
            active={platform}
            title={`${platform_label} Downloader`}
            subtitle={t(lang, "sub.download")}
            headerActions={headerActions}
        >
            <form onSubmit={handleDownload} className="space-y-5">
                {/* Full-Width URL Command Bar (Clean v0.7.0) */}
                <div className="flex flex-col gap-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-3.5 sm:flex-row sm:items-center">
                    <div className="relative flex-1">
                        <Link2 className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500" />
                        <input
                            type="url"
                            required
                            value={url}
                            title="Paste the full video URL from this platform (maximum 10 minutes duration)"
                            onChange={(e) => setUrl(e.target.value)}
                            placeholder={placeholder}
                            className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2.5 pr-4 pl-10 font-mono text-sm text-white outline-none focus:border-indigo-500"
                        />
                    </div>
                    <button
                        type="submit"
                        disabled={busy || vaults.length === 0}
                        className="inline-flex shrink-0 items-center justify-center gap-2 rounded-xl bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white transition hover:bg-indigo-500 disabled:opacity-50"
                    >
                        <DownloadIcon className="h-4 w-4" />
                        {stage.kind === "stage1"
                            ? "Reading URL..."
                            : stage.kind === "stage2"
                              ? `${stage.percent.toFixed(0)}%`
                              : `Download (.${format})`}
                    </button>
                </div>

                {/* Main 2-Column Split Workbench */}
                <div className="grid gap-5 xl:grid-cols-12">
                    {/* Left Workbench: Save Metadata (Name, Format, Vertical Dropdowns, Path) FIRST -> Video Preview LAST */}
                    <div className="space-y-5 rounded-2xl border border-slate-800 bg-slate-900/70 p-5 xl:col-span-7">
                        {/* 2x2 Structured Form Grid */}
                        <div className="grid gap-4 sm:grid-cols-2">
                            <div>
                                <div className="mb-1.5 flex items-center gap-1.5">
                                    <label className="block text-xs font-medium text-slate-400">
                                        {t(lang, "dl.name_label")}
                                    </label>
                                    <span
                                        title={t(lang, "dl.name_tooltip")}
                                        aria-label={t(lang, "dl.name_tooltip")}
                                        className="inline-flex cursor-help items-center text-slate-400 hover:text-slate-200"
                                    >
                                        <Info className="h-3.5 w-3.5" />
                                    </span>
                                </div>
                                <input
                                    type="text"
                                    required
                                    value={customName}
                                    title={t(lang, "dl.name_tooltip")}
                                    onChange={(e) => setCustomName(e.target.value)}
                                    placeholder="gta6_trailer_reaction"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 font-mono text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    Output Format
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
                                        MP4 Video
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => setFormat("mp3")}
                                        className={`rounded-xl border py-2.5 text-sm font-semibold transition ${
                                            format === "mp3"
                                                ? "border-indigo-500 bg-indigo-600 text-white"
                                                : "border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                                        }`}
                                    >
                                        MP3 Audio
                                    </button>
                                </div>
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    {t(lang, "dl.vault_label")}
                                </label>
                                <select
                                    value={vaultId}
                                    onChange={(e) => setVaultId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 font-mono text-sm text-white outline-none focus:border-indigo-500"
                                >
                                    {vaults.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            exports/{v.name}/
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-medium text-slate-400">
                                    Linked Category
                                </label>
                                <select
                                    value={categoryId}
                                    onChange={(e) => setCategoryId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-sm font-semibold text-white outline-none focus:border-indigo-500"
                                >
                                    {categories.map((cat) => (
                                        <option key={cat.id} value={cat.id}>
                                            {cat.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>

                        {/* Compact Destination Path Bar */}
                        <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950 px-3.5 py-2.5">
                            <div className="min-w-0 flex-1">
                                <div className="flex items-center gap-1.5 text-[11px] font-medium text-slate-400">
                                    <FolderCheck className="h-3.5 w-3.5" />
                                    {t(lang, "dl.dest_label")}
                                </div>
                                <div className="mt-0.5 truncate font-mono text-xs text-slate-200">
                                    {fullDestinationPath}
                                </div>
                            </div>
                            <button
                                type="button"
                                onClick={copyDest}
                                className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-xs font-medium text-slate-300 hover:bg-slate-800"
                            >
                                <Copy className="h-3 w-3" /> {t(lang, "btn.copy_path")}
                            </button>
                        </div>

                        {/* Reddit Cookies Section */}
                        {platform === "reddit" && showCookies && (
                            <div className="space-y-2.5 rounded-xl border border-slate-800 bg-slate-950 p-3.5">
                                <div className="text-xs font-semibold text-white">
                                    {t(lang, "reddit.auth_title")}
                                </div>
                                <p className="text-xs text-slate-400">
                                    Export reddit.com cookies via &quot;Get cookies.txt LOCALLY&quot;
                                    or pick a browser profile (applied only to Reddit URLs).
                                </p>
                                <div className="flex flex-wrap items-center gap-1.5">
                                    {["", "firefox", "chrome", "edge", "brave"].map((b) => (
                                        <button
                                            key={b || "none"}
                                            type="button"
                                            onClick={() => saveCookiesPrefs(b, "")}
                                            className={`rounded-lg px-2.5 py-1 text-xs font-medium transition ${
                                                cookiesBrowser === b && !cookiesFile
                                                    ? "bg-indigo-600 text-white"
                                                    : "border border-slate-700 bg-slate-900 text-slate-300 hover:bg-slate-800"
                                            }`}
                                        >
                                            {b || "none"}
                                        </button>
                                    ))}
                                </div>
                                <div className="flex items-center gap-2">
                                    <input
                                        type="text"
                                        value={cookiesFile}
                                        onChange={(e) => setCookiesFile(e.target.value)}
                                        placeholder="C:\path\to\cookies.txt"
                                        className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-white outline-none focus:border-indigo-500"
                                    />
                                    <button
                                        type="button"
                                        onClick={() => saveCookiesPrefs("", cookiesFile)}
                                        className="rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500"
                                    >
                                        Save
                                    </button>
                                </div>
                            </div>
                        )}

                        {/* Live Progress Bar */}
                        {busy && (
                            <div className="space-y-2 border-t border-slate-800 pt-4">
                                <div className="flex items-center justify-between text-xs font-semibold">
                                    <span className="text-white">
                                        {stage.kind === "stage2"
                                            ? "Downloading via yt-dlp + FFmpeg mux"
                                            : "Inspecting source URL metadata..."}
                                    </span>
                                    <span className="font-mono text-slate-300">
                                        {barPct.toFixed(0)}%
                                    </span>
                                </div>
                                <div className="h-2 w-full overflow-hidden rounded-full bg-slate-800">
                                    <div
                                        className="h-full rounded-full bg-indigo-500 transition-all duration-200"
                                        style={{ width: `${barPct}%` }}
                                    />
                                </div>
                                <p className="text-xs text-slate-400">
                                    Validating strict 10-minute (600s) ceiling and SQLite name
                                    uniqueness.
                                </p>
                            </div>
                        )}

                        {/* Video Preview LAST (at the bottom below save metadata and destination path) */}
                        <MediaPreview asset={previewAsset} remotePreview={remotePreview} />
                    </div>

                    {/* Right Column: Recent Multi-Platform Saves Feed */}
                    <div className="xl:col-span-5">
                        <div className="sticky top-24 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
                            <div className="mb-4 flex items-baseline justify-between">
                                <h3 className="text-sm font-bold text-white">
                                    {t(lang, "dl.recent")} · {platform_label}
                                </h3>
                                <span className="text-xs text-slate-400">
                                    {recent_assets.length} saved
                                </span>
                            </div>

                            {recent_assets.length === 0 ? (
                                <div className="rounded-xl border border-slate-800 bg-slate-950 p-4 text-xs text-slate-400">
                                    No downloads from {platform_label} yet. Paste a link above to
                                    save your first clip.
                                </div>
                            ) : (
                                <div className="space-y-2">
                                    {recent_assets.map((item) => {
                                        const selected = previewAsset?.id === item.id;
                                        return (
                                            <button
                                                key={item.id}
                                                type="button"
                                                onClick={() => {
                                                    setRemotePreview(null);
                                                    setPreviewAsset(item);
                                                }}
                                                className={`flex w-full items-center justify-between gap-3 rounded-xl border px-3.5 py-3 text-left transition ${
                                                    selected
                                                        ? "border-indigo-500 bg-indigo-600 text-white"
                                                        : "border-slate-800 bg-slate-950 hover:border-slate-700"
                                                }`}
                                            >
                                                <div className="min-w-0 flex-1">
                                                    <div className="truncate font-mono text-xs font-semibold">
                                                        {item.file_name}
                                                    </div>
                                                    <div className="mt-1 flex flex-wrap items-center gap-2 text-[11px] opacity-75">
                                                        <span>{item.vault_name}</span>
                                                        <span className="inline-flex items-center gap-1">
                                                            <Clock className="h-3 w-3" />
                                                            {formatDuration(item.duration_secs)}
                                                        </span>
                                                        <span className="inline-flex items-center gap-1">
                                                            <HardDrive className="h-3 w-3" />
                                                            {formatBytes(item.size_bytes)}
                                                        </span>
                                                        <span className="inline-flex items-center gap-1">
                                                            <Calendar className="h-3 w-3" />
                                                            {item.created_at}
                                                        </span>
                                                    </div>
                                                </div>
                                                <span className="inline-flex shrink-0 items-center gap-1 text-xs font-semibold">
                                                    <Play className="h-3 w-3" />
                                                    {t(lang, "btn.watch")}
                                                </span>
                                            </button>
                                        );
                                    })}
                                </div>
                            )}
                        </div>
                    </div>
                </div>
            </form>
        </AppLayout>
    );
}
