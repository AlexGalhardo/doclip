import React, { useMemo, useState } from "react";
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
    const [previewAsset, setPreviewAsset] = useState<MediaAsset | null>(recent_assets[0] ?? null);
    const [cookiesFile, setCookiesFile] = useState<string>(shared.prefs?.yt_dlp_cookies_file ?? "");
    const [cookiesBrowser, setCookiesBrowser] = useState<string>(
        shared.prefs?.yt_dlp_cookies_browser ?? ""
    );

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
        const stem = customName.trim() ? sanitizeFilename(customName, "meme") : "<file_name>";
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

    const handleDownload = async (e: React.FormEvent) => {
        e.preventDefault();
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
            subtitle={t(lang, "sub.download")}
        >
            <div className="grid gap-6 xl:grid-cols-12">
                <div className="space-y-6 xl:col-span-6">
                    <form
                        onSubmit={handleDownload}
                        className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-6 shadow-lg"
                    >
                        <div>
                            <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                {t(lang, "dl.link_label")}
                            </label>
                            <div className="relative">
                                <Link2 className="pointer-events-none absolute top-1/2 left-3.5 h-4 w-4 -translate-y-1/2 text-slate-500" />
                                <input
                                    type="url"
                                    required
                                    value={url}
                                    title="Paste the full video URL from this platform (maximum 10 minutes duration)"
                                    onChange={(e) => setUrl(e.target.value)}
                                    placeholder={placeholder}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2.5 pr-4 pl-10 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>
                        </div>

                        <div className="grid gap-4 sm:grid-cols-2">
                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    {t(lang, "dl.name_label")}
                                </label>
                                <input
                                    type="text"
                                    required
                                    value={customName}
                                    title="Unique name (4-128 chars) used as both asset title and file name on disk"
                                    onChange={(e) => setCustomName(e.target.value)}
                                    placeholder="funny_clip"
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-sm text-white outline-none focus:border-indigo-500"
                                />
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    Format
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
                                        .mp4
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
                                        .mp3
                                    </button>
                                </div>
                            </div>
                        </div>

                        <div className="grid gap-4 sm:grid-cols-2">
                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    {t(lang, "dl.vault_label")}
                                </label>
                                <select
                                    value={vaultId}
                                    onChange={(e) => setVaultId(Number(e.target.value))}
                                    className="w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2.5 text-sm text-white outline-none focus:border-indigo-500"
                                >
                                    {vaults.map((v) => (
                                        <option key={v.id} value={v.id}>
                                            {v.name}
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-semibold uppercase tracking-wider text-slate-400">
                                    Category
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

                        {/* Reddit / Platform Cookies bar with 4-step didactic tutorial (Tasks 1 & 2) */}
                        {platform === "reddit" && (
                            <div className="space-y-2 rounded-xl border border-slate-800 bg-slate-950/80 p-3">
                                <div className="text-xs font-semibold text-white">
                                    {t(lang, "reddit.auth_title")}
                                </div>
                                <ol className="list-decimal space-y-1 pl-4 text-[11px] text-slate-400">
                                    <li>
                                        Open reddit.com in Brave, Chrome, Edge, or Firefox and sign
                                        in to your account.
                                    </li>
                                    <li>
                                        Install the free browser extension &quot;Get cookies.txt
                                        LOCALLY&quot; and export your reddit.com cookies as{" "}
                                        <code>cookies.txt</code>.
                                    </li>
                                    <li>
                                        Paste the full path to <code>cookies.txt</code> below and
                                        click Save (recommended on Windows — Brave/Chrome/Edge lock
                                        their live DB via DPAPI).
                                    </li>
                                    <li>
                                        Paste your Reddit post link above and click Download!
                                        (YouTube, X.com, Instagram, and TikTok always try anonymous
                                        downloads first so cookies never break them.)
                                    </li>
                                </ol>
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
                                        className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-xs text-white outline-none focus:border-indigo-500"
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

                        {/* Explicit destination path + Copy Path */}
                        <div className="rounded-xl border border-indigo-500/40 bg-slate-950/90 p-3">
                            <div className="flex items-center justify-between gap-2">
                                <div className="flex items-center gap-1.5 text-xs font-semibold text-indigo-400">
                                    <FolderCheck className="h-3.5 w-3.5" />
                                    {t(lang, "dl.dest_label")}
                                </div>
                                <button
                                    type="button"
                                    onClick={copyDest}
                                    className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2 py-0.5 text-[11px] font-medium text-slate-300 hover:bg-slate-800"
                                >
                                    <Copy className="h-3 w-3" /> {t(lang, "btn.copy_path")}
                                </button>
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
                                            ? "✓ Stage 1: Preview ready"
                                            : "⏳ Stage 1: Fetching preview..."}
                                    </span>
                                    <span
                                        className={
                                            stage.kind === "stage2"
                                                ? "text-indigo-400"
                                                : "text-slate-500"
                                        }
                                    >
                                        {stage.kind === "stage2"
                                            ? `⏳ Stage 2: ${stage.percent.toFixed(0)}%`
                                            : "Stage 2: Waiting..."}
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

                        <button
                            type="submit"
                            disabled={busy || vaults.length === 0}
                            className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-3 text-sm font-semibold text-white shadow-lg transition hover:bg-indigo-500 disabled:opacity-50"
                        >
                            <DownloadIcon className="h-4 w-4" />
                            {stage.kind === "stage1"
                                ? "Stage 1/2: Fetching preview..."
                                : stage.kind === "stage2"
                                  ? `Stage 2/2: Downloading... ${stage.percent.toFixed(0)}%`
                                  : `Download ${platform_label} (.${format})`}
                        </button>
                    </form>

                    {/* Recent downloads (with creation date!) */}
                    <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-5">
                        <h3 className="mb-3 text-sm font-semibold text-white">
                            {t(lang, "dl.recent")} · {platform_label} ({recent_assets.length})
                        </h3>
                        {recent_assets.length === 0 ? (
                            <p className="text-xs text-slate-500">No downloads yet.</p>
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
                                            <div className="mt-0.5 flex flex-wrap items-center gap-2 text-xs text-slate-400">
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
                                        <span className="inline-flex shrink-0 items-center gap-1 rounded-lg bg-indigo-600/20 px-2.5 py-1 text-xs font-semibold text-indigo-300">
                                            <Play className="h-3 w-3" />
                                            {t(lang, "btn.watch")}
                                        </span>
                                    </button>
                                ))}
                            </div>
                        )}
                    </div>
                </div>

                <div className="xl:col-span-6">
                    <div className="sticky top-24">
                        <MediaPreview asset={previewAsset} remotePreview={remotePreview} />
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
