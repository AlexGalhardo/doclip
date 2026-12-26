import React, { useMemo, useState } from "react";
import { Lang, t } from "../i18n";
import { PickerChip, filterLibrary } from "../studio";
import { MediaAsset, VaultFolder, formatBytes, formatDuration } from "../types";

interface LibraryPickerProps {
    lang: Lang;
    assets: readonly MediaAsset[];
    vaults: readonly VaultFolder[];
    selectedId: number;
    /** Hides videos up to this many seconds. */
    longerThan?: number;
    /** The uploaded file, while it is the source instead of a library video. */
    upload: { name: string; meta: string } | null;
    onSelect: (asset: MediaAsset) => void;
    onUpload: (file: File) => void;
}

function assetMeta(lang: Lang, asset: MediaAsset): string {
    const shortSide = Math.min(asset.width, asset.height);
    return [asset.vault_name, shortSide > 0 ? `${shortSide}p` : "", formatBytes(asset.size_bytes, lang)]
        .filter(Boolean)
        .join(" · ");
}

export function LibraryPicker({
    lang,
    assets,
    vaults,
    selectedId,
    longerThan = 0,
    upload,
    onSelect,
    onUpload,
}: LibraryPickerProps): React.JSX.Element {
    const [chip, setChip] = useState<PickerChip>("recent");
    const [query, setQuery] = useState("");

    const list = useMemo(
        () => filterLibrary(assets, chip, query, longerThan, selectedId),
        [assets, chip, query, longerThan, selectedId]
    );
    const chips = useMemo(() => {
        const withVideos = new Set(
            filterLibrary(assets, "all", "", longerThan).map((a) => a.vault_id)
        );
        return [
            { value: "recent" as PickerChip, label: t(lang, "picker.recent") },
            ...vaults
                .filter((v) => withVideos.has(v.id))
                .map((v) => ({ value: v.id as PickerChip, label: v.name })),
            { value: "all" as PickerChip, label: t(lang, "picker.all") },
        ];
    }, [assets, vaults, longerThan, lang]);

    return (
        <div className="flex max-h-[28rem] min-h-0 flex-col gap-2.5 rounded-md border border-slate-800 bg-slate-900/70 p-3 @2xl:sticky @2xl:top-24 @2xl:row-span-2 @2xl:h-[calc(100vh-7.5rem)] @2xl:max-h-none @6xl:row-span-1">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <h2 className="text-base font-bold text-white">{t(lang, "picker.title")}</h2>
                <label className="cursor-pointer rounded-md border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs font-semibold text-slate-200 hover:bg-slate-800 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-[var(--accent)]">
                    {t(lang, "picker.upload")}
                    <input
                        type="file"
                        accept="video/*"
                        className="sr-only"
                        onChange={(e) => {
                            const file = e.target.files?.[0];
                            // Cleared so that picking the same file again still reports a change.
                            e.target.value = "";
                            if (file) onUpload(file);
                        }}
                    />
                </label>
            </div>
            <input
                type="search"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder={t(lang, "picker.search")}
                aria-label={t(lang, "picker.search")}
                className="w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
            />
            <div className="flex flex-wrap gap-1.5">
                {chips.map((item) => (
                    <button
                        key={item.value}
                        type="button"
                        aria-pressed={chip === item.value}
                        onClick={() => setChip(item.value)}
                        className={`rounded-full border px-3 py-1 text-xs font-semibold ${
                            chip === item.value
                                ? "accent-soft accent-text"
                                : "border-slate-700 text-slate-400 hover:bg-slate-800"
                        }`}
                    >
                        {item.label}
                    </button>
                ))}
            </div>
            {longerThan > 0 && (
                <p className="text-xs text-slate-400">{t(lang, "picker.only_long")}</p>
            )}

            <ul className="min-h-0 flex-1 space-y-1 overflow-y-auto">
                {upload && (
                    <li className="accent-soft rounded-md border p-2">
                        <div className="truncate text-sm font-semibold text-white">
                            {upload.name}
                        </div>
                        <div className="text-xs text-slate-400">{upload.meta}</div>
                    </li>
                )}
                {list.map((asset) => {
                    const active = !upload && asset.id === selectedId;
                    return (
                        <li key={asset.id}>
                            <button
                                type="button"
                                aria-pressed={active}
                                onClick={() => onSelect(asset)}
                                className={`flex w-full items-center gap-2.5 rounded-md border p-1.5 text-left ${
                                    active
                                        ? "accent-soft"
                                        : "border-transparent hover:bg-slate-800/60"
                                }`}
                            >
                                <span className="relative aspect-video w-[30%] max-w-36 shrink-0 overflow-hidden rounded bg-slate-800">
                                    {asset.thumbnail_path && (
                                        <img
                                            src={`/thumb/${asset.id}`}
                                            alt=""
                                            loading="lazy"
                                            className="h-full w-full object-cover"
                                        />
                                    )}
                                    <span className="absolute right-1 bottom-1 rounded bg-black px-1 text-[0.65rem] text-white">
                                        {formatDuration(asset.duration_secs)}
                                    </span>
                                </span>
                                <span className="min-w-0 flex-1">
                                    <span className="block truncate text-sm font-semibold text-white">
                                        {asset.title}
                                    </span>
                                    <span className="block truncate text-xs text-slate-400">
                                        {assetMeta(lang, asset)}
                                    </span>
                                    {active && (
                                        <span className="accent-text block text-xs font-semibold">
                                            {t(lang, "picker.selected")}
                                        </span>
                                    )}
                                </span>
                            </button>
                        </li>
                    );
                })}
                {list.length === 0 && !upload && (
                    <li className="rounded-md border border-slate-800 p-3 text-xs text-slate-400">
                        {t(lang, "picker.empty")}
                    </li>
                )}
            </ul>
        </div>
    );
}
