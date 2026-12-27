import React, { useEffect, useRef, useState } from "react";
import { Link, router, usePage } from "@inertiajs/react";
import { Copy, Download as DownloadIcon, Film, KeyRound, Library, Link2, X } from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { MediaPreview } from "../components/MediaPreview";
import { CookiesPanel } from "../components/download/CookiesPanel";
import { RecentDownloads } from "../components/download/RecentDownloads";
import { copyText } from "../components/library/text";
import { Button, IconButton, buttonClass } from "../components/ui/Button";
import { Field, Select } from "../components/ui/Field";
import { Panel } from "../components/ui/Panel";
import { Segmented } from "../components/ui/Segmented";
import { StatusBar, Tag } from "../components/ui/StatusBar";
import { ApiError, AssetReply, apiJson, failureText, jsonBody } from "../api";
import { Lang, normalizeLang, t } from "../i18n";
import { DownloadPlatform, PLATFORM_NAMES, detectPlatform, qualityOf, categoryTitle } from "../library";
import { sessionAssetOn } from "../playerSession";
import {
    Category,
    MAX_ASSET_NAME_LEN,
    MIN_ASSET_NAME_LEN,
    MediaAsset,
    RemotePreviewInfo,
    SharedProps,
    VaultFolder,
    findById,
    formatBytes,
    formatDuration,
    pushToast,
    sanitizeFilename,
    sanitizeVaultFolderName,
} from "../types";

interface DownloadPageProps {
    vaults: VaultFolder[];
    categories: Category[];
    recent_assets: MediaAsset[];
}

type Probe =
    | { kind: "idle" }
    | { kind: "reading" }
    | { kind: "ready"; url: string; info: RemotePreviewInfo }
    | { kind: "failed"; message: string | null };

interface DownloadJob extends AssetReply {
    stage: "downloading" | "done" | "error";
    percent: number;
    error: string | null;
}

/** Pause after the last key before the link is read. */
const PROBE_DELAY_MS = 500;

async function waitForDownload(
    jobId: string,
    onProgress: (percent: number) => void
): Promise<MediaAsset | null> {
    for (;;) {
        await new Promise((resolve) => setTimeout(resolve, 250));
        const job = await apiJson<DownloadJob>(`/api/v1/downloads/jobs/${jobId}`);
        if (job.stage === "done") return job.asset;
        if (job.stage === "error") throw new ApiError("refused", job.error ?? "");
        onProgress(job.percent);
    }
}

function linkFromAddress(pageUrl: string): string {
    return new URLSearchParams(pageUrl.split("?")[1] ?? "").get("url") ?? "";
}

/** "a, b and c" in the language of the app. */
function listText(lang: Lang, items: readonly string[]): string {
    return new Intl.ListFormat(lang, { style: "long", type: "conjunction" }).format(items);
}

function RecognisedSite({
    lang,
    url,
    platform,
}: {
    lang: Lang;
    url: string;
    platform: DownloadPlatform | null;
}): React.JSX.Element {
    const names = Object.values(PLATFORM_NAMES);
    if (platform) {
        const others = names.filter((name) => name !== PLATFORM_NAMES[platform]);
        return (
            <div className="flex flex-wrap items-center gap-3">
                <Tag tone="ok">{PLATFORM_NAMES[platform]}</Tag>
                <p className="text-support text-muted">
                    {t(lang, "dl.also").replace("{sites}", listText(lang, others))}
                </p>
            </div>
        );
    }
    return (
        <div className="flex flex-wrap items-center gap-3">
            {url.trim() !== "" && <Tag tone="warn">{t(lang, "dl.unknown")}</Tag>}
            <p className="text-support text-muted">
                {t(lang, "dl.works").replace("{sites}", listText(lang, names))}
            </p>
        </div>
    );
}

function RemoteVideo({
    lang,
    probe,
    onRetry,
}: {
    lang: Lang;
    probe: Probe;
    onRetry: () => void;
}): React.JSX.Element {
    const info = probe.kind === "ready" ? probe.info : null;
    const facts = info
        ? [
              info.uploader,
              formatDuration(info.duration_secs),
              qualityOf({ format: "mp4", width: info.width, height: info.height }),
          ].filter(Boolean)
        : [];
    return (
        <div className="min-w-0">
            <div className="flex aspect-video items-center justify-center overflow-hidden rounded-control bg-[#000] text-[#fff]">
                {info?.thumbnail_url ? (
                    <img
                        src={info.thumbnail_url}
                        alt=""
                        referrerPolicy="no-referrer"
                        className="size-full object-contain"
                    />
                ) : (
                    <Film aria-hidden="true" className="size-10 opacity-60" />
                )}
            </div>
            <div role="status" className="pt-3">
                {probe.kind === "reading" && (
                    <p className="text-support text-muted">{t(lang, "dl.reading")}</p>
                )}
                {info && (
                    <>
                        <h2 className="text-section font-bold break-words">{info.title}</h2>
                        <p className="text-support text-muted">{facts.join(" · ")}</p>
                    </>
                )}
            </div>
            {probe.kind === "failed" && probe.message && (
                <div role="alert">
                    <StatusBar
                        tone="danger"
                        action={
                            <Button size="sm" variant="quiet" onClick={onRetry}>
                                {t(lang, "dl.retry")}
                            </Button>
                        }
                    >
                        {probe.message}
                    </StatusBar>
                </div>
            )}
        </div>
    );
}

export default function Download({ vaults, categories, recent_assets }: DownloadPageProps) {
    const { props, url: pageUrl } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [url, setUrl] = useState(() => linkFromAddress(pageUrl));
    const [typedName, setTypedName] = useState<string | null>(null);
    const [format, setFormat] = useState<"mp4" | "mp3">("mp4");
    const [vaultId, setVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);
    const [probe, setProbe] = useState<Probe>({ kind: "idle" });
    const [percent, setPercent] = useState<number | null>(null);
    const [failure, setFailure] = useState<string | null>(null);
    const [shownId, setShownId] = useState<number | null>(
        () => sessionAssetOn(recent_assets, "/download")?.id ?? null
    );
    const shownClip = findById(recent_assets, shownId);
    const [showCookies, setShowCookies] = useState(false);
    const linkRef = useRef<HTMLInputElement | null>(null);
    const latestUrl = useRef(url);
    latestUrl.current = url;

    const platform = detectPlatform(url);
    const busy = percent !== null;
    const info = probe.kind === "ready" && probe.url === url ? probe.info : null;
    // The title of the video is the suggestion until a name is typed.
    const name =
        typedName ?? (info ? sanitizeVaultFolderName(info.title).slice(0, MAX_ASSET_NAME_LEN) : "");

    useEffect(() => {
        const link = linkFromAddress(pageUrl);
        if (link) setUrl(link);
    }, [pageUrl]);

    /** Reads the video behind the link. `null` when it failed or another link replaced it. */
    const readLink = async (link: string): Promise<RemotePreviewInfo | null> => {
        setProbe({ kind: "reading" });
        try {
            const found = await apiJson<RemotePreviewInfo>(
                "/api/v1/downloads/probe",
                jsonBody("POST", { url: link })
            );
            if (latestUrl.current !== link) return null;
            setProbe({ kind: "ready", url: link, info: found });
            return found;
        } catch (error) {
            if (latestUrl.current === link) {
                setProbe({ kind: "failed", message: failureText(lang, error) });
            }
            return null;
        }
    };

    useEffect(() => {
        setProbe({ kind: "idle" });
        setFailure(null);
        setShowCookies(false);
        if (!detectPlatform(url)) return;
        const timer = window.setTimeout(() => void readLink(url), PROBE_DELAY_MS);
        return () => window.clearTimeout(timer);
    }, [url]);

    const clearLink = () => {
        setUrl("");
        setTypedName(null);
        linkRef.current?.focus();
    };

    const download = async (event: React.FormEvent) => {
        event.preventDefault();
        setFailure(null);
        setPercent(0);
        try {
            const video = info ?? (await readLink(url));
            if (!video) return;
            const fileName = typedName ?? sanitizeVaultFolderName(video.title);
            const { job_id } = await apiJson<{ job_id: string }>(
                "/api/v1/downloads/start",
                jsonBody("POST", {
                    url,
                    custom_name: fileName,
                    format,
                    vault_id: vaultId,
                    category_id: categoryId || null,
                })
            );
            const asset = await waitForDownload(job_id, setPercent);
            if (asset) {
                setShownId(asset.id);
                pushToast(
                    "success",
                    t(lang, "msg.downloaded")
                        .replace("{name}", () => asset.file_name)
                        .replace("{size}", formatBytes(asset.size_bytes, lang))
                );
            }
            setUrl("");
            setTypedName(null);
            router.reload({ only: ["recent_assets", "vaults"] });
        } catch (error) {
            setFailure(failureText(lang, error));
        } finally {
            setPercent(null);
        }
    };

    const vault = findById(vaults, vaultId) ?? vaults[0] ?? null;
    const subfolder = format === "mp3" ? "audio" : "video";
    const stem = name.trim() ? sanitizeFilename(name, "clip") : "…";
    const separator = vault?.folder_path.includes("\\") ? "\\" : "/";
    const fullPath = vault
        ? [vault.folder_path.replace(/[\\/]+$/, ""), subfolder, `${stem}.${format}`].join(separator)
        : "";

    const cookiesBrowser = shared.prefs?.yt_dlp_cookies_browser ?? "";
    const cookiesFile = shared.prefs?.yt_dlp_cookies_file ?? "";
    const activeError = failure ?? (probe.kind === "failed" ? probe.message : null);
    const authRefused = Boolean(
        activeError &&
            /cookie|account|login|sign in|conta|entrar|sesi[oó]n|cuenta|autentica/i.test(activeError)
    );
    const headerActions = authRefused && (
        <Button
            icon={KeyRound}
            aria-expanded={showCookies}
            onClick={() => setShowCookies((open) => !open)}
        >
            {t(lang, cookiesBrowser || cookiesFile ? "cookies.on" : "cookies.auto")}
        </Button>
    );

    return (
        <AppLayout
            active="download"
            title={t(lang, "nav.download")}
            subtitle={t(lang, "dl.intro")}
            headerActions={headerActions || undefined}
            fill
        >
            <div className="@container h-full min-h-0 overflow-y-auto">
                <div className="grid gap-4 @min-[60rem]:h-full @min-[60rem]:grid-rows-[minmax(0,1fr)] @min-[60rem]:grid-cols-[minmax(0,1fr)_clamp(22rem,29.5cqw,48.75rem)] @min-[91rem]:gap-5">
                    <div className="flex min-h-0 min-w-0 flex-col gap-4">
                        <div className="flex shrink-0 items-end gap-2">
                            <Field
                                ref={linkRef}
                                type="url"
                                label={t(lang, "lib.link_label")}
                                hideLabel
                                icon={Link2}
                                autoFocus
                                autoComplete="off"
                                spellCheck={false}
                                placeholder={t(lang, "lib.link_hint")}
                                value={url}
                                readOnly={busy}
                                onChange={(e) => {
                                    setUrl(e.target.value);
                                    setTypedName(null);
                                }}
                                className="flex-1"
                            />
                            <Button icon={X} disabled={busy || url === ""} onClick={clearLink} className="h-field">
                                {t(lang, "dl.clear")}
                            </Button>
                        </div>
                        <RecognisedSite lang={lang} url={url} platform={platform} />

                        {authRefused && showCookies && (
                            <CookiesPanel lang={lang} browser={cookiesBrowser} file={cookiesFile} />
                        )}

                        {!platform && !shownClip && (
                            <Panel className="flex min-h-48 flex-1 flex-col items-center justify-center gap-3 p-6 text-center text-muted">
                                <DownloadIcon aria-hidden="true" className="size-9 text-dim" />
                                <p>{t(lang, "dl.empty")}</p>
                            </Panel>
                        )}

                        {platform && (
                            <Panel className="@container/form min-h-0 flex-1 overflow-y-auto p-5" aria-label={t(lang, "nav.download")}>
                                <div className="grid gap-6 @min-[53.75rem]/form:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
                                    <RemoteVideo
                                        lang={lang}
                                        probe={probe}
                                        onRetry={() => void readLink(url)}
                                    />
                                    <form onSubmit={download} className="flex min-w-0 flex-col gap-4">
                                        <div>
                                            <p aria-hidden="true" className="mb-2 text-label font-semibold text-muted">
                                                {t(lang, "lib.format")}
                                            </p>
                                            <Segmented<"mp4" | "mp3">
                                                label={t(lang, "lib.format")}
                                                value={format}
                                                onChange={setFormat}
                                                options={[
                                                    { value: "mp4", label: t(lang, "dl.video") },
                                                    { value: "mp3", label: t(lang, "dl.audio") },
                                                ]}
                                                className="h-field"
                                            />
                                        </div>
                                        <Field
                                            label={t(lang, "form.name")}
                                            hint={t(lang, "form.name_hint")}
                                            required
                                            minLength={MIN_ASSET_NAME_LEN}
                                            maxLength={MAX_ASSET_NAME_LEN}
                                            value={name}
                                            readOnly={busy}
                                            onChange={(e) => setTypedName(e.target.value)}
                                        />
                                        <Select
                                            label={t(lang, "lib.playlist")}
                                            value={vaultId}
                                            disabled={busy}
                                            onChange={(e) => setVaultId(Number(e.target.value))}
                                        >
                                            {vaults.map((v) => (
                                                <option key={v.id} value={v.id}>
                                                    {v.name}
                                                </option>
                                            ))}
                                        </Select>
                                        <Select
                                            label={t(lang, "lib.category")}
                                            value={categoryId}
                                            disabled={busy}
                                            onChange={(e) => setCategoryId(Number(e.target.value))}
                                        >
                                            {categories.map((category) => (
                                                <option key={category.id} value={category.id}>
                                                    {categoryTitle(category.name)}
                                                </option>
                                            ))}
                                        </Select>

                                        {failure && (
                                            <div role="alert">
                                                <StatusBar tone="danger">{failure}</StatusBar>
                                            </div>
                                        )}
                                        {busy && (
                                            <div role="status">
                                                <StatusBar tone="info">
                                                    <label className="block">
                                                        {t(lang, "dl.progress").replace(
                                                            "{percent}",
                                                            String(Math.round(percent ?? 0))
                                                        )}
                                                        <progress
                                                            max={100}
                                                            value={percent ?? 0}
                                                            className="mt-2 block h-2 w-full accent-(--accent)"
                                                        />
                                                    </label>
                                                </StatusBar>
                                            </div>
                                        )}
                                        <Button
                                            type="submit"
                                            variant="primary"
                                            icon={DownloadIcon}
                                            disabled={busy || !vault}
                                            className="h-14"
                                        >
                                            {t(lang, format === "mp3" ? "dl.download_audio" : "dl.download_video")}
                                        </Button>
                                        {vault ? (
                                            <div className="flex items-center gap-2 text-label text-dim">
                                                <p className="min-w-0 flex-1 break-all">
                                                    {t(lang, "dl.goes_to").replace(
                                                        "{path}",
                                                        () => `${vault.name}/${subfolder}/${stem}.${format}`
                                                    )}
                                                </p>
                                                <IconButton
                                                    size="sm"
                                                    icon={Copy}
                                                    label={t(lang, "btn.copy_path")}
                                                    onClick={() =>
                                                        void copyText(lang, fullPath, t(lang, "msg.path_copied"))
                                                    }
                                                />
                                            </div>
                                        ) : (
                                            <p className="text-support text-warn">{t(lang, "dl.no_playlists")}</p>
                                        )}
                                    </form>
                                </div>
                            </Panel>
                        )}

                        {shownClip && (
                            <Panel className="min-h-0 flex-1 overflow-y-auto" aria-label={t(lang, "lib.clip_details")}>
                                <div className="mx-auto max-w-[56rem]">
                                    <MediaPreview asset={shownClip} queue={recent_assets} />
                                </div>
                                <div className="flex flex-wrap items-center justify-between gap-3 p-4">
                                    <h2 className="min-w-0 text-section font-bold break-words">{shownClip.title}</h2>
                                    <Link
                                        href={`/biblioteca?vault_id=${shownClip.vault_id}&asset_id=${shownClip.id}`}
                                        className={buttonClass("secondary")}
                                    >
                                        <Library aria-hidden="true" className="size-5" />
                                        {t(lang, "dl.show_in_library")}
                                    </Link>
                                </div>
                            </Panel>
                        )}
                    </div>

                    <RecentDownloads
                        lang={lang}
                        clips={recent_assets}
                        selectedId={shownId}
                        onPlay={(clip) => setShownId(clip.id)}
                    />
                </div>
            </div>
        </AppLayout>
    );
}
