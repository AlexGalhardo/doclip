import React from "react";
import { Copy, Ellipsis, HardDrive, LayoutGrid, Pencil, Plus, Tag, Trash2 } from "lucide-react";
import { Lang, t } from "../../i18n";
import { Category, MediaAsset, VaultFolder, formatBytes, vaultCoverUrl } from "../../types";
import { Button, IconButton } from "../ui/Button";
import { Menu, MenuItem } from "../ui/Menu";
import { Handle, Panel, rowClass } from "../ui/Panel";
import { cx } from "../ui/cx";
import { clipCountText } from "./text";
import { categoryTitle } from "../../library";

export function PlaylistCover({
    vault,
    className,
}: {
    vault: VaultFolder;
    className: string;
}): React.JSX.Element {
    const url = vaultCoverUrl(vault);
    const leaf = vault.name.split("/").pop() ?? vault.name;
    return (
        <span
            aria-hidden="true"
            className={cx(
                "flex shrink-0 items-center justify-center overflow-hidden rounded bg-raised font-semibold text-muted uppercase",
                className
            )}
        >
            {url ? (
                <img src={url} alt="" className="size-full object-cover" />
            ) : (
                leaf.replace(/[^a-z0-9]/gi, "").slice(0, 2)
            )}
        </span>
    );
}

/** Shown on the selected row, on hover and on keyboard focus. */
function RowMenu({
    label,
    items,
    shown,
}: {
    label: string;
    items: readonly MenuItem[];
    shown: boolean;
}): React.JSX.Element {
    return (
        <span
            className={cx(
                "absolute top-0.5 right-1",
                !shown &&
                    "opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 has-aria-expanded:opacity-100"
            )}
        >
            <Menu
                label={label}
                items={items}
                className="inline-flex size-9 items-center justify-center rounded-control text-muted hover:bg-raised hover:text-fg"
            >
                <Ellipsis aria-hidden="true" className="size-5" />
            </Menu>
        </span>
    );
}

function Heading({
    title,
    addLabel,
    onAdd,
}: {
    title: string;
    addLabel: string;
    onAdd: () => void;
}): React.JSX.Element {
    return (
        <div className="flex items-center justify-between gap-2 px-2.5 pb-1">
            <h2 className="truncate text-body font-semibold">{title}</h2>
            <IconButton size="sm" icon={Plus} label={addLabel} onClick={onAdd} />
        </div>
    );
}

export interface PlaylistRailProps {
    lang: Lang;
    vaults: readonly VaultFolder[];
    assets: readonly MediaAsset[];
    categories: readonly Category[];
    selectedVaultId: number | "all";
    selectedCategoryId: number | "all";
    onSelectVault: (id: number | "all") => void;
    onToggleCategory: (id: number) => void;
    onNewPlaylist: () => void;
    onNewCategory: () => void;
    onEditPlaylist: (vault: VaultFolder) => void;
    onCopyFolder: (vault: VaultFolder) => void;
    /** Absent while deleting is locked for this session. */
    onDeletePlaylist?: (vault: VaultFolder) => void;
    onEditCategory: (category: Category) => void;
    uncompressed: number;
    compressing: boolean;
    onCompress: () => void;
}

export function PlaylistRail(props: PlaylistRailProps): React.JSX.Element {
    const { lang, vaults, assets, selectedVaultId, selectedCategoryId } = props;
    const totalBytes = vaults.reduce((sum, vault) => sum + vault.size_bytes, 0);
    const row = "flex h-14 w-full cursor-pointer items-center gap-3 rounded-control pr-2 pl-3 text-left";
    const name = "block truncate pr-8 text-support font-semibold";
    const facts = "block truncate text-label text-muted";

    return (
        <Panel className="flex min-h-0 flex-col" aria-label={t(lang, "lib.playlists")}>
            <div className="min-h-0 flex-1 overflow-y-auto p-2 pt-3">
                <Heading
                    title={t(lang, "lib.playlists")}
                    addLabel={t(lang, "lib.new_playlist")}
                    onAdd={props.onNewPlaylist}
                />
                <ul className="flex flex-col gap-0.5">
                    <li className={rowClass(selectedVaultId === "all")}>
                        {selectedVaultId === "all" && <Handle />}
                        <button
                            type="button"
                            aria-current={selectedVaultId === "all" ? "true" : undefined}
                            onClick={() => props.onSelectVault("all")}
                            className={row}
                        >
                            <span className="flex size-10 shrink-0 items-center justify-center rounded bg-raised text-accent">
                                <LayoutGrid aria-hidden="true" className="size-5" />
                            </span>
                            <span className="min-w-0 flex-1">
                                <span className={name}>{t(lang, "lib.all")}</span>
                                <span className={facts}>
                                    {clipCountText(lang, assets.length)} · {formatBytes(totalBytes, lang)}
                                </span>
                            </span>
                        </button>
                    </li>
                    {vaults.map((vault) => {
                        const selected = selectedVaultId === vault.id;
                        const items: MenuItem[] = [
                            {
                                label: t(lang, "lib.edit_playlist"),
                                icon: Pencil,
                                onSelect: () => props.onEditPlaylist(vault),
                            },
                            {
                                label: t(lang, "lib.copy_folder"),
                                icon: Copy,
                                onSelect: () => props.onCopyFolder(vault),
                            },
                        ];
                        if (props.onDeletePlaylist) {
                            items.push({
                                label: t(lang, "lib.delete_playlist"),
                                icon: Trash2,
                                danger: true,
                                onSelect: () => props.onDeletePlaylist?.(vault),
                            });
                        }
                        return (
                            <li key={vault.id} className={cx("group", rowClass(selected))}>
                                {selected && <Handle />}
                                <button
                                    type="button"
                                    aria-current={selected ? "true" : undefined}
                                    onClick={() => props.onSelectVault(vault.id)}
                                    title={vault.name}
                                    className={row}
                                >
                                    <PlaylistCover vault={vault} className="size-10 text-label" />
                                    <span className="min-w-0 flex-1">
                                        <span className={name}>{vault.name}</span>
                                        <span className={facts}>
                                            {clipCountText(lang, vault.asset_count)} ·{" "}
                                            {formatBytes(vault.size_bytes, lang)}
                                        </span>
                                    </span>
                                </button>
                                <RowMenu
                                    label={t(lang, "lib.playlist_actions").replace(
                                        "{name}",
                                        () => vault.name
                                    )}
                                    items={items}
                                    shown={selected}
                                />
                            </li>
                        );
                    })}
                </ul>

                <div className="mt-3 border-t border-line pt-2">
                    <Heading
                        title={t(lang, "lib.categories")}
                        addLabel={t(lang, "lib.new_category")}
                        onAdd={props.onNewCategory}
                    />
                    <ul className="flex flex-col">
                        {props.categories.map((category) => {
                            const selected = selectedCategoryId === category.id;
                            const count = assets.filter((a) => a.category_id === category.id).length;
                            return (
                                <li key={category.id} className={cx("group", rowClass(selected))}>
                                    {selected && <Handle />}
                                    <button
                                        type="button"
                                        aria-pressed={selected}
                                        onClick={() => props.onToggleCategory(category.id)}
                                        className="flex h-9 w-full cursor-pointer items-center gap-3 rounded-control pr-10 pl-3 text-left text-support"
                                    >
                                        <span
                                            aria-hidden="true"
                                            className="size-2.5 shrink-0 rounded-full"
                                            style={{ backgroundColor: category.color }}
                                        />
                                        <span className="min-w-0 flex-1 truncate">
                                            {categoryTitle(category.name)}
                                        </span>
                                        <span className="text-muted tabular-nums">{count}</span>
                                    </button>
                                    <RowMenu
                                        label={t(lang, "lib.category_actions").replace(
                                            "{name}",
                                            () => categoryTitle(category.name)
                                        )}
                                        items={[
                                            {
                                                label: t(lang, "lib.edit_category"),
                                                icon: Tag,
                                                onSelect: () => props.onEditCategory(category),
                                            },
                                        ]}
                                        shown={selected}
                                    />
                                </li>
                            );
                        })}
                    </ul>
                </div>
            </div>

            <div className="shrink-0 border-t border-line p-3">
                {props.uncompressed > 0 ? (
                    <>
                        <p className="pb-2 text-label text-muted">
                            {props.uncompressed === 1
                                ? t(lang, "lib.free_space_one")
                                : t(lang, "lib.free_space_many").replace(
                                      "{n}",
                                      String(props.uncompressed)
                                  )}
                        </p>
                        <Button
                            icon={HardDrive}
                            disabled={props.compressing}
                            onClick={props.onCompress}
                            className="w-full"
                        >
                            {t(lang, props.compressing ? "lib.compressing" : "lib.compress")}
                        </Button>
                    </>
                ) : (
                    <p className="text-label text-muted">{t(lang, "lib.all_compressed")}</p>
                )}
            </div>
        </Panel>
    );
}
