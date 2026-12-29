import React, { useMemo, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    ArrowRight,
    AudioLines,
    Copy,
    Download,
    Ellipsis,
    FileArchive,
    FileText,
    Film,
    Folder,
    Library,
    Link2,
    Pencil,
    RefreshCw,
    Scissors,
    Search,
    ShieldCheck,
    Tag,
    Timer,
    Trash2,
    type LucideIcon,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { ClipPanel } from "../components/library/ClipPanel";
import { ClipActions, canSplit, clipMenu, editClip, splitClip } from "../components/library/clipMenu";
import { copyText } from "../components/library/text";
import { useClipActions } from "../components/library/useClipActions";
import { Button, IconButton } from "../components/ui/Button";
import { Field } from "../components/ui/Field";
import { Menu, MenuItem } from "../components/ui/Menu";
import { Handle, MiniRoom, Panel, rowClass } from "../components/ui/Panel";
import { Chips } from "../components/ui/Segmented";
import { cx } from "../components/ui/cx";
import { Lang, normalizeLang, t } from "../i18n";
import { DownloadPlatform, PLATFORM_NAMES, isAudioClip, categoryTitle } from "../library";
import { pathOf, trackFromAsset } from "../playerQueue";
import { closeIfSource, playTrack, sessionAssetOn, usePlayerSession } from "../playerSession";
import {
    HISTORY_FILTERS,
    HistoryFilter,
    dayKey,
    groupHistory,
    isMediaEntry,
    matchesHistory,
    playlistOfPath,
} from "../studio";
import {
    Category,
    HistoryEntry,
    MediaAsset,
    SharedProps,
    VaultFolder,
    formatBytes,
    formatDuration,
} from "../types";

interface HistoryPageProps {
    entries: HistoryEntry[];
    assets: MediaAsset[];
    vaults: VaultFolder[];
    categories: Category[];
}

/** Organisation actions: the icon and the sentence of each. */
const EVENTS: Record<string, LucideIcon> = {
    vault_created: Folder,
    vault_updated: Folder,
    vault_deleted: Folder,
    vault_cover_updated: Folder,
    vault_cover_removed: Folder,
    vault_assets_moved: ArrowRight,
    category_created: Tag,
    category_updated: Tag,
    category_deleted: Tag,
    category_assets_moved: ArrowRight,
    asset_moved: ArrowRight,
    asset_renamed: Pencil,
    asset_deleted: Trash2,
    media_compressed: FileArchive,
    user_registered: ShieldCheck,
    password_reset_backup_code: ShieldCheck,
    password_changed: ShieldCheck,
    backup_codes_regenerated: ShieldCheck,
    totp_enabled: ShieldCheck,
    totp_disabled: ShieldCheck,
};

const stem = (fileName: string): string => fileName.replace(/\.[a-z0-9]{2,4}$/i, "");

const timeOf = (entry: HistoryEntry): string => entry.created_at.split(" ")[1] ?? "";

function dayLabel(lang: Lang, date: string): string {
    const key = dayKey(date, new Date());
    return key ? t(lang, key) : date;
}

/** What the entry is about, written as the rest of the app writes it. */
function entryName(entry: HistoryEntry): string {
    if (entry.entity_type === "asset") return stem(entry.title);
    return entry.entity_type === "category" ? categoryTitle(entry.title) : entry.title;
}

function eventText(lang: Lang, row: readonly HistoryEntry[]): string {
    const [first] = row;
    if (row.length > 1) {
        const names = row.map(entryName).join(", ");
        return t(lang, `history.e_${first.action}_many`)
            .replace("{n}", String(row.length))
            .replace("{names}", () => names);
    }
    const name = entryName(first);
    if (!(first.action in EVENTS)) return `${t(lang, "history.k_other")}: ${name}`;
    return t(lang, `history.e_${first.action}`)
        .replace("{name}", () => name)
        .replace("{playlist}", () => playlistOfPath(first.file_path));
}

/** What made the file, where it is and how big it is. */
function mediaText(lang: Lang, entry: HistoryEntry, asset: MediaAsset | null): string {
    const platform = asset?.platform ?? /platform=(\w+)/.exec(entry.details)?.[1] ?? "";
    const kind = (): string => {
        switch (entry.action) {
            case "download_completed":
                return platform in PLATFORM_NAMES
                    ? t(lang, "history.from_site").replace(
                          "{site}",
                          PLATFORM_NAMES[platform as DownloadPlatform]
                      )
                    : t(lang, "history.r_download");
            case "video_edited":
                return asset
                    ? t(lang, "history.r_cut").replace("{time}", formatDuration(asset.duration_secs))
                    : t(lang, "history.r_edit");
            case "video_split_60s":
                return t(lang, "history.r_split");
            case "audio_extracted_mp3":
                return t(lang, "history.r_audio");
            default:
                return t(lang, "history.r_upload");
        }
    };
    return [
        kind(),
        asset?.vault_name ?? playlistOfPath(entry.file_path),
        asset ? formatBytes(asset.size_bytes, lang) : t(lang, "history.gone_short"),
    ]
        .filter(Boolean)
        .join(" · ");
}

function Poster({ asset }: { asset: MediaAsset | null }): React.JSX.Element {
    const Icon = !asset ? Film : isAudioClip(asset) ? AudioLines : Film;
    return (
        <span className="relative flex aspect-video w-[6.75rem] shrink-0 items-center justify-center overflow-hidden rounded bg-raised text-muted">
            <Icon aria-hidden="true" className="size-5" />
            {asset?.thumbnail_path && (
                <img
                    src={`/thumb/${asset.id}`}
                    alt=""
                    loading="lazy"
                    className="absolute inset-0 size-full object-cover"
                />
            )}
        </span>
    );
}

function TimeCell({ entry }: { entry: HistoryEntry }): React.JSX.Element {
    return (
        <span className="w-12 shrink-0 text-right text-label text-dim tabular-nums">
            {timeOf(entry)}
        </span>
    );
}

function MediaRow({
    lang,
    entry,
    asset,
    selected,
    actions,
    extra,
    onSelect,
}: {
    lang: Lang;
    entry: HistoryEntry;
    asset: MediaAsset | null;
    selected: boolean;
    actions: ClipActions;
    /** Menu items that belong to the history entry, after those of the clip. */
    extra: MenuItem[];
    onSelect: () => void;
}): React.JSX.Element {
    const title = asset?.title ?? stem(entry.title);
    const video = asset !== null && !isAudioClip(asset);
    const items = asset ? [...clipMenu(lang, asset, actions), ...extra] : extra;
    return (
        <li className={cx("group flex items-center gap-2 p-2", rowClass(selected))}>
            {selected && <Handle />}
            <button
                type="button"
                aria-current={selected || undefined}
                onClick={onSelect}
                className="flex min-w-0 flex-1 cursor-pointer items-center gap-4 rounded text-left"
            >
                <Poster asset={asset} />
                <span className="min-w-0">
                    <span className="block truncate text-body font-semibold">{title}</span>
                    <span className="block truncate text-support text-muted">
                        {mediaText(lang, entry, asset)}
                    </span>
                </span>
            </button>
            <div
                className={cx(
                    "shrink-0 items-center gap-2",
                    selected ? "flex" : "hidden group-focus-within:flex group-hover:flex"
                )}
            >
                {video && (
                    <div className="hidden gap-2 @min-[44rem]/list:flex">
                        <Button size="sm" icon={Scissors} onClick={() => editClip(asset)}>
                            {t(lang, "btn.edit")}
                        </Button>
                        <Button
                            size="sm"
                            icon={Timer}
                            aria-label={t(lang, "lib.cut60")}
                            title={t(lang, canSplit(asset) ? "lib.cut60" : "lib.cut60_short")}
                            disabled={!canSplit(asset)}
                            onClick={() => splitClip(asset)}
                        >
                            60 s
                        </Button>
                    </div>
                )}
                {items.length > 0 && (
                    <Menu
                        label={t(lang, "history.more").replace("{name}", () => title)}
                        items={items}
                        className="inline-flex size-9 items-center justify-center rounded-control text-muted hover:bg-raised hover:text-fg"
                    >
                        <Ellipsis aria-hidden="true" className="size-5" />
                    </Menu>
                )}
            </div>
            <TimeCell entry={entry} />
        </li>
    );
}

function EventRow({
    lang,
    row,
    asset,
    selected,
    onSelect,
}: {
    lang: Lang;
    row: readonly HistoryEntry[];
    /** The clip the event is about, while it still exists. */
    asset: MediaAsset | null;
    selected: boolean;
    onSelect: () => void;
}): React.JSX.Element {
    const Icon = EVENTS[row[0].action] ?? Folder;
    const text = eventText(lang, row);
    const content = (
        <>
            <span className="flex w-[6.75rem] shrink-0 justify-center">
                <Icon aria-hidden="true" className="size-5" />
            </span>
            <span className="min-w-0 flex-1 truncate" title={text}>
                {text}
            </span>
        </>
    );
    return (
        <li
            className={cx(
                "flex min-h-11 items-center gap-2 px-2 text-support text-muted",
                asset && rowClass(selected)
            )}
        >
            {selected && <Handle />}
            {asset ? (
                <button
                    type="button"
                    aria-current={selected || undefined}
                    onClick={onSelect}
                    className="flex min-h-11 min-w-0 flex-1 cursor-pointer items-center gap-4 rounded text-left"
                >
                    {content}
                </button>
            ) : (
                <span className="flex min-w-0 flex-1 items-center gap-4">{content}</span>
            )}
            <TimeCell entry={row[0]} />
        </li>
    );
}

/** The panel of an entry whose file left the library: what is still known about it. */
function GonePanel({ lang, entry }: { lang: Lang; entry: HistoryEntry }): React.JSX.Element {
    return (
        <Panel aria-label={t(lang, "lib.clip_details")} className="min-h-48 overflow-y-auto p-5">
            <h2 className="text-section font-bold break-words">{stem(entry.title)}</h2>
            <p className="text-support text-muted">
                {dayLabel(lang, entry.created_at.split(" ")[0])} {timeOf(entry)}
            </p>
            <p className="mt-4 text-support text-muted">{t(lang, "history.gone")}</p>
            {entry.source_url && (
                <div className="mt-4 flex items-center gap-2 border-t border-line pt-3">
                    <span className="min-w-0 flex-1 truncate text-support" title={entry.source_url}>
                        {entry.source_url}
                    </span>
                    <IconButton
                        size="sm"
                        icon={Copy}
                        label={t(lang, "lib.copy_source")}
                        onClick={() =>
                            void copyText(lang, entry.source_url, t(lang, "history.link_copied"))
                        }
                    />
                </div>
            )}
        </Panel>
    );
}

export default function History({ entries, assets, vaults, categories }: HistoryPageProps) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);
    const originUrl = pathOf(url);

    const assetById = useMemo(() => new Map(assets.map((asset) => [asset.id, asset])), [assets]);
    const liveAsset = (entry: HistoryEntry): MediaAsset | null =>
        entry.asset_exists && entry.asset_id != null
            ? (assetById.get(entry.asset_id) ?? null)
            : null;

    const [filter, setFilter] = useState<HistoryFilter>("all");
    const [query, setQuery] = useState("");
    // The entry of the media already playing here, or else the newest one still on disk.
    const [selectedId, setSelectedId] = useState<number | null>(() => {
        const playing = sessionAssetOn(assets, originUrl);
        const match = entries.find((entry) => {
            const asset = liveAsset(entry);
            return asset !== null && (!playing || asset.id === playing.id);
        });
        return match?.id ?? null;
    });

    const session = usePlayerSession();
    const [followedSrc, setFollowedSrc] = useState(session.track?.src);
    // Follow the session when it moves to another track (auto-advance), before anything is painted.
    if (session.track?.src !== followedSrc) {
        setFollowedSrc(session.track?.src);
        const current = entries.find((entry) => entry.id === selectedId);
        if (current?.asset_id !== session.track?.assetId) {
            const next = entries.find(
                (entry) => entry.asset_id === session.track?.assetId && isMediaEntry(entry)
            );
            if (next) setSelectedId(next.id);
        }
    }

    const shown = useMemo(
        () => entries.filter((entry) => matchesHistory(entry, filter, query)),
        [entries, filter, query]
    );
    const days = useMemo(() => groupHistory(shown), [shown]);
    // The clips of the list, once each, in the order shown: what the player goes through.
    const queue = Array.from(
        new Set(shown.map(liveAsset).filter((asset): asset is MediaAsset => asset !== null))
    );

    const selected = entries.find((entry) => entry.id === selectedId) ?? null;
    const selectedAsset = selected ? liveAsset(selected) : null;

    const play = (asset: MediaAsset) => {
        playTrack(
            trackFromAsset(asset, originUrl),
            queue.map((item) => trackFromAsset(item, originUrl)),
            true
        );
    };
    const select = (entry: HistoryEntry) => {
        setSelectedId(entry.id);
        const asset = liveAsset(entry);
        if (asset) play(asset);
    };
    const step = (delta: 1 | -1) => {
        if (queue.length === 0) return;
        const current = queue.findIndex((asset) => asset.id === selectedAsset?.id);
        const next = queue[current < 0 ? 0 : (current + delta + queue.length) % queue.length];
        const entry = shown.find((item) => item.asset_id === next.id);
        if (entry) select(entry);
    };

    const { actions, move, savingMp3, dialogs } = useClipActions({
        lang,
        vaults,
        categories,
        play,
    });

    const showInLibrary = (asset: MediaAsset) =>
        router.visit(`/biblioteca?vault_id=${asset.vault_id}&asset_id=${asset.id}`);
    const copyLink = (link: string) =>
        void copyText(lang, link, t(lang, "history.link_copied"));

    const entryItems = (entry: HistoryEntry, asset: MediaAsset | null): MenuItem[] => {
        const items: MenuItem[] = [];
        if (asset) {
            items.push({
                label: t(lang, "dl.show_in_library"),
                icon: Library,
                onSelect: () => showInLibrary(asset),
            });
        }
        if (entry.source_url) {
            items.push({
                label: t(lang, "btn.copy_link"),
                icon: Link2,
                onSelect: () => copyLink(entry.source_url),
            });
        }
        return items;
    };

    return (
        <AppLayout
            active="history"
            title={t(lang, "nav.history")}
            subtitle={t(lang, "history.intro")}
            fill
        >
            <div className="@container h-full min-h-0">
                <div className="grid h-full min-h-0 grid-cols-1 gap-4 overflow-auto @min-[60rem]:grid-cols-[minmax(0,1fr)_clamp(25rem,29.5cqw,48.75rem)] @min-[60rem]:grid-rows-[minmax(0,1fr)] @min-[60rem]:overflow-hidden @min-[91rem]:gap-5">
                    <div className="flex min-h-96 min-w-0 flex-col gap-4">
                        <div className="flex shrink-0 flex-wrap items-center gap-3">
                            <Chips<HistoryFilter>
                                label={t(lang, "history.filter_title")}
                                value={filter}
                                onChange={setFilter}
                                options={HISTORY_FILTERS.map(({ code, label }) => ({
                                    value: code,
                                    label: (
                                        <>
                                            {t(lang, label)}
                                            <span className="ml-2 text-label text-muted tabular-nums">
                                                {
                                                    entries.filter((entry) =>
                                                        matchesHistory(entry, code, "")
                                                    ).length
                                                }
                                            </span>
                                        </>
                                    ),
                                }))}
                            />
                            <div className="ml-auto flex flex-1 justify-end gap-2">
                                <Field
                                    type="search"
                                    label={t(lang, "history.search")}
                                    hideLabel
                                    size="sm"
                                    icon={Search}
                                    placeholder={t(lang, "history.search")}
                                    value={query}
                                    onChange={(e) => setQuery(e.target.value)}
                                    className="max-w-[17.5rem] min-w-40 flex-1"
                                />
                                <Menu
                                    label={t(lang, "history.export")}
                                    className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-control border border-line bg-surface px-3 text-support font-medium text-ink transition hover:bg-raised"
                                    items={(["txt", "csv", "json", "xlsx", "pdf"] as const).map(
                                        (ext) => ({
                                            label: `${ext.toUpperCase()} (.${ext})`,
                                            icon: FileText,
                                            onSelect: () => {
                                                const params = new URLSearchParams({ format: ext });
                                                if (filter !== "all") params.set("action", filter);
                                                if (query.trim()) params.set("q", query.trim());
                                                window.location.assign(
                                                    `/api/v1/history/export?${params.toString()}`
                                                );
                                            },
                                        })
                                    )}
                                >
                                    <Download aria-hidden="true" className="size-4" />
                                    <span>{t(lang, "history.export")}</span>
                                </Menu>
                                <IconButton
                                    icon={RefreshCw}
                                    label={t(lang, "history.refresh")}
                                    onClick={() =>
                                        router.reload({
                                            only: ["entries", "assets", "vaults", "categories"],
                                        })
                                    }
                                />
                            </div>
                        </div>

                        <Panel
                            aria-label={t(lang, "nav.history")}
                            className="@container/list min-h-0 flex-1 overflow-y-auto p-2"
                        >
                            {days.length === 0 && (
                                <p className="px-6 py-10 text-center text-support text-muted">
                                    {t(
                                        lang,
                                        entries.length === 0 ? "history.empty" : "history.no_match"
                                    )}
                                </p>
                            )}
                            {days.map((day) => (
                                <div key={day.rows[0][0].id}>
                                    <h2 className="px-3 pt-3 pb-2 text-support font-semibold text-muted">
                                        {dayLabel(lang, day.date)}
                                    </h2>
                                    <ul className="flex flex-col gap-1">
                                        {day.rows.map((row) => {
                                            const [entry] = row;
                                            const asset = liveAsset(entry);
                                            return isMediaEntry(entry) ? (
                                                <MediaRow
                                                    key={entry.id}
                                                    lang={lang}
                                                    entry={entry}
                                                    asset={asset}
                                                    selected={entry.id === selectedId}
                                                    actions={actions}
                                                    extra={entryItems(entry, asset)}
                                                    onSelect={() => select(entry)}
                                                />
                                            ) : (
                                                <EventRow
                                                    key={entry.id}
                                                    lang={lang}
                                                    row={row}
                                                    asset={row.length === 1 ? asset : null}
                                                    selected={entry.id === selectedId}
                                                    onSelect={() => select(entry)}
                                                />
                                            );
                                        })}
                                    </ul>
                                </div>
                            ))}
                            <MiniRoom />
                        </Panel>
                    </div>

                    {selected && !selectedAsset ? (
                        <GonePanel lang={lang} entry={selected} />
                    ) : (
                        <ClipPanel
                            lang={lang}
                            asset={selectedAsset}
                            queue={queue}
                            vaults={vaults}
                            categories={categories}
                            actions={actions}
                            savingMp3={savingMp3}
                            emptyText={t(lang, "history.pick_preview")}
                            onStep={step}
                            onMoveVault={(asset, vaultId) =>
                                void move(asset, vaultId, asset.category_id)
                            }
                            onMoveCategory={(asset, categoryId) =>
                                void move(asset, asset.vault_id, categoryId)
                            }
                            onCopySource={(asset) => copyLink(asset.source_url)}
                            onShowInLibrary={showInLibrary}
                            onClose={() => {
                                if (selectedAsset) closeIfSource(`/media/${selectedAsset.id}`);
                                setSelectedId(null);
                            }}
                        />
                    )}
                </div>
            </div>
            {dialogs}
        </AppLayout>
    );
}
