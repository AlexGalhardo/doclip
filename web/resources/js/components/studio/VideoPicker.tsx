import React, { useMemo, useState } from "react";
import { Search, Upload } from "lucide-react";
import { Lang, t } from "../../i18n";
import { qualityOf } from "../../library";
import { PickerChip, filterLibrary } from "../../studio";
import { MediaAsset, VaultFolder, formatBytes, formatDuration } from "../../types";
import { buttonClass } from "../ui/Button";
import { Field } from "../ui/Field";
import { Chips } from "../ui/Segmented";
import { cx } from "../ui/cx";

export function clipFacts(lang: Lang, asset: MediaAsset): string {
    return [asset.vault_name, qualityOf(asset), formatBytes(asset.size_bytes, lang)]
        .filter(Boolean)
        .join(" · ");
}

/** First step of Edit video and 60 seconds: the videos of the library, one click to choose. */
export function VideoPicker({
    lang,
    assets,
    vaults,
    selectedId,
    longerThan = 0,
    onSelect,
    onUpload,
}: {
    lang: Lang;
    assets: readonly MediaAsset[];
    vaults: readonly VaultFolder[];
    /** The video in use, listed even when it is not among the recent ones. */
    selectedId: number;
    /** Hides videos up to this many seconds. */
    longerThan?: number;
    onSelect: (asset: MediaAsset) => void;
    onUpload: (file: File) => void;
}): React.JSX.Element {
    const [chip, setChip] = useState<string>("recent");
    const [query, setQuery] = useState("");
    const pickerChip: PickerChip = chip === "recent" || chip === "all" ? chip : Number(chip);

    const list = useMemo(
        () => filterLibrary(assets, pickerChip, query, longerThan, selectedId),
        [assets, pickerChip, query, longerThan, selectedId]
    );
    const chips = useMemo(() => {
        const withVideos = new Set(
            filterLibrary(assets, "all", "", longerThan).map((a) => a.vault_id)
        );
        return [
            { value: "recent", label: t(lang, "picker.recent") },
            ...vaults
                .filter((v) => withVideos.has(v.id))
                .map((v) => ({ value: String(v.id), label: v.name })),
            { value: "all", label: t(lang, "picker.all") },
        ];
    }, [assets, vaults, longerThan, lang]);

    return (
        <div className="flex flex-col gap-3">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <Field
                    type="search"
                    label={t(lang, "lib.search")}
                    hideLabel
                    size="sm"
                    icon={Search}
                    placeholder={t(lang, "lib.search")}
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    className="max-w-140 min-w-52 flex-1"
                />
                <label
                    className={cx(
                        buttonClass("secondary"),
                        "has-focus-visible:outline-2 has-focus-visible:outline-accent"
                    )}
                >
                    <Upload aria-hidden="true" className="size-5" />
                    {t(lang, "lib.send_file")}
                    <input
                        type="file"
                        accept="video/*"
                        data-ui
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
            <Chips label={t(lang, "picker.title")} options={chips} value={chip} onChange={setChip} />
            {longerThan > 0 && (
                <p className="text-label text-muted">{t(lang, "picker.only_long")}</p>
            )}

            {list.length === 0 ? (
                <p className="py-10 text-center text-support text-muted">{t(lang, "picker.empty")}</p>
            ) : (
                <ul className="grid grid-cols-[repeat(auto-fill,minmax(19rem,1fr))] gap-4.5 pt-1">
                    {list.map((asset) => {
                        const selected = asset.id === selectedId;
                        return (
                            <li key={asset.id} className="min-w-0">
                                <button
                                    type="button"
                                    aria-current={selected ? "true" : undefined}
                                    onClick={() => onSelect(asset)}
                                    className="group block w-full cursor-pointer rounded-control text-left"
                                >
                                    <span
                                        className={cx(
                                            "relative block aspect-video overflow-hidden rounded-control bg-raised",
                                            "group-hover:outline-3 group-hover:outline-line",
                                            selected && "outline-3 outline-accent"
                                        )}
                                    >
                                        {asset.thumbnail_path && (
                                            <img
                                                src={`/thumb/${asset.id}`}
                                                alt=""
                                                loading="lazy"
                                                className="size-full object-cover"
                                            />
                                        )}
                                        <span className="absolute right-1.5 bottom-1.5 rounded bg-[#000000cc] px-1.5 text-label font-semibold text-[#fff]">
                                            {formatDuration(asset.duration_secs)}
                                        </span>
                                    </span>
                                    <span className="mt-2 block truncate text-body font-semibold">
                                        {asset.title}
                                    </span>
                                    <span className="block truncate text-support text-muted">
                                        {clipFacts(lang, asset)}
                                    </span>
                                </button>
                            </li>
                        );
                    })}
                </ul>
            )}
        </div>
    );
}
