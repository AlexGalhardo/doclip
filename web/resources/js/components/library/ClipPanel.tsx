import React from "react";
import { ChevronDown, Copy, Film, Library, Music, Pencil, Scissors, Timer, Trash2, X } from "lucide-react";
import { Lang, t } from "../../i18n";
import { isAudioClip, isWebLink, qualityOf, shortLink, categoryTitle } from "../../library";
import { dayKey } from "../../studio";
import { Category, MediaAsset, VaultFolder, formatBytes } from "../../types";
import { MediaPreview } from "../MediaPreview";
import { Button, IconButton } from "../ui/Button";
import { Menu } from "../ui/Menu";
import { MiniRoom, Panel } from "../ui/Panel";
import { ClipActions, canSplit, editClip, splitClip } from "./clipMenu";

/** `created_at` is `dd/mm/yyyy HH:MM` (shared/store.rs). */
function addedText(lang: Lang, createdAt: string): string {
    const [date, time] = createdAt.split(" ");
    const day = dayKey(date, new Date());
    if (day === "history.today") return t(lang, "lib.added_today").replace("{time}", time);
    if (day === "history.yesterday") return t(lang, "lib.added_yesterday").replace("{time}", time);
    return t(lang, "lib.added_on").replace("{date}", date);
}

function DetailRow({
    label,
    children,
    action,
}: {
    label: string;
    children: React.ReactNode;
    action?: React.ReactNode;
}): React.JSX.Element {
    return (
        <div className="flex min-h-12 items-center gap-2 border-t border-line">
            <dt className="w-24 shrink-0 text-support text-muted">{label}</dt>
            <dd className="flex min-w-0 flex-1 items-center gap-1 text-support">
                <span className="min-w-0 flex-1 truncate">{children}</span>
                {action}
            </dd>
        </div>
    );
}

/** A value changed from a menu, so that moving through the choices does not move the file. */
function Choice({
    label,
    value,
    items,
}: {
    label: string;
    value: string;
    items: { label: string; checked: boolean; onSelect: () => void }[];
}): React.JSX.Element {
    return (
        <Menu
            label={`${label}: ${value}`}
            items={items}
            className="flex h-10 w-full items-center justify-between gap-2 rounded-control px-2 text-left hover:bg-raised"
        >
            <span className="min-w-0 truncate">{value}</span>
            <ChevronDown aria-hidden="true" className="size-4 shrink-0 text-muted" />
        </Menu>
    );
}

export function ClipPanel({
    lang,
    asset,
    queue,
    vaults,
    categories,
    actions,
    onStep,
    onMoveVault,
    onMoveCategory,
    onCopySource,
    savingMp3 = false,
    emptyText,
    onShowInLibrary,
    onClose,
}: {
    lang: Lang;
    asset: MediaAsset | null;
    queue: readonly MediaAsset[];
    vaults: readonly VaultFolder[];
    categories: readonly Category[];
    actions: ClipActions;
    onStep: (delta: 1 | -1) => void;
    onMoveVault: (asset: MediaAsset, vaultId: number) => void;
    onMoveCategory: (asset: MediaAsset, categoryId: number | null) => void;
    onCopySource: (asset: MediaAsset) => void;
    savingMp3?: boolean;
    emptyText?: string;
    /** For screens other than the library itself. */
    onShowInLibrary?: (asset: MediaAsset) => void;
    onClose?: () => void;
}): React.JSX.Element {
    if (!asset) {
        return (
            <Panel
                aria-label={t(lang, "lib.clip_details")}
                className="flex min-h-48 flex-col items-center justify-center gap-3 p-6 text-center text-support text-muted"
            >
                <Film aria-hidden="true" className="size-8" />
                <p>{emptyText ?? t(lang, "lib.panel_empty")}</p>
            </Panel>
        );
    }

    const audio = isAudioClip(asset);
    const facts = [
        qualityOf(asset),
        formatBytes(asset.size_bytes, lang),
        addedText(lang, asset.created_at),
    ].filter(Boolean);
    const category = categoryTitle(asset.category_name) || t(lang, "lib.no_category");
    const fileLabel = `${asset.vault_name}/${audio ? "audio" : "video"}/${asset.file_name}`;

    return (
        <Panel aria-label={t(lang, "lib.clip_details")} className="min-h-0 overflow-y-auto">
            <div className="overflow-hidden rounded-t-panel">
                <MediaPreview asset={asset} queue={queue} autoAdvance onStep={onStep} />
            </div>
            <div className="p-5">
                <div className="flex items-start gap-2">
                    <div className="min-w-0 flex-1">
                        <h2 className="text-section font-bold break-words">{asset.title}</h2>
                        <p className="text-support text-muted">{facts.join(" · ")}</p>
                    </div>
                    <IconButton
                        icon={Pencil}
                        label={t(lang, "lib.rename")}
                        onClick={() => actions.rename(asset)}
                    />
                    {onClose && <IconButton icon={X} label={t(lang, "btn.close")} onClick={onClose} />}
                </div>

                {(!audio || onShowInLibrary) && (
                    <div className="mt-4 grid grid-cols-2 gap-2.5">
                        {!audio && (
                            <>
                                <Button icon={Scissors} onClick={() => editClip(asset)} className="px-2">
                                    {t(lang, "btn.edit")}
                                </Button>
                                <Button
                                    icon={Timer}
                                    onClick={() => splitClip(asset)}
                                    disabled={!canSplit(asset)}
                                    title={canSplit(asset) ? undefined : t(lang, "lib.cut60_short")}
                                    className="px-2"
                                >
                                    {t(lang, "lib.cut60")}
                                </Button>
                                <Button
                                    icon={Music}
                                    disabled={savingMp3}
                                    onClick={() => actions.saveMp3(asset)}
                                    className={onShowInLibrary ? "px-2" : "col-span-2 px-2"}
                                >
                                    {t(lang, "lib.save_mp3")}
                                </Button>
                            </>
                        )}
                        {onShowInLibrary && (
                            <Button
                                icon={Library}
                                onClick={() => onShowInLibrary(asset)}
                                className={audio ? "col-span-2 px-2" : "px-2"}
                            >
                                {t(lang, "dl.show_in_library")}
                            </Button>
                        )}
                    </div>
                )}

                <dl className="mt-4">
                    <DetailRow label={t(lang, "lib.playlist")}>
                        <Choice
                            label={t(lang, "lib.change_playlist")}
                            value={asset.vault_name}
                            items={vaults.map((vault) => ({
                                label: vault.name,
                                checked: vault.id === asset.vault_id,
                                onSelect: () => {
                                    if (vault.id !== asset.vault_id) onMoveVault(asset, vault.id);
                                },
                            }))}
                        />
                    </DetailRow>
                    <DetailRow label={t(lang, "lib.category")}>
                        <Choice
                            label={t(lang, "lib.change_category")}
                            value={category}
                            items={[
                                { id: null, name: t(lang, "lib.no_category") },
                                ...categories.map((c) => ({ id: c.id, name: categoryTitle(c.name) })),
                            ].map(
                                (item) => ({
                                    label: item.name,
                                    checked: item.id === asset.category_id,
                                    onSelect: () => {
                                        if (item.id !== asset.category_id) {
                                            onMoveCategory(asset, item.id);
                                        }
                                    },
                                })
                            )}
                        />
                    </DetailRow>
                    {isWebLink(asset.source_url) && (
                        <DetailRow
                            label={t(lang, "lib.source")}
                            action={
                                <IconButton
                                    size="sm"
                                    icon={Copy}
                                    label={t(lang, "lib.copy_source")}
                                    onClick={() => onCopySource(asset)}
                                />
                            }
                        >
                            <span className="px-2" title={asset.source_url}>
                                {shortLink(asset.source_url)}
                            </span>
                        </DetailRow>
                    )}
                    <DetailRow
                        label={t(lang, "lib.file")}
                        action={
                            <IconButton
                                size="sm"
                                icon={Copy}
                                label={t(lang, "lib.copy_path")}
                                onClick={() => actions.copyPath(asset)}
                            />
                        }
                    >
                        <span className="px-2" title={asset.file_path}>
                            {fileLabel}
                        </span>
                    </DetailRow>
                </dl>

                {actions.remove && (
                    <div className="border-t border-line pt-2">
                        <Button variant="quiet" icon={Trash2} onClick={() => actions.remove?.(asset)} className="text-danger! px-1!">
                            {t(lang, "lib.delete_clip")}
                        </Button>
                    </div>
                )}
            </div>
            <MiniRoom />
        </Panel>
    );
}
