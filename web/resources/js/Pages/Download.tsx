import React, { useEffect, useMemo, useRef, useState } from "react";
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
import { StatusBar, Tag } from "../components/ui/StatusBar";
import { Checkbox } from "../components/ui/Toggle";
import { ApiError, AssetReply, apiFetch, apiJson, failureText, jsonBody } from "../api";
import { Lang, normalizeLang, t } from "../i18n";
import {
    DownloadPlatform,
    FEATURED_PLATFORMS,
    PLATFORM_NAMES,
    categoryTitle,
    detectPlatform,
    isAudioFormat,
    isVideoFormat,
    qualityOf,
} from "../library";
import { sessionAssetOn } from "../playerSession";
import {
    AUDIO_FORMATS,
    Category,
    DownloadFormat,
    DownloadJobStage,
    MAX_ASSET_NAME_LEN,
    MIN_ASSET_NAME_LEN,
    MediaAsset,
    RemotePreviewInfo,
    SUBTITLE_FORMATS,
    SharedProps,
    SubtitleFile,
    SubtitleFormat,
    VIDEO_FORMATS,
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
    stage: DownloadJobStage;
    percent: number;
    error: string | null;
    subtitles?: SubtitleFile[];
}

type DownloadOutcome =
    | { kind: "done"; asset: MediaAsset | null; subtitles: SubtitleFile[] }
    | { kind: "cancelled" };

/** Pause after the last key before the link is read. */
const PROBE_DELAY_MS = 500;

const AUDIO_KBPS: Record<string, number> = {
    mp3: 160,
    m4a: 144,
    aac: 144,
    opus: 112,
    ogg: 128,
    flac: 900,
    wav: 1411,
};

function fallbackVideoKbps(height: number): number {
    if (height >= 2160) return 20000;
    if (height >= 1440) return 10000;
    if (height >= 1080) return 5000;
    if (height >= 720) return 2500;
    if (height >= 480) return 1200;
    if (height >= 360) return 700;
    return 400;
}

function estimateAudioBytes(durationSecs: number | undefined, fmt: DownloadFormat): number | null {
    if (!durationSecs || !Number.isFinite(durationSecs) || durationSecs <= 0) return null;
    const kbps = AUDIO_KBPS[fmt] ?? 160;
    return Math.round(((kbps * 1000) / 8) * durationSecs);
}

function estimateQualityBytes(
    durationSecs: number | undefined,
    height: number,
    probedBytes: number | null | undefined
): number | null {
    if (probedBytes && probedBytes > 0) return probedBytes;
    if (!durationSecs || !Number.isFinite(durationSecs) || durationSecs <= 0) return null;
    return Math.round(((fallbackVideoKbps(height) * 1000) / 8) * durationSecs);
}

async function waitForDownload(
    jobId: string,
    onProgress: (percent: number) => void
): Promise<DownloadOutcome> {
    for (;;) {
        await new Promise((resolve) => setTimeout(resolve, 250));
        const job = await apiJson<DownloadJob>(`/api/v1/downloads/jobs/${jobId}`);
        if (job.stage === "done") {
            return { kind: "done", asset: job.asset, subtitles: job.subtitles ?? [] };
        }
        if (job.stage === "cancelled") {
            return { kind: "cancelled" };
        }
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
    const featuredNames = FEATURED_PLATFORMS.map((p) => PLATFORM_NAMES[p]);
    if (platform) {
        const others = featuredNames.filter((name) => name !== PLATFORM_NAMES[platform]);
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
                {t(lang, "dl.works").replace("{sites}", listText(lang, featuredNames))}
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
    const [format, setFormat] = useState<DownloadFormat>("mp4");
    const [maxHeight, setMaxHeight] = useState<number | null>(null);
    const [subtitleLang, setSubtitleLang] = useState<string>("");
    const [subtitleFormat, setSubtitleFormat] = useState<SubtitleFormat>("srt");
    const [subtitlesOnly, setSubtitlesOnly] = useState<boolean>(false);
    const [vaultId, setVaultId] = useState<number>(vaults[0]?.id ?? 0);
    const [categoryId, setCategoryId] = useState<number>(categories[0]?.id ?? 0);
    const [probe, setProbe] = useState<Probe>({ kind: "idle" });
    const [percent, setPercent] = useState<number | null>(null);
    const [activeJobId, setActiveJobId] = useState<string | null>(null);
    const [cancelling, setCancelling] = useState(false);
    const [notice, setNotice] = useState<string | null>(null);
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
    const availableQualities = useMemo(
        () => [...(info?.available_qualities ?? [])].sort((a, b) => b.height - a.height),
        [info?.available_qualities]
    );
    const availableSubtitles = useMemo(() => info?.subtitles ?? [], [info?.subtitles]);
    const selectedSubtitle = useMemo(
        () => availableSubtitles.find((track) => track.lang === subtitleLang) ?? null,
        [availableSubtitles, subtitleLang]
    );
    const sizePreviewText = useMemo(() => {
        if (!info || subtitlesOnly) return null;
        const fmtUpper = format.toUpperCase();
        if (isVideoFormat(format)) {
            const chosen =
                (maxHeight !== null ? availableQualities.find((q) => q.height === maxHeight) : null) ??
                availableQualities[0] ??
                null;
            const height = chosen?.height ?? (info.height > 0 ? info.height : 720);
            const bytes = estimateQualityBytes(info.duration_secs, height, chosen?.estimated_bytes);
            if (!bytes) return null;
            const qLabel = chosen?.label ?? (maxHeight ? `${maxHeight}p` : t(lang, "dl.quality_auto"));
            return t(lang, "dl.size_preview")
                .replace("{size}", () => formatBytes(bytes, lang))
                .replace("{spec}", () => `${fmtUpper} · ${qLabel}`);
        }
        const bytes = estimateAudioBytes(info.duration_secs, format);
        if (!bytes) return null;
        return t(lang, "dl.size_preview_audio")
            .replace("{size}", () => formatBytes(bytes, lang))
            .replace("{format}", () => fmtUpper);
    }, [info, subtitlesOnly, format, maxHeight, availableQualities, lang]);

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
        setNotice(null);
        setShowCookies(false);
        setMaxHeight(null);
        setSubtitleLang("");
        setSubtitlesOnly(false);
        if (!detectPlatform(url)) return;
        const timer = window.setTimeout(() => void readLink(url), PROBE_DELAY_MS);
        return () => window.clearTimeout(timer);
    }, [url]);

    useEffect(() => {
        if (maxHeight !== null && !availableQualities.some((q) => q.height === maxHeight)) {
            setMaxHeight(null);
        }
    }, [availableQualities, maxHeight]);

    useEffect(() => {
        if (subtitleLang !== "" && !availableSubtitles.some((s) => s.lang === subtitleLang)) {
            setSubtitleLang("");
            setSubtitlesOnly(false);
        }
    }, [availableSubtitles, subtitleLang]);

    const clearLink = () => {
        setUrl("");
        setTypedName(null);
        setNotice(null);
        linkRef.current?.focus();
    };

    const cancelDownload = async () => {
        if (!activeJobId || cancelling) return;
        setCancelling(true);
        try {
            await apiFetch(`/api/v1/downloads/${encodeURIComponent(activeJobId)}/cancel`, {
                method: "POST",
            });
        } catch {
            // Polling will observe the job's final state.
        }
    };

    const download = async (event: React.FormEvent) => {
        event.preventDefault();
        setFailure(null);
        setNotice(null);
        setCancelling(false);
        setPercent(0);
        try {
            const video = info ?? (await readLink(url));
            if (!video) return;
            const fileName = typedName ?? sanitizeVaultFolderName(video.title);
            const useSubtitles = subtitleLang !== "";
            const { job_id } = await apiJson<{ job_id: string }>(
                "/api/v1/downloads/start",
                jsonBody("POST", {
                    url,
                    custom_name: fileName,
                    format,
                    vault_id: vaultId,
                    category_id: categoryId || null,
                    max_height: isVideoFormat(format) && !subtitlesOnly ? maxHeight : null,
                    subtitle_lang: useSubtitles ? subtitleLang : null,
                    subtitle_format: useSubtitles ? subtitleFormat : null,
                    subtitle_auto: selectedSubtitle?.auto_generated ?? false,
                    subtitles_only: useSubtitles ? subtitlesOnly : false,
                })
            );
            setActiveJobId(job_id);
            const outcome = await waitForDownload(job_id, setPercent);
            if (outcome.kind === "cancelled") {
                setNotice(t(lang, "dl.cancelled"));
                return;
            }
            if (outcome.asset) {
                setShownId(outcome.asset.id);
                pushToast(
                    "success",
                    t(lang, "msg.downloaded")
                        .replace("{name}", () => outcome.asset!.file_name)
                        .replace("{size}", formatBytes(outcome.asset.size_bytes, lang))
                );
                setUrl("");
                setTypedName(null);
                router.reload({ only: ["recent_assets", "vaults"] });
            } else if (outcome.subtitles.length > 0) {
                const names = outcome.subtitles.map((s) => s.file_name).join(", ");
                const message = t(lang, "dl.subtitles_saved").replace("{name}", () => names);
                pushToast("success", message);
                setNotice(message);
                setSubtitleLang("");
                setSubtitlesOnly(false);
            }
        } catch (error) {
            setFailure(failureText(lang, error));
        } finally {
            setPercent(null);
            setActiveJobId(null);
            setCancelling(false);
        }
    };

    const vault = findById(vaults, vaultId) ?? vaults[0] ?? null;
    const audioFormat = isAudioFormat(format);
    const subfolder = audioFormat ? "audio" : "video";
    const stem = name.trim() ? sanitizeFilename(name, "clip") : "…";
    const targetFileName =
        subtitlesOnly && subtitleLang
            ? `${stem}.${subtitleLang}.${subtitleFormat}`
            : `${stem}.${format}`;
    const separator = vault?.folder_path.includes("\\") ? "\\" : "/";
    const fullPath = vault
        ? [vault.folder_path.replace(/[\\/]+$/, ""), subfolder, targetFileName].join(separator)
        : "";
    const submitLabel =
        subtitlesOnly && subtitleLang
            ? t(lang, "dl.download_subtitles")
            : t(lang, audioFormat ? "dl.download_audio" : "dl.download_video");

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
                                        <Select
                                            label={t(lang, "lib.format")}
                                            value={format}
                                            disabled={busy || subtitlesOnly}
                                            onChange={(e) => setFormat(e.target.value as DownloadFormat)}
                                        >
                                            <optgroup label={t(lang, "dl.video_formats")}>
                                                {VIDEO_FORMATS.map((fmt) => (
                                                    <option key={fmt} value={fmt}>
                                                        {fmt.toUpperCase()}
                                                    </option>
                                                ))}
                                            </optgroup>
                                            <optgroup label={t(lang, "dl.audio_formats")}>
                                                {AUDIO_FORMATS.map((fmt) => {
                                                    const est = estimateAudioBytes(info?.duration_secs, fmt);
                                                    return (
                                                        <option key={fmt} value={fmt}>
                                                            {est
                                                                ? `${fmt.toUpperCase()} (~${formatBytes(est, lang)})`
                                                                : fmt.toUpperCase()}
                                                        </option>
                                                    );
                                                })}
                                            </optgroup>
                                        </Select>

                                        {isVideoFormat(format) && !subtitlesOnly && availableQualities.length > 0 && (
                                            <Select
                                                label={t(lang, "dl.quality")}
                                                value={maxHeight === null ? "" : String(maxHeight)}
                                                disabled={busy}
                                                onChange={(e) => {
                                                    const raw = e.target.value;
                                                    setMaxHeight(raw ? Number(raw) : null);
                                                }}
                                            >
                                                <option value="">
                                                    {(() => {
                                                        const top = availableQualities[0];
                                                        const est = top
                                                            ? estimateQualityBytes(
                                                                  info?.duration_secs,
                                                                  top.height,
                                                                  top.estimated_bytes
                                                              )
                                                            : null;
                                                        return est
                                                            ? `${t(lang, "dl.quality_auto")} (~${formatBytes(est, lang)})`
                                                            : t(lang, "dl.quality_auto");
                                                    })()}
                                                </option>
                                                {availableQualities.map((option) => {
                                                    const est = estimateQualityBytes(
                                                        info?.duration_secs,
                                                        option.height,
                                                        option.estimated_bytes
                                                    );
                                                    return (
                                                        <option key={option.height} value={String(option.height)}>
                                                            {est
                                                                ? `${option.label} (~${formatBytes(est, lang)})`
                                                                : option.label}
                                                        </option>
                                                    );
                                                })}
                                            </Select>
                                        )}

                                        {availableSubtitles.length > 0 && (
                                            <>
                                                <Select
                                                    label={t(lang, "dl.subtitles")}
                                                    value={subtitleLang}
                                                    disabled={busy}
                                                    onChange={(e) => {
                                                        const next = e.target.value;
                                                        setSubtitleLang(next);
                                                        if (!next) setSubtitlesOnly(false);
                                                    }}
                                                >
                                                    <option value="">{t(lang, "dl.subtitles_none")}</option>
                                                    {availableSubtitles.map((track) => (
                                                        <option key={`${track.lang}-${track.auto_generated ? "auto" : "man"}`} value={track.lang}>
                                                            {track.auto_generated
                                                                ? `${track.label} (${track.lang} · ${t(lang, "dl.subtitles_auto_badge")})`
                                                                : `${track.label} (${track.lang})`}
                                                        </option>
                                                    ))}
                                                </Select>

                                                {subtitleLang !== "" && (
                                                    <div className="flex flex-col gap-3">
                                                        <Select
                                                            label={t(lang, "dl.subtitle_format")}
                                                            value={subtitleFormat}
                                                            disabled={busy}
                                                            onChange={(e) =>
                                                                setSubtitleFormat(e.target.value as SubtitleFormat)
                                                            }
                                                        >
                                                            {SUBTITLE_FORMATS.map((fmt) => (
                                                                <option key={fmt} value={fmt}>
                                                                    {fmt.toUpperCase()}
                                                                </option>
                                                            ))}
                                                        </Select>
                                                        <Checkbox
                                                            label={t(lang, "dl.subtitles_only")}
                                                            checked={subtitlesOnly}
                                                            disabled={busy}
                                                            onChange={(e) => setSubtitlesOnly(e.target.checked)}
                                                        />
                                                    </div>
                                                )}
                                            </>
                                        )}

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
                                        {notice && !failure && (
                                            <div role="status">
                                                <StatusBar tone="info">{notice}</StatusBar>
                                            </div>
                                        )}
                                        {busy && (
                                            <div role="status">
                                                <StatusBar
                                                    tone="info"
                                                    action={
                                                        activeJobId && (percent ?? 0) < 100 ? (
                                                            <Button
                                                                size="sm"
                                                                variant="quiet"
                                                                icon={X}
                                                                disabled={cancelling}
                                                                onClick={() => void cancelDownload()}
                                                            >
                                                                {t(lang, cancelling ? "dl.cancelling" : "dl.cancel")}
                                                            </Button>
                                                        ) : undefined
                                                    }
                                                >
                                                    <label className="block">
                                                        {t(lang, cancelling ? "dl.cancelling" : "dl.progress").replace(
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
                                        {sizePreviewText && (
                                            <div role="status" data-testid="download-size-preview">
                                                <StatusBar tone="info">{sizePreviewText}</StatusBar>
                                            </div>
                                        )}
                                        <Button
                                            type="submit"
                                            variant="primary"
                                            icon={DownloadIcon}
                                            disabled={busy || !vault}
                                            className="h-14"
                                        >
                                            {submitLabel}
                                        </Button>
                                        {vault ? (
                                            <div className="flex items-center gap-2 text-label text-dim">
                                                <p className="min-w-0 flex-1 break-all">
                                                    {t(lang, "dl.goes_to").replace(
                                                        "{path}",
                                                        () => `${vault.name}/${subfolder}/${targetFileName}`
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
