import React, { useEffect, useMemo, useRef, useState } from "react";
import { router, usePage } from "@inertiajs/react";
import {
    Copy,
    Download,
    Ellipsis,
    HardDrive,
    Link2,
    ListPlus,
    Pause,
    Pencil,
    Play,
    Search,
    Tag,
    Upload,
    X,
} from "lucide-react";
import { AppLayout } from "../components/AppLayout";
import { ClipDialog, UploadDialog, saveClip } from "../components/library/ClipDialogs";
import { ClipPanel } from "../components/library/ClipPanel";
import { ClipTable } from "../components/library/ClipTable";
import {
    ConfirmDelete,
    DeleteCategoryDialog,
    DeletePlaylistDialog,
} from "../components/library/DeleteDialogs";
import { EditCategoryDialog, EditPlaylistDialog } from "../components/library/EditDialogs";
import { NewCategoryDialog, NewPlaylistDialog } from "../components/library/NewDialogs";
import { PlaylistRail } from "../components/library/PlaylistRail";
import type { ClipActions } from "../components/library/clipMenu";
import { clipCountText, copyText } from "../components/library/text";
import { Button } from "../components/ui/Button";
import { Field } from "../components/ui/Field";
import { Menu, MenuItem } from "../components/ui/Menu";
import { Panel } from "../components/ui/Panel";
import { Segmented } from "../components/ui/Segmented";
import { AssetReply, CompressReply, MovedReply, apiJson, jsonBody, showError } from "../api";
import type { PendingDelete } from "../deletion";
import { Lang, normalizeLang, t } from "../i18n";
import {
    FormatFilter,
    clipsInScope,
    detectPlatform,
    formatTotalDuration,
    isAudioClip,
    matchingClips,
} from "../library";
import { pathOf, trackFromAsset } from "../playerQueue";
import {
    playTrack,
    sessionAssetOn,
    togglePlay,
    useElementState,
    usePlayerSession,
} from "../playerSession";
import {
    Category,
    MediaAsset,
    SharedProps,
    VaultFolder,
    findById,
    formatBytes,
    getSessionDeleteEnabled,
    pushToast,
    subscribeSessionDelete,
    vaultLinkOf,
} from "../types";

interface LibraryPageProps {
    vaults: VaultFolder[];
    assets: MediaAsset[];
    categories: Category[];
}

type OpenDialog =
    | { kind: "upload" }
    | { kind: "new-playlist" }
    | { kind: "new-category" }
    | { kind: "clip"; asset: MediaAsset }
    | { kind: "delete-clip"; asset: MediaAsset }
    // The item is fixed when the dialog opens; its data follows the library.
    | { kind: "edit-playlist" | "delete-playlist"; id: number }
    | { kind: "edit-category" | "delete-category"; id: number };

/** The link box of the header: recognises the site and goes on to the download. */
function LinkBar({ lang }: { lang: Lang }): React.JSX.Element {
    const [link, setLink] = useState("");
    const [error, setError] = useState<string | null>(null);

    const submit = (event: React.FormEvent) => {
        event.preventDefault();
        const url = link.trim();
        if (!url) {
            router.visit("/download/youtube");
            return;
        }
        const platform = detectPlatform(url);
        if (!platform) {
            setError(t(lang, "lib.link_unknown"));
            return;
        }
        router.visit(`/download/${platform}?url=${encodeURIComponent(url)}`);
    };

    return (
        <form data-ui onSubmit={submit} className="flex min-w-64 flex-[1_1_20rem] items-start gap-2">
            <Field
                label={t(lang, "lib.link_label")}
                hideLabel
                size="sm"
                icon={Link2}
                inputMode="url"
                autoComplete="off"
                spellCheck={false}
                placeholder={t(lang, "lib.link_hint")}
                value={link}
                error={error}
                onChange={(e) => {
                    setLink(e.target.value);
                    setError(null);
                }}
                className="max-w-[53.75rem] flex-1"
            />
            <Button type="submit" variant="primary" icon={Download}>
                {t(lang, "btn.download")}
            </Button>
        </form>
    );
}

export default function Library({ vaults, assets, categories }: LibraryPageProps) {
    const { props, url } = usePage<{ [key: string]: unknown }>();
    const originUrl = pathOf(url);
    const shared = props as unknown as SharedProps;
    const lang = normalizeLang(shared.prefs?.lang);

    const [selectedVaultId, setSelectedVaultId] = useState<number | "all">("all");
    const [selectedCategoryId, setSelectedCategoryId] = useState<number | "all">("all");
    const [format, setFormat] = useState<FormatFilter>("all");
    const [search, setSearch] = useState("");
    const [canDelete, setCanDelete] = useState<boolean>(getSessionDeleteEnabled());
    const [dialog, setDialog] = useState<OpenDialog | null>(null);
    const [compressing, setCompressing] = useState(false);
    const closeDialog = () => setDialog(null);

    const [activeId, setActiveId] = useState<number | null>(
        () => sessionAssetOn(assets, null)?.id ?? assets[0]?.id ?? null
    );
    const activeAsset = findById(assets, activeId);
    const session = usePlayerSession();
    const { playing } = useElementState(session.element);
    const [followedSrc, setFollowedSrc] = useState(session.track?.src);
    // Follow the session when it moves to another track (auto-advance), before anything is painted.
    if (session.track?.src !== followedSrc) {
        setFollowedSrc(session.track?.src);
        const next = assets.find((a) => a.id === session.track?.assetId);
        if (next) setActiveId(next.id);
    }

    useEffect(() => subscribeSessionDelete(setCanDelete), []);

    // A reload brings new props under the same URL: applying the link again would undo what the
    // user filtered or selected since then.
    const appliedLink = useRef<string | null>(null);
    useEffect(() => {
        if (appliedLink.current === url) return;
        appliedLink.current = url;
        const { vaultId, assetId } = vaultLinkOf(url);
        if (vaultId !== null && vaults.some((v) => v.id === vaultId)) {
            setSelectedVaultId(vaultId);
            setSelectedCategoryId("all");
            setFormat("all");
            setSearch("");
        }
        if (assetId !== null && assets.some((a) => a.id === assetId)) setActiveId(assetId);
    }, [url, vaults, assets]);

    const selectedVault = selectedVaultId === "all" ? null : findById(vaults, selectedVaultId);
    const selectedCategory =
        selectedCategoryId === "all" ? null : findById(categories, selectedCategoryId);

    const scope = useMemo(
        () =>
            clipsInScope(assets, { vaultId: selectedVaultId, categoryId: selectedCategoryId }),
        [assets, selectedVaultId, selectedCategoryId]
    );
    const clips = useMemo(
        () => matchingClips(scope, { format, search }),
        [scope, format, search]
    );
    const uncompressed = useMemo(
        () =>
            clipsInScope(assets, { vaultId: selectedVaultId, categoryId: "all" }).filter(
                (a) => !a.compressed
            ).length,
        [assets, selectedVaultId]
    );

    useEffect(() => {
        if (clips.length === 0) return;
        if (!clips.some((item) => item.id === activeId)) setActiveId(clips[0].id);
    }, [clips, activeId]);

    const queue = useMemo(
        () => clips.map((item) => trackFromAsset(item, originUrl)),
        [clips, originUrl]
    );

    const play = (asset: MediaAsset) => {
        setActiveId(asset.id);
        playTrack(trackFromAsset(asset, originUrl), queue, true);
    };

    const step = (delta: 1 | -1) => {
        if (clips.length === 0) return;
        const current = clips.findIndex((x) => x.id === activeId);
        play(clips[current < 0 ? 0 : (current + delta + clips.length) % clips.length]);
    };

    const playingHere = playing && clips.some((a) => a.id === session.track?.assetId);
    const playAll = () => {
        if (playingHere && session.element) togglePlay(session.element);
        else if (clips[0]) play(clips[0]);
    };

    const saveMp3 = async (asset: MediaAsset) => {
        try {
            const data = await apiJson<AssetReply>(`/api/v1/assets/${asset.id}/extract-mp3`, {
                method: "POST",
            });
            const name = data.asset?.file_name ?? `${asset.title}.mp3`;
            pushToast("success", t(lang, "msg.mp3_saved").replace("{name}", () => name));
            router.reload();
        } catch (error) {
            showError(lang, error);
        }
    };

    const move = async (asset: MediaAsset, vaultId: number, categoryId: number | null) => {
        try {
            await saveClip(asset, { title: asset.title, vaultId, categoryId });
            pushToast("success", t(lang, "msg.clip_saved"));
            router.reload();
        } catch (error) {
            showError(lang, error);
        }
    };

    const deleteClip = async (asset: MediaAsset) => {
        try {
            await apiJson(`/api/v1/assets/${asset.id}`, { method: "DELETE" });
            if (activeId === asset.id) setActiveId(null);
            pushToast("success", t(lang, "msg.clip_deleted"));
            router.reload();
        } catch (error) {
            showError(lang, error);
        }
    };

    const deletePlaylist = async ({ id, target, removeDiskFiles }: PendingDelete) => {
        const params = new URLSearchParams();
        if (removeDiskFiles) params.set("delete_disk", "true");
        if (target) params.set("target_vault_id", String(target.id));
        try {
            const data = await apiJson<MovedReply>(`/api/v1/vaults/${id}?${params.toString()}`, {
                method: "DELETE",
            });
            pushToast(
                "success",
                target
                    ? t(lang, "msg.playlist_moved_deleted").replace("{n}", String(data.moved))
                    : t(lang, "msg.playlist_deleted")
            );
            if (selectedVaultId === id) setSelectedVaultId(target?.id ?? "all");
            router.reload();
        } catch (error) {
            showError(lang, error);
        }
    };

    const deleteCategory = async ({ id, target }: PendingDelete) => {
        const params = new URLSearchParams();
        if (target) params.set("target_category_id", String(target.id));
        try {
            const data = await apiJson<MovedReply>(`/api/v1/categories/${id}?${params.toString()}`, {
                method: "DELETE",
            });
            pushToast(
                "success",
                target
                    ? t(lang, "msg.category_moved_deleted").replace("{n}", String(data.moved))
                    : t(lang, "msg.category_deleted")
            );
            if (selectedCategoryId === id) setSelectedCategoryId(target?.id ?? "all");
            router.reload();
        } catch (error) {
            showError(lang, error);
        }
    };

    const dialogVault =
        dialog?.kind === "edit-playlist" || dialog?.kind === "delete-playlist"
            ? findById(vaults, dialog.id)
            : null;
    const dialogCategory =
        dialog?.kind === "edit-category" || dialog?.kind === "delete-category"
            ? findById(categories, dialog.id)
            : null;
    const dialogCategoryClips = assets.filter((a) => a.category_id === dialogCategory?.id).length;

    const compress = async () => {
        if (compressing || uncompressed === 0) return;
        setCompressing(true);
        try {
            const data = await apiJson<CompressReply>(
                "/api/v1/assets/compress",
                jsonBody("POST", {
                    vault_id: selectedVaultId === "all" ? null : selectedVaultId,
                })
            );
            pushToast(
                "success",
                t(lang, "msg.compressed")
                    .replace("{n}", String(data.compressed_count))
                    .replace("{size}", formatBytes(data.saved_bytes, lang))
            );
            router.reload();
        } catch (error) {
            showError(lang, error);
        } finally {
            setCompressing(false);
        }
    };

    const actions: ClipActions = {
        play,
        rename: (asset) => setDialog({ kind: "clip", asset }),
        saveMp3: (asset) => void saveMp3(asset),
        copyPath: (asset) => void copyText(lang, asset.file_path, t(lang, "msg.path_copied")),
        remove: canDelete ? (asset) => setDialog({ kind: "delete-clip", asset }) : undefined,
    };

    const editPlaylist = (vault: VaultFolder) =>
        setDialog({ kind: "edit-playlist", id: vault.id });
    const copyFolder = (vault: VaultFolder) =>
        void copyText(lang, vault.folder_path, t(lang, "msg.path_copied"));

    const headerMenu: MenuItem[] = [
        {
            label: t(lang, "lib.new_playlist"),
            icon: ListPlus,
            onSelect: () => setDialog({ kind: "new-playlist" }),
        },
        {
            label: t(lang, "lib.new_category"),
            icon: Tag,
            onSelect: () => setDialog({ kind: "new-category" }),
        },
        {
            label: t(lang, "lib.compress"),
            icon: HardDrive,
            disabled: compressing || uncompressed === 0,
            onSelect: () => void compress(),
        },
    ];
    if (selectedVault) {
        headerMenu.push(
            {
                label: t(lang, "lib.edit_playlist"),
                icon: Pencil,
                onSelect: () => editPlaylist(selectedVault),
            },
            {
                label: t(lang, "lib.copy_folder"),
                icon: Copy,
                onSelect: () => copyFolder(selectedVault),
            }
        );
    }

    const header = (
        <>
            <h1 className="mr-7 shrink-0 text-title leading-tight font-bold">
                {t(lang, "nav.library")}
            </h1>
            <LinkBar lang={lang} />
            <div className="ml-auto flex items-center gap-2">
                <Button icon={Upload} onClick={() => setDialog({ kind: "upload" })}>
                    {t(lang, "lib.send_file")}
                </Button>
                <Menu
                    label={t(lang, "lib.more")}
                    items={headerMenu}
                    className="inline-flex size-button items-center justify-center rounded-control text-muted hover:bg-raised hover:text-fg"
                >
                    <Ellipsis aria-hidden="true" className="size-5" />
                </Menu>
            </div>
        </>
    );

    const videos = scope.filter((a) => !isAudioClip(a)).length;
    const audios = scope.length - videos;
    const facts = [
        clips.length === scope.length
            ? clipCountText(lang, scope.length)
            : t(lang, "lib.clips_shown")
                  .replace("{n}", String(clips.length))
                  .replace("{total}", String(scope.length)),
        videos > 0 &&
            audios > 0 &&
            `${
                videos === 1
                    ? t(lang, "lib.videos_one")
                    : t(lang, "lib.videos_many").replace("{n}", String(videos))
            }, ${
                audios === 1
                    ? t(lang, "lib.audios_one")
                    : t(lang, "lib.audios_many").replace("{n}", String(audios))
            }`,
        formatTotalDuration(scope.reduce((sum, a) => sum + Math.max(0, a.duration_secs), 0)),
        formatBytes(
            // The folders on disk, as in the list at the side; a category is only a set of clips.
            selectedCategory
                ? scope.reduce((sum, a) => sum + a.size_bytes, 0)
                : (selectedVault ? [selectedVault] : vaults).reduce((sum, v) => sum + v.size_bytes, 0),
            lang
        ),
    ].filter(Boolean);
    const filtered = search.trim() !== "" || format !== "all" || selectedCategory !== null;

    return (
        <AppLayout active="library" title={t(lang, "nav.library")} header={header} fill>
            <div className="@container h-full min-h-0">
                <div className="grid h-full min-h-0 grid-cols-1 gap-4 overflow-auto @min-[60rem]:grid-cols-[15.25rem_minmax(0,1fr)_clamp(25rem,29.5cqw,48.75rem)] @min-[60rem]:grid-rows-[minmax(0,1fr)] @min-[60rem]:overflow-hidden @min-[91rem]:grid-cols-[18.125rem_minmax(0,1fr)_clamp(25rem,29.5cqw,48.75rem)] @min-[91rem]:gap-5 @min-[133rem]:grid-cols-[20rem_minmax(0,1fr)_clamp(25rem,29.5cqw,48.75rem)]">
                    <PlaylistRail
                        lang={lang}
                        vaults={vaults}
                        assets={assets}
                        categories={categories}
                        selectedVaultId={selectedVaultId}
                        selectedCategoryId={selectedCategoryId}
                        onSelectVault={(id) => {
                            setSelectedVaultId(id);
                            setSelectedCategoryId("all");
                        }}
                        onToggleCategory={(id) => {
                            if (selectedCategoryId === id) {
                                setSelectedCategoryId("all");
                                return;
                            }
                            setSelectedCategoryId(id);
                            const inPlaylist = assets.some(
                                (a) => a.vault_id === selectedVaultId && a.category_id === id
                            );
                            if (!inPlaylist) setSelectedVaultId("all");
                        }}
                        onNewPlaylist={() => setDialog({ kind: "new-playlist" })}
                        onNewCategory={() => setDialog({ kind: "new-category" })}
                        onEditPlaylist={editPlaylist}
                        onCopyFolder={copyFolder}
                        onDeletePlaylist={
                            canDelete
                                ? (vault) => setDialog({ kind: "delete-playlist", id: vault.id })
                                : undefined
                        }
                        onEditCategory={(category) =>
                            setDialog({ kind: "edit-category", id: category.id })
                        }
                        uncompressed={uncompressed}
                        compressing={compressing}
                        onCompress={() => void compress()}
                    />

                    <Panel className="@container/list flex min-h-96 min-w-0 flex-col">
                        <div className="flex shrink-0 flex-col gap-3 px-5 pt-4 pb-2">
                            <div className="flex items-start justify-between gap-3">
                                <div className="min-w-0">
                                    <h2 className="truncate text-section font-bold">
                                        {selectedVault?.name ?? t(lang, "lib.all_title")}
                                    </h2>
                                    <p className="text-support text-muted">{facts.join(" · ")}</p>
                                    {selectedVault?.description && (
                                        <p className="truncate text-support text-muted">
                                            {selectedVault.description}
                                        </p>
                                    )}
                                </div>
                                <Button
                                    icon={playingHere ? Pause : Play}
                                    disabled={clips.length === 0}
                                    onClick={playAll}
                                >
                                    {t(lang, playingHere ? "btn.pause" : "lib.play_all")}
                                </Button>
                            </div>
                            <div className="flex flex-wrap gap-3">
                                <Field
                                    type="search"
                                    label={t(lang, "lib.search")}
                                    hideLabel
                                    size="sm"
                                    icon={Search}
                                    placeholder={t(lang, "lib.search")}
                                    value={search}
                                    onChange={(e) => setSearch(e.target.value)}
                                    className="min-w-40 flex-1"
                                />
                                <Segmented<FormatFilter>
                                    label={t(lang, "lib.format")}
                                    value={format}
                                    onChange={setFormat}
                                    options={[
                                        { value: "all", label: t(lang, "lib.f_all") },
                                        { value: "mp4", label: t(lang, "lib.f_video") },
                                        { value: "mp3", label: t(lang, "lib.f_audio") },
                                    ]}
                                />
                            </div>
                            {selectedCategory && (
                                <div>
                                    <button
                                        type="button"
                                        onClick={() => setSelectedCategoryId("all")}
                                        title={t(lang, "lib.all_categories")}
                                        className="inline-flex h-9 cursor-pointer items-center gap-2 rounded-full border border-accent bg-accent-soft px-4 text-support font-semibold text-accent"
                                    >
                                        {t(lang, "lib.filtered_category").replace(
                                            "{name}",
                                            () => selectedCategory.name
                                        )}
                                        <X aria-hidden="true" className="size-4" />
                                    </button>
                                </div>
                            )}
                        </div>

                        <div className="min-h-0 flex-1 overflow-y-auto pb-1">
                            {clips.length === 0 ? (
                                <div className="flex flex-col items-center gap-3 px-6 py-10 text-center text-support text-muted">
                                    <p>{t(lang, filtered ? "lib.no_match" : "lib.empty")}</p>
                                    {filtered && (
                                        <Button
                                            onClick={() => {
                                                setSearch("");
                                                setFormat("all");
                                                setSelectedCategoryId("all");
                                            }}
                                        >
                                            {t(lang, "lib.clear_filters")}
                                        </Button>
                                    )}
                                </div>
                            ) : (
                                <ClipTable
                                    lang={lang}
                                    clips={clips}
                                    selectedId={activeId}
                                    playing={playing && session.track?.assetId === activeId}
                                    actions={actions}
                                />
                            )}
                        </div>
                    </Panel>

                    <ClipPanel
                        lang={lang}
                        asset={clips.length > 0 ? activeAsset : null}
                        queue={clips}
                        vaults={vaults}
                        categories={categories}
                        actions={actions}
                        onStep={step}
                        onMoveVault={(asset, vaultId) =>
                            void move(asset, vaultId, asset.category_id)
                        }
                        onMoveCategory={(asset, categoryId) =>
                            void move(asset, asset.vault_id, categoryId)
                        }
                        onCopySource={(asset) =>
                            void copyText(lang, asset.source_url, t(lang, "history.link_copied"))
                        }
                    />
                </div>
            </div>

            {dialog?.kind === "upload" && (
                <UploadDialog
                    lang={lang}
                    vaults={vaults}
                    categories={categories}
                    initialVaultId={selectedVault?.id ?? null}
                    initialCategoryId={selectedCategory?.id ?? null}
                    onClose={closeDialog}
                />
            )}
            {dialog?.kind === "new-playlist" && (
                <NewPlaylistDialog lang={lang} vaults={vaults} onClose={closeDialog} />
            )}
            {dialog?.kind === "new-category" && (
                <NewCategoryDialog lang={lang} categories={categories} onClose={closeDialog} />
            )}
            {dialog?.kind === "clip" && (
                <ClipDialog
                    lang={lang}
                    asset={dialog.asset}
                    vaults={vaults}
                    categories={categories}
                    onClose={closeDialog}
                />
            )}
            {dialog?.kind === "delete-clip" && (
                <ConfirmDelete
                    lang={lang}
                    title={t(lang, "delete.clip_title").replace("{name}", () => dialog.asset.title)}
                    summary={[dialog.asset.file_path, t(lang, "lib.delete_clip_summary")]}
                    confirmLabel={t(lang, "lib.delete_clip")}
                    onConfirm={() => deleteClip(dialog.asset)}
                    onClose={closeDialog}
                />
            )}
            {dialog?.kind === "edit-playlist" && dialogVault && (
                <EditPlaylistDialog
                    lang={lang}
                    vault={dialogVault}
                    vaults={vaults}
                    canDelete={canDelete}
                    onDelete={() => setDialog({ kind: "delete-playlist", id: dialogVault.id })}
                    onClose={closeDialog}
                />
            )}
            {dialog?.kind === "delete-playlist" && dialogVault && (
                <DeletePlaylistDialog
                    lang={lang}
                    vault={dialogVault}
                    vaults={vaults}
                    onDelete={deletePlaylist}
                    onClose={closeDialog}
                />
            )}
            {dialog?.kind === "edit-category" && dialogCategory && (
                <EditCategoryDialog
                    lang={lang}
                    category={dialogCategory}
                    categories={categories}
                    clipCount={dialogCategoryClips}
                    canDelete={canDelete}
                    onDelete={() =>
                        setDialog({ kind: "delete-category", id: dialogCategory.id })
                    }
                    onClose={closeDialog}
                />
            )}
            {dialog?.kind === "delete-category" && dialogCategory && (
                <DeleteCategoryDialog
                    lang={lang}
                    category={dialogCategory}
                    categories={categories}
                    clipCount={dialogCategoryClips}
                    onDelete={deleteCategory}
                    onClose={closeDialog}
                />
            )}
        </AppLayout>
    );
}
