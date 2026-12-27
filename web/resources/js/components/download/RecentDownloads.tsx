import React from "react";
import { AudioLines, Play } from "lucide-react";
import { Lang, t } from "../../i18n";
import { isAudioClip } from "../../library";
import { MediaAsset, formatBytes, formatDuration } from "../../types";
import { IconButton } from "../ui/Button";
import { Handle, MiniRoom, Panel, rowClass } from "../ui/Panel";
import { cx } from "../ui/cx";

export function RecentDownloads({
    lang,
    clips,
    selectedId,
    onPlay,
}: {
    lang: Lang;
    clips: readonly MediaAsset[];
    selectedId: number | null;
    onPlay: (clip: MediaAsset) => void;
}): React.JSX.Element {
    return (
        <Panel className="min-h-0 min-w-0 overflow-y-auto p-3" aria-label={t(lang, "dl.recent")}>
            <h2 className="px-2 pt-1 pb-3 text-body font-semibold">{t(lang, "dl.recent")}</h2>
            {clips.length === 0 ? (
                <p className="px-2 pb-2 text-support text-muted">{t(lang, "dl.none_recent")}</p>
            ) : (
                <ul className="flex flex-col gap-1">
                    {clips.map((clip) => {
                        const selected = clip.id === selectedId;
                        return (
                            <li key={clip.id} className={cx("flex items-center gap-3 p-2", rowClass(selected))}>
                                {selected && <Handle />}
                                <span className="relative flex h-16.5 w-29 shrink-0 items-center justify-center overflow-hidden rounded bg-raised text-muted">
                                    {clip.thumbnail_path ? (
                                        <img
                                            src={`/thumb/${clip.id}`}
                                            alt=""
                                            loading="lazy"
                                            className="size-full object-cover"
                                        />
                                    ) : (
                                        isAudioClip(clip) && (
                                            <AudioLines aria-hidden="true" className="size-6" />
                                        )
                                    )}
                                    <span className="absolute right-1 bottom-1 rounded bg-[#000000cc] px-1 text-floor font-semibold text-[#fff]">
                                        {formatDuration(clip.duration_secs)}
                                    </span>
                                </span>
                                <span className="min-w-0 flex-1">
                                    <span className="block truncate text-support font-semibold" title={clip.title}>
                                        {clip.title}
                                    </span>
                                    <span className="block truncate text-label text-muted">
                                        {clip.vault_name} · {formatBytes(clip.size_bytes, lang)}
                                    </span>
                                </span>
                                <IconButton
                                    icon={Play}
                                    label={t(lang, "dl.play").replace("{name}", () => clip.title)}
                                    aria-current={selected ? "true" : undefined}
                                    onClick={() => onPlay(clip)}
                                />
                            </li>
                        );
                    })}
                </ul>
            )}
            <MiniRoom />
        </Panel>
    );
}
