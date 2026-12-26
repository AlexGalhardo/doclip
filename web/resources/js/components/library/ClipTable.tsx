import React from "react";
import { AudioLines, CircleCheck, Ellipsis, Film, Scissors, Timer } from "lucide-react";
import { Lang, t } from "../../i18n";
import { isAudioClip, qualityOf, categoryTitle } from "../../library";
import { MediaAsset, formatBytes, formatDuration } from "../../types";
import { IconButton } from "../ui/Button";
import { Menu } from "../ui/Menu";
import { Handle } from "../ui/Panel";
import { cx } from "../ui/cx";
import { ClipActions, canSplit, clipMenu, editClip, splitClip } from "./clipMenu";
import { originText } from "./text";

/*
 * The name comes first: as the list narrows, the quality, the origin, the category and the length
 * leave, in that order.
 */
const COLUMNS = {
    origin: "hidden w-32 @min-[67.5rem]/list:table-cell",
    category: "hidden w-38 @min-[53.75rem]/list:table-cell",
    duration: "hidden w-22 @min-[43.75rem]/list:table-cell",
    size: "w-28",
    quality: "hidden w-26 @min-[80rem]/list:table-cell",
};

function Thumb({ asset }: { asset: MediaAsset }): React.JSX.Element {
    const audio = isAudioClip(asset);
    return (
        <span className="relative flex h-14 w-25 shrink-0 items-center justify-center overflow-hidden rounded bg-raised text-muted">
            {asset.thumbnail_path ? (
                <img
                    src={`/thumb/${asset.id}`}
                    alt=""
                    loading="lazy"
                    className="size-full object-cover"
                />
            ) : audio ? (
                <AudioLines aria-hidden="true" className="size-6" />
            ) : (
                <Film aria-hidden="true" className="size-6" />
            )}
            <span className="absolute right-1 bottom-1 rounded bg-[#000000cc] px-1 text-floor font-semibold text-[#fff] @min-[43.75rem]/list:hidden">
                {formatDuration(asset.duration_secs)}
            </span>
        </span>
    );
}

export function ClipTable({
    lang,
    clips,
    selectedId,
    playing,
    actions,
}: {
    lang: Lang;
    clips: readonly MediaAsset[];
    selectedId: number | null;
    playing: boolean;
    actions: ClipActions;
}): React.JSX.Element {
    const heading = "px-2 py-2 text-left text-label font-semibold text-muted";
    return (
        <table className="w-full table-fixed border-separate border-spacing-y-0.5 px-1">
            <caption className="sr-only">{t(lang, "lib.clips")}</caption>
            <thead className="sticky top-0 z-10 bg-surface">
                <tr>
                    <th scope="col" className={cx(heading, "border-b border-line pl-5")}>
                        {t(lang, "lib.col_name")}
                    </th>
                    <th scope="col" className={cx(heading, "border-b border-line", COLUMNS.origin)}>
                        {t(lang, "lib.col_origin")}
                    </th>
                    <th scope="col" className={cx(heading, "border-b border-line", COLUMNS.category)}>
                        {t(lang, "lib.col_category")}
                    </th>
                    <th scope="col" className={cx(heading, "border-b border-line", COLUMNS.duration)}>
                        {t(lang, "lib.col_duration")}
                    </th>
                    <th scope="col" className={cx(heading, "border-b border-line", COLUMNS.size)}>
                        {t(lang, "lib.col_size")}
                    </th>
                    <th scope="col" className={cx(heading, "border-b border-line", COLUMNS.quality)}>
                        {t(lang, "lib.col_quality")}
                    </th>
                    <th scope="col" className="w-0 border-b border-line">
                        <span className="sr-only">{t(lang, "lib.col_actions")}</span>
                    </th>
                </tr>
            </thead>
            <tbody>
                {clips.map((asset) => {
                    const selected = asset.id === selectedId;
                    const cell = cx(
                        "truncate px-2 text-support",
                        selected ? "bg-accent-soft" : "group-hover:bg-raised"
                    );
                    return (
                        <tr
                            key={asset.id}
                            onClick={() => actions.play(asset)}
                            className="group relative h-[4.375rem] cursor-pointer"
                        >
                            <td
                                className={cx(
                                    "relative rounded-l-control py-1 pr-2 pl-5",
                                    selected ? "bg-accent-soft" : "group-hover:bg-raised"
                                )}
                            >
                                {selected && <Handle />}
                                <span className="flex min-w-0 items-center gap-4">
                                    <Thumb asset={asset} />
                                    <span className="min-w-0">
                                        <button
                                            type="button"
                                            aria-current={selected ? "true" : undefined}
                                            title={asset.title}
                                            className="block max-w-full cursor-pointer truncate rounded text-left text-body font-semibold"
                                        >
                                            {asset.title}
                                        </button>
                                        <span className="block truncate text-support text-muted">
                                            {asset.vault_name}
                                            {selected && playing && (
                                                <span className="text-accent">
                                                    {" · "}
                                                    {t(lang, "player.playing")}
                                                </span>
                                            )}
                                        </span>
                                    </span>
                                </span>
                            </td>
                            <td className={cx(cell, "text-muted", COLUMNS.origin)}>
                                {originText(lang, asset.platform)}
                            </td>
                            <td className={cx(cell, COLUMNS.category)}>
                                {asset.category_name && (
                                    <span className="flex items-center gap-2">
                                        <span
                                            aria-hidden="true"
                                            className="size-2.5 shrink-0 rounded-full"
                                            style={{ backgroundColor: asset.category_color }}
                                        />
                                        <span className="truncate">{categoryTitle(asset.category_name)}</span>
                                    </span>
                                )}
                            </td>
                            <td className={cx(cell, "text-muted tabular-nums", COLUMNS.duration)}>
                                {formatDuration(asset.duration_secs)}
                            </td>
                            <td
                                className={cx(
                                    cell,
                                    "rounded-r-control text-muted tabular-nums",
                                    COLUMNS.size,
                                    "@min-[80rem]/list:rounded-r-none"
                                )}
                            >
                                <span className="flex items-center gap-1.5">
                                    {formatBytes(asset.size_bytes, lang)}
                                    {asset.compressed && (
                                        <span role="img" aria-label={t(lang, "lbl.compressed")} title={t(lang, "lbl.compressed")}>
                                            <CircleCheck aria-hidden="true" className="size-3.5 text-ok" />
                                        </span>
                                    )}
                                </span>
                            </td>
                            <td className={cx(cell, "rounded-r-control text-muted", COLUMNS.quality)}>
                                {qualityOf(asset)}
                            </td>
                            {/* Over the last columns, so it positions against the row. */}
                            <td className="w-0 p-0">
                                <div
                                    onClick={(event) => event.stopPropagation()}
                                    // As wide as the columns it takes the place of.
                                    className={cx(
                                        "absolute top-1/2 right-1 flex min-w-28 -translate-y-1/2 justify-end gap-1 rounded-control py-1 @min-[80rem]/list:min-w-54",
                                        selected ? "bg-accent-soft" : "bg-raised",
                                        "pointer-events-none opacity-0 group-focus-within:pointer-events-auto group-focus-within:opacity-100",
                                        "group-hover:pointer-events-auto group-hover:opacity-100",
                                        "has-aria-expanded:pointer-events-auto has-aria-expanded:opacity-100"
                                    )}
                                >
                                    {!isAudioClip(asset) && (
                                        <IconButton
                                            size="sm"
                                            icon={Scissors}
                                            label={t(lang, "lib.edit_video")}
                                            onClick={() => editClip(asset)}
                                        />
                                    )}
                                    {canSplit(asset) && (
                                        <IconButton
                                            size="sm"
                                            icon={Timer}
                                            label={t(lang, "lib.cut60")}
                                            onClick={() => splitClip(asset)}
                                        />
                                    )}
                                    <Menu
                                        label={t(lang, "lib.row_actions").replace("{name}", () => asset.title)}
                                        items={clipMenu(lang, asset, actions)}
                                        className="inline-flex size-9 items-center justify-center rounded-control text-muted hover:bg-raised hover:text-fg"
                                    >
                                        <Ellipsis aria-hidden="true" className="size-5" />
                                    </Menu>
                                </div>
                            </td>
                        </tr>
                    );
                })}
            </tbody>
        </table>
    );
}
