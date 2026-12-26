import { router } from "@inertiajs/react";
import { Copy, Music, Pencil, Play, Scissors, Timer, Trash2 } from "lucide-react";
import { Lang, t } from "../../i18n";
import { isAudioClip } from "../../library";
import { SPLIT_CHUNK_SECS } from "../../studio";
import type { MediaAsset } from "../../types";
import type { MenuItem } from "../ui/Menu";

export interface ClipActions {
    play: (asset: MediaAsset) => void;
    rename: (asset: MediaAsset) => void;
    saveMp3: (asset: MediaAsset) => void;
    copyPath: (asset: MediaAsset) => void;
    /** Absent while deleting is locked for this session. */
    remove?: (asset: MediaAsset) => void;
}

export function editClip(asset: MediaAsset): void {
    router.visit(`/edit-video?asset_id=${asset.id}`);
}

export function splitClip(asset: MediaAsset): void {
    router.visit(`/split-60s?asset_id=${asset.id}`);
}

export function canSplit(asset: MediaAsset): boolean {
    return !isAudioClip(asset) && asset.duration_secs > SPLIT_CHUNK_SECS;
}

export function clipMenu(lang: Lang, asset: MediaAsset, actions: ClipActions): MenuItem[] {
    const video = !isAudioClip(asset);
    const items: (MenuItem | false | undefined)[] = [
        { label: t(lang, "btn.play"), icon: Play, onSelect: () => actions.play(asset) },
        video && { label: t(lang, "lib.edit_video"), icon: Scissors, onSelect: () => editClip(asset) },
        canSplit(asset) && {
            label: t(lang, "lib.cut60"),
            icon: Timer,
            onSelect: () => splitClip(asset),
        },
        video && { label: t(lang, "lib.save_mp3"), icon: Music, onSelect: () => actions.saveMp3(asset) },
        { label: t(lang, "lib.rename"), icon: Pencil, onSelect: () => actions.rename(asset) },
        { label: t(lang, "lib.copy_path"), icon: Copy, onSelect: () => actions.copyPath(asset) },
        actions.remove && {
            label: t(lang, "lib.delete_clip"),
            icon: Trash2,
            danger: true,
            onSelect: () => actions.remove?.(asset),
        },
    ];
    return items.filter((item): item is MenuItem => Boolean(item));
}
